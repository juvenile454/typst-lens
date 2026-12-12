use serde_json::json;

use crate::config::PageOverflowConfig;
use crate::model::{Diagnostic, FillKind, PageModel, RuleId, Severity, truncate_text};

pub fn check(
    page: &PageModel,
    severity: Severity,
    cfg: &PageOverflowConfig,
    out: &mut Vec<Diagnostic>,
) {
    let bounds = match cfg.margin_pt {
        Some(m) if m > 0.0 => page.page_rect.inset(m),
        _ => page.page_rect,
    };
    let has_margin = cfg.margin_pt.is_some_and(|m| m > 0.0);

    for t in &page.texts {
        let Some(vis) = t.visible_bbox else {
            // Completely clipped away — handled by layout/clipped-overflow instead.
            continue;
        };

        // Skip decorative rotated or low-opacity watermarks (page background, explicit watermark
        // artifacts, or other artifacts), while still fully checking normal, unrotated and
        // opaque headers and footers. Header/footer artifacts keep the pre-existing behavior:
        // they are only skipped when rotated/skewed or below 25% opacity.
        let is_low_opacity = matches!(t.fill, FillKind::Solid(c) if c.a < 0.25);
        let is_decorative_context =
            t.flags.in_background || t.flags.in_watermark || t.flags.in_artifact;
        if is_decorative_context && (t.flags.rotated_or_skewed || is_low_opacity) {
            continue;
        }

        let (ov, dir) = vis.max_overflow_against(&bounds);
        if ov > cfg.tolerance_pt {
            let edge_label = if has_margin {
                "page margin"
            } else {
                "page edge"
            };
            let message = format!(
                "text exceeds {edge_label} by {ov:.1}pt ({dir}): {:?}",
                truncate_text(&t.text, 40)
            );
            let mut notes = vec![
                format!("page: {}", page.page_number),
                format!(
                    "page size: {:.1} × {:.1} pt",
                    page.page_rect.width(),
                    page.page_rect.height()
                ),
            ];
            if let Some(m) = cfg.margin_pt.filter(|&m| m > 0.0) {
                notes.push(format!("safety margin: {m:.1} pt"));
            }
            let hint = if has_margin {
                format!(
                    "Move or wrap the element so it stays at least {:.1}pt inside the {dir} page edge.",
                    cfg.margin_pt.unwrap_or(0.0)
                )
            } else {
                format!(
                    "Reduce width, adjust placement, or wrap the content so it fits within the {dir} page edge."
                )
            };
            out.push(Diagnostic {
                rule: RuleId::LayoutPageOverflow,
                severity,
                page: page.page_number,
                message,
                location: t.location.clone(),
                related_locations: Vec::new(),
                notes,
                hint: Some(hint),
                metrics: json!({
                    "overflow_pt": round1(ov),
                    "direction": dir,
                    "margin_pt": cfg.margin_pt.map(round1),
                    "page_pt": [round1(page.page_rect.width()), round1(page.page_rect.height())],
                }),
            });
        }
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Box2D, Rgba, TextFlags, TextRun};

    #[test]
    fn enforces_optional_safety_margin() {
        let run = TextRun {
            ink_bbox: Box2D::from_xywh(575.0, 50.0, 15.0, 10.0),
            cap_bbox: Box2D::from_xywh(575.0, 50.0, 15.0, 10.0),
            visible_bbox: Some(Box2D::from_xywh(575.0, 50.0, 15.0, 10.0)),
            text: "Near edge".into(),
            font_family: "Test".into(),
            font_size_pt: 10.0,
            is_bold: false,
            fill: FillKind::Solid(Rgba::BLACK),
            flags: TextFlags::default(),
            raw_block_id: None,
            layer_snapshot_len: 0,
            location: None,
        };
        let page = PageModel {
            page_number: 1,
            page_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            bleed_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            missing_glyphs: vec![],
            texts: vec![run],
            containers: vec![],
            paint_layers: vec![],
        };

        let mut out_no_margin = Vec::new();
        check(
            &page,
            Severity::Error,
            &PageOverflowConfig::default(),
            &mut out_no_margin,
        );
        assert!(out_no_margin.is_empty());

        let mut out_margin = Vec::new();
        check(
            &page,
            Severity::Error,
            &PageOverflowConfig {
                tolerance_pt: 1.0,
                margin_pt: Some(20.0),
            },
            &mut out_margin,
        );
        assert_eq!(out_margin.len(), 1);
        assert_eq!(out_margin[0].metrics["overflow_pt"], 15.0);
    }

    #[test]
    fn checks_headers_and_footers_but_skips_decorative_watermarks() {
        let mk = |text: &str, flags: TextFlags, alpha: f64| TextRun {
            ink_bbox: Box2D::from_xywh(560.0, 50.0, 60.0, 10.0),
            cap_bbox: Box2D::from_xywh(560.0, 50.0, 60.0, 10.0),
            visible_bbox: Some(Box2D::from_xywh(560.0, 50.0, 60.0, 10.0)),
            text: text.into(),
            font_family: "Test".into(),
            font_size_pt: 10.0,
            is_bold: false,
            fill: FillKind::Solid(Rgba::new(0.0, 0.0, 0.0, alpha)),
            flags,
            raw_block_id: None,
            layer_snapshot_len: 0,
            location: None,
        };
        let header = TextFlags {
            in_artifact: true,
            in_header_or_footer: true,
            ..Default::default()
        };
        let rotated_watermark = TextFlags {
            in_artifact: true,
            in_watermark: true,
            rotated_or_skewed: true,
            ..Default::default()
        };
        let faint_background = TextFlags {
            in_background: true,
            ..Default::default()
        };
        let page = PageModel {
            page_number: 1,
            page_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            bleed_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            missing_glyphs: vec![],
            texts: vec![
                mk("Header overflow", header, 1.0),
                mk("DRAFT", rotated_watermark, 1.0),
                mk("faint", faint_background, 0.2),
            ],
            containers: vec![],
            paint_layers: vec![],
        };
        let mut out = Vec::new();
        check(
            &page,
            Severity::Error,
            &PageOverflowConfig::default(),
            &mut out,
        );
        assert_eq!(out.len(), 1, "{out:#?}");
        assert!(out[0].message.contains("Header overflow"));
    }
}
