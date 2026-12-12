use serde_json::json;

use crate::config::BoxOverflowConfig;
use crate::model::{
    ContainerKind, Diagnostic, Direction, PageModel, RuleId, Severity, truncate_text,
};
use crate::rules::select_container_location;

/// Maximum horizontal overhang (in em of the run's font size) tolerated for a run carrying
/// hanging punctuation on the overflowing edge. Typst 0.15.1 (`typst-layout` `inline/line.rs`,
/// `overhang()`) hangs the line-final glyph into the right margin for LTR text and into the
/// left margin for RTL text by `factor × advance` (factors 0.55 for `-`/SHY, 0.8 for `.`/`,`,
/// 0.3 for `:`/`;`, 0.2 for en/em dashes, 0.4 for Arabic comma/full stop).
const HANGING_PUNCTUATION_MAX_EM: f64 = 0.25;

fn is_hanging_punctuation_char(c: char) -> bool {
    matches!(
        c,
        '\u{ad}' | '-' | '–' | '—' | '.' | ',' | ':' | ';' | '\u{60C}' | '\u{6D4}'
    )
}

/// Whether the run ends (ignoring trailing whitespace) in a character Typst hangs into the
/// margin (mirrors `overhang()` in `typst-layout` 0.15.1).
fn ends_with_hanging_punctuation(text: &str) -> bool {
    text.trim_end()
        .chars()
        .last()
        .is_some_and(is_hanging_punctuation_char)
}

/// Whether the run has hanging punctuation at the edge corresponding to `dir`
/// (`Right` for LTR trailing punctuation; `Left` for RTL visual-left punctuation,
/// which may sit at either logical end of the run).
fn has_hanging_punctuation_on_edge(text: &str, dir: Direction) -> bool {
    match dir {
        Direction::Right => ends_with_hanging_punctuation(text),
        Direction::Left => {
            ends_with_hanging_punctuation(text)
                || text
                    .trim_start()
                    .chars()
                    .next()
                    .is_some_and(is_hanging_punctuation_char)
        }
        Direction::Top | Direction::Bottom => false,
    }
}

pub fn check(
    page: &PageModel,
    severity: Severity,
    cfg: &BoxOverflowConfig,
    out: &mut Vec<Diagnostic>,
) {
    for cont in &page.containers {
        if !matches!(
            cont.kind,
            ContainerKind::HardBlock | ContainerKind::RectGroup
        ) {
            continue;
        }

        let mut worst: Option<(f64, Direction, usize)> = None;
        let mut overflowing_indices = Vec::new();

        for child in &cont.child_texts {
            let text_idx = child.text_idx;
            let text = &page.texts[text_idx];
            let (ov, dir) = child.effective_cap_bbox.max_overflow_against(&cont.bbox);
            let tol = if text.flags.in_equation {
                cfg.math_tolerance_pt
            } else {
                cfg.tolerance_pt
            };
            if ov > tol {
                // Typst deliberately hangs line-final punctuation (right margin for LTR, left
                // margin for RTL) into the container edge (optical margin alignment). A small
                // horizontal overhang of such a run is intentional, not overflow.
                if has_hanging_punctuation_on_edge(&text.text, dir)
                    && ov <= text.font_size_pt * HANGING_PUNCTUATION_MAX_EM
                {
                    continue;
                }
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
            let kind_label = cont.kind.label();
            let run_count = overflowing_indices.len();
            let message = format!(
                "text overflows {kind_label} container by {ov:.1}pt ({dir}): {:?}",
                truncate_text(&worst_text.text, 40)
            );
            notes.insert(0, format!("page: {}", page.page_number));
            notes.insert(
                1,
                format!(
                    "container: {:.1} × {:.1} pt ({kind_label})",
                    cont.bbox.width(),
                    cont.bbox.height()
                ),
            );
            let hint = match dir {
                Direction::Bottom | Direction::Top => format!(
                    "Increase container height by at least {ov:.1}pt, shorten the text, or set `height: auto`."
                ),
                Direction::Left | Direction::Right => format!(
                    "Increase container width by at least {ov:.1}pt, shorten the text, or allow wrapping."
                ),
            };
            out.push(Diagnostic {
                rule: RuleId::LayoutBoxOverflow,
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
                    "container_kind": kind_label,
                    "overflowing_runs": run_count,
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

    #[test]
    fn applies_higher_tolerance_in_equations() {
        let cont = ContainerModel {
            kind: ContainerKind::HardBlock,
            bbox: Box2D::from_xywh(0.0, 0.0, 100.0, 20.0),
            is_image_cover_clip: false,
            container_location: None,
            child_texts: vec![ContainerChild {
                text_idx: 0,
                effective_cap_bbox: Box2D::from_xywh(0.0, 0.0, 80.0, 22.5),
            }],
        };
        let eq_text = TextRun {
            ink_bbox: Box2D::from_xywh(0.0, 0.0, 80.0, 22.5),
            cap_bbox: Box2D::from_xywh(0.0, 0.0, 80.0, 22.5),
            visible_bbox: Some(Box2D::from_xywh(0.0, 0.0, 80.0, 22.5)),
            text: "x".into(),
            font_family: "New Computer Modern Math".into(),
            font_size_pt: 11.0,
            is_bold: false,
            fill: FillKind::Solid(Rgba::BLACK),
            flags: TextFlags {
                in_equation: true,
                ..Default::default()
            },
            raw_block_id: None,
            layer_snapshot_len: 0,
            location: None,
        };
        let page = PageModel {
            page_number: 1,
            page_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            bleed_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            missing_glyphs: vec![],
            texts: vec![eq_text],
            containers: vec![cont],
            paint_layers: vec![],
        };
        let mut out = Vec::new();
        check(
            &page,
            Severity::Error,
            &BoxOverflowConfig::default(),
            &mut out,
        );
        assert!(out.is_empty(), "2.5pt inside equation <= 3.0pt tolerance");
    }

    #[test]
    fn measures_effective_cap_bbox_not_raw_cap_bbox() {
        // Raw cap box overflows the block by 20pt at the bottom, but an inner clip narrows the
        // visible part (effective_cap_bbox) to the block bounds -> no outer overflow.
        let raw = Box2D::from_xywh(0.0, 0.0, 80.0, 40.0);
        let mk_page = |effective: Box2D| PageModel {
            page_number: 1,
            page_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            bleed_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            missing_glyphs: vec![],
            texts: vec![TextRun {
                ink_bbox: raw,
                cap_bbox: raw,
                visible_bbox: Some(effective),
                text: "clipped inside".into(),
                font_family: "Test".into(),
                font_size_pt: 11.0,
                is_bold: false,
                fill: FillKind::Solid(Rgba::BLACK),
                flags: TextFlags::default(),
                raw_block_id: None,
                layer_snapshot_len: 0,
                location: None,
            }],
            containers: vec![ContainerModel {
                kind: ContainerKind::HardBlock,
                bbox: Box2D::from_xywh(0.0, 0.0, 100.0, 20.0),
                is_image_cover_clip: false,
                container_location: None,
                child_texts: vec![ContainerChild {
                    text_idx: 0,
                    effective_cap_bbox: effective,
                }],
            }],
            paint_layers: vec![],
        };

        let mut out = Vec::new();
        check(
            &mk_page(Box2D::from_xywh(0.0, 0.0, 80.0, 18.0)),
            Severity::Error,
            &BoxOverflowConfig::default(),
            &mut out,
        );
        assert!(out.is_empty(), "{out:#?}");

        // Counter-check: without the inner clip the raw cap box overflows by 20pt.
        let mut out = Vec::new();
        check(
            &mk_page(raw),
            Severity::Error,
            &BoxOverflowConfig::default(),
            &mut out,
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].metrics["overflow_pt"], 20.0);
    }

    /// One 11pt run inside a 100 × 40 pt block whose cap box ends at `x1` / `y1`.
    fn single_run_page(text: &str, x1: f64, y1: f64) -> PageModel {
        let bb = Box2D {
            x0: 10.0,
            y0: 10.0,
            x1,
            y1,
        };
        PageModel {
            page_number: 1,
            page_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            bleed_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            missing_glyphs: vec![],
            texts: vec![TextRun {
                ink_bbox: bb,
                cap_bbox: bb,
                visible_bbox: Some(bb),
                text: text.into(),
                font_family: "Test".into(),
                font_size_pt: 11.0,
                is_bold: false,
                fill: FillKind::Solid(Rgba::BLACK),
                flags: TextFlags::default(),
                raw_block_id: None,
                layer_snapshot_len: 0,
                location: None,
            }],
            containers: vec![ContainerModel {
                kind: ContainerKind::HardBlock,
                bbox: Box2D::from_xywh(0.0, 0.0, 100.0, 40.0),
                is_image_cover_clip: false,
                container_location: None,
                child_texts: vec![ContainerChild {
                    text_idx: 0,
                    effective_cap_bbox: bb,
                }],
            }],
            paint_layers: vec![],
        }
    }

    fn findings(page: &PageModel) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        check(
            page,
            Severity::Error,
            &BoxOverflowConfig::default(),
            &mut out,
        );
        out
    }

    #[test]
    fn hanging_punctuation_overhang_is_tolerated_horizontally_only() {
        // 1.6pt / 2.0pt right overhang (< 0.25em = 2.75pt at 11pt) of hanging punctuation.
        assert!(findings(&single_run_page("\u{ad}", 101.6, 30.0)).is_empty());
        assert!(findings(&single_run_page("defuturum, ", 102.0, 30.0)).is_empty());
        assert!(findings(&single_run_page("end.", 102.0, 30.0)).is_empty());

        // Left overhang (RTL hanging punctuation) within 0.25em is also tolerated.
        let mut rtl_left = single_run_page("שלום.", 90.0, 30.0);
        rtl_left.texts[0].cap_bbox.x0 = -2.0;
        rtl_left.containers[0].child_texts[0].effective_cap_bbox.x0 = -2.0;
        assert!(findings(&rtl_left).is_empty());

        // Larger than the hanging-punctuation bound: a real overflow.
        assert_eq!(findings(&single_run_page("\u{ad}", 104.0, 30.0)).len(), 1);
        // Same overhang without trailing punctuation: a real overflow.
        assert_eq!(
            findings(&single_run_page("word", 101.6 + 0.4, 30.0)).len(),
            1
        );
        // Hanging punctuation does not excuse a vertical overflow.
        assert_eq!(findings(&single_run_page("\u{ad}", 90.0, 42.0)).len(), 1);
    }

    #[test]
    fn hanging_punctuation_set_mirrors_typst_overhang_table() {
        for s in [
            "\u{ad}", "well-", "a–", "a—", "end.", "a, ", "a:", "a;", "\u{60C}", "\u{6D4}",
        ] {
            assert!(ends_with_hanging_punctuation(s), "{s:?}");
        }
        for s in ["", "word", "a!", "a?", "a)", "a\"", "  "] {
            assert!(!ends_with_hanging_punctuation(s), "{s:?}");
        }
    }
}
