use serde_json::json;

use crate::config::ClippedOverflowConfig;
use crate::model::{
    ContainerKind, Diagnostic, Direction, PageModel, RuleId, Severity, truncate_text,
};
use crate::rules::select_container_location;

pub fn check(
    page: &PageModel,
    severity: Severity,
    cfg: &ClippedOverflowConfig,
    out: &mut Vec<Diagnostic>,
) {
    for cont in &page.containers {
        if cont.kind != ContainerKind::Clip || cont.is_image_cover_clip {
            continue;
        }

        let mut worst: Option<(f64, Direction, usize)> = None;
        let mut overflowing_indices = Vec::new();

        for child in &cont.child_texts {
            let text_idx = child.text_idx;
            let (ov, dir) = child.effective_cap_bbox.max_overflow_against(&cont.bbox);
            if ov > cfg.tolerance_pt {
                overflowing_indices.push(text_idx);
                if worst.is_none_or(|(w, _, _)| ov > w) {
                    worst = Some((ov, dir, text_idx));
                }
            }
        }

        if let Some((ov, dir, worst_idx)) = worst {
            let worst_text = &page.texts[worst_idx];
            let (location, mut notes) =
                select_container_location(cont, page, worst_text, &overflowing_indices);
            let run_count = overflowing_indices.len();
            let suffix = if run_count > 1 {
                format!(" ({run_count} text runs)")
            } else {
                String::new()
            };
            let message = format!(
                "text clipped by {ov:.1}pt ({dir}){suffix}: {:?}",
                truncate_text(&worst_text.text, 40)
            );
            notes.insert(0, format!("page: {}", page.page_number));
            notes.insert(
                1,
                format!(
                    "clip bounds: {:.1} × {:.1} pt",
                    cont.bbox.width(),
                    cont.bbox.height()
                ),
            );
            let hint = match dir {
                Direction::Bottom | Direction::Top => format!(
                    "Increase clipped container height by at least {ov:.1}pt, shorten the text, or remove `clip: true`."
                ),
                Direction::Left | Direction::Right => format!(
                    "Increase clipped container width by at least {ov:.1}pt, allow wrapping, or shorten the text."
                ),
            };
            out.push(Diagnostic {
                rule: RuleId::LayoutClippedOverflow,
                severity,
                page: page.page_number,
                message,
                location,
                related_locations: Vec::new(),
                notes,
                hint: Some(hint),
                metrics: json!({
                    "overflow_pt": round1(ov),
                    "direction": dir,
                    "clipped_runs": run_count,
                    "container_pt": [round1(cont.bbox.width()), round1(cont.bbox.height())],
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
    use crate::model::{Box2D, ContainerChild, ContainerModel, FillKind, Rgba, TextFlags, TextRun};

    fn child(text_idx: usize, y1: f64) -> ContainerChild {
        ContainerChild {
            text_idx,
            effective_cap_bbox: Box2D::from_xywh(10.0, 10.0, 80.0, y1 - 10.0),
        }
    }

    #[test]
    fn skips_image_cover_clips_and_aggregates_text_runs() {
        let cont_clip = ContainerModel {
            kind: ContainerKind::Clip,
            bbox: Box2D::from_xywh(10.0, 10.0, 100.0, 20.0),
            is_image_cover_clip: false,
            container_location: None,
            child_texts: vec![child(0, 38.0), child(1, 52.0)],
        };
        let cover_clip = ContainerModel {
            kind: ContainerKind::Clip,
            bbox: Box2D::from_xywh(10.0, 50.0, 100.0, 20.0),
            is_image_cover_clip: true,
            container_location: None,
            child_texts: vec![child(0, 38.0)],
        };
        let mk_run = |y1: f64, txt: &str| TextRun {
            ink_bbox: Box2D::from_xywh(10.0, 10.0, 80.0, y1 - 10.0),
            cap_bbox: Box2D::from_xywh(10.0, 10.0, 80.0, y1 - 10.0),
            visible_bbox: Some(Box2D::from_xywh(10.0, 10.0, 80.0, 20.0)),
            text: txt.into(),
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
            texts: vec![mk_run(38.0, "line 2"), mk_run(52.0, "line 3")],
            containers: vec![cont_clip, cover_clip],
            paint_layers: vec![],
        };
        let mut out = Vec::new();
        check(
            &page,
            Severity::Error,
            &ClippedOverflowConfig::default(),
            &mut out,
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].metrics["clipped_runs"], 2);
        assert_eq!(out[0].metrics["overflow_pt"], 22.0);
    }

    #[test]
    fn outer_clip_measures_effective_cap_bbox_not_raw_cap_bbox() {
        // The text's raw cap box exceeds the outer clip, but a strictly deeper clip already
        // narrowed its visible part (effective_cap_bbox) to fit inside -> no outer clipping.
        let raw = Box2D::from_xywh(10.0, 10.0, 80.0, 40.0);
        let narrowed = Box2D::from_xywh(10.0, 10.0, 80.0, 15.0);
        let page = PageModel {
            page_number: 1,
            page_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            bleed_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            missing_glyphs: vec![],
            texts: vec![TextRun {
                ink_bbox: raw,
                cap_bbox: raw,
                visible_bbox: Some(narrowed),
                text: "inner clipped".into(),
                font_family: "Test".into(),
                font_size_pt: 10.0,
                is_bold: false,
                fill: FillKind::Solid(Rgba::BLACK),
                flags: TextFlags::default(),
                raw_block_id: None,
                layer_snapshot_len: 0,
                location: None,
            }],
            containers: vec![ContainerModel {
                kind: ContainerKind::Clip,
                bbox: Box2D::from_xywh(10.0, 10.0, 100.0, 20.0),
                is_image_cover_clip: false,
                container_location: None,
                child_texts: vec![ContainerChild {
                    text_idx: 0,
                    effective_cap_bbox: narrowed,
                }],
            }],
            paint_layers: vec![],
        };
        let mut out = Vec::new();
        check(
            &page,
            Severity::Error,
            &ClippedOverflowConfig::default(),
            &mut out,
        );
        assert!(out.is_empty(), "{out:#?}");
    }
}
