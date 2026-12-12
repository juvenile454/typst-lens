use std::collections::HashMap;

use serde_json::json;

use crate::config::ContrastConfig;
use crate::model::{
    Box2D, Diagnostic, FillKind, PageModel, PaintLayer, Rgba, RuleId, Severity, TextRun,
    truncate_text, wcag_contrast,
};

type RawDedupeKey = (Option<usize>, (u8, u8, u8), (u8, u8, u8));

pub fn check(
    page: &PageModel,
    severity: Severity,
    cfg: &ContrastConfig,
    out: &mut Vec<Diagnostic>,
) {
    // Track index in `out` + duplicate count for raw-block deduplication.
    let mut raw_dedupe: HashMap<RawDedupeKey, (usize, usize)> = HashMap::new();

    for t in &page.texts {
        let Some(vis) = t.visible_bbox else {
            continue;
        };
        let FillKind::Solid(fg) = t.fill else {
            continue;
        };

        // Skip decorative low-opacity watermarks in background or artifact tags.
        if (t.flags.in_background || t.flags.in_watermark || t.flags.in_artifact) && fg.a < 0.25 {
            continue;
        }
        if t.flags.in_raw && !cfg.check_raw {
            continue;
        }

        let Ok(bg) = resolve_background(&page.paint_layers[..t.layer_snapshot_len], vis) else {
            // Gradient, tiling, image, transparent page, complex curve, or partial shape -> skip safely!
            continue;
        };

        let ratio = wcag_contrast(fg, bg);
        let is_large = t.font_size_pt >= 18.0 || (t.is_bold && t.font_size_pt >= 14.0);

        let threshold = if is_large {
            cfg.min_large_ratio
        } else {
            cfg.min_ratio
        };
        if ratio >= threshold {
            continue;
        }
        let size_tag = if is_large { "large" } else { "normal" };
        let message = format!(
            "low contrast {ratio:.2}:1 < {threshold:.1}:1 (WCAG 2.1 AA {size_tag}, {:.1}pt{}): {:?}",
            t.font_size_pt,
            if t.is_bold { " bold" } else { "" },
            truncate_text(&t.text, 32)
        );

        let eff_fg = fg.composite_over(bg);
        if t.flags.in_raw {
            let key: RawDedupeKey = (t.raw_block_id, eff_fg.quantized_rgb(), bg.quantized_rgb());
            if let Some((diag_idx, count)) = raw_dedupe.get_mut(&key) {
                *count += 1;
                let total = *count;
                let diag = &mut out[*diag_idx];
                if let Some(obj) = diag.metrics.as_object_mut() {
                    obj.insert("occurrences_in_raw_block".into(), json!(total));
                }
                // Update trailing note about grouped tokens in this raw block.
                let group_note = format!(
                    "grouped {total} syntax-highlighted tokens with the same color pair in this raw block"
                );
                if let Some(existing) = diag
                    .notes
                    .iter_mut()
                    .find(|n| n.starts_with("grouped ") && n.ends_with(" in this raw block"))
                {
                    *existing = group_note;
                } else {
                    diag.notes.push(group_note);
                }
                continue;
            }
            let new_idx = out.len();
            raw_dedupe.insert(key, (new_idx, 1));
        }

        let fg_hex = eff_fg.to_hex_rgb();
        let bg_hex = bg.to_hex_rgb();
        let mut notes = vec![
            format!("page: {}", page.page_number),
            format!("colors: {fg_hex} on {bg_hex} (WCAG {ratio:.2}:1)"),
        ];
        if fg.a < 0.999 {
            notes.push(format!("text opacity: {:.0}%", fg.a * 100.0));
        }
        let hint = build_contrast_hint(t, eff_fg, bg, threshold);

        out.push(Diagnostic {
            rule: RuleId::A11yContrast,
            severity,
            page: page.page_number,
            message,
            location: t.location.clone(),
            related_locations: Vec::new(),
            notes,
            hint: Some(hint),
            metrics: json!({
                "standard": "wcag21",
                "wcag_ratio": round2(ratio),
                "threshold": round2(threshold),
                "is_large_text": is_large,
                "font_size_pt": round1(t.font_size_pt),
                "fg": fg_hex,
                "bg": bg_hex,
                "in_raw": t.flags.in_raw,
            }),
        });
    }
}

/// Suggests the direction that increases contrast: text lighter than its background must
/// become lighter still (or the background darker), and vice versa. `eff_fg` is the text
/// color already composited over `bg`. Equal luminances fall back to the background.
fn build_contrast_hint(t: &TextRun, eff_fg: Rgba, bg: Rgba, threshold: f64) -> String {
    let fg_lum = eff_fg.rel_luminance();
    let bg_lum = bg.rel_luminance();
    if t.flags.in_raw {
        "Adjust the raw block background or syntax theme for stronger contrast, or set `[rules.\"a11y/contrast\"] check_raw = false`."
            .into()
    } else if fg_lum > bg_lum || (fg_lum == bg_lum && bg_lum < 0.5) {
        // Text is lighter than the background: push them further apart that way.
        format!(
            "Lighten the text or darken the background to reach at least {threshold:.1}:1 contrast."
        )
    } else {
        format!(
            "Darken the text or lighten the background to reach at least {threshold:.1}:1 contrast."
        )
    }
}

/// Background state while walking paint layers in painter's order.
#[derive(Debug, Clone, Copy)]
enum BgState {
    Known(Rgba),
    Unclear(&'static str),
}

/// Evaluates painter's order layers at 3 horizontal sample points (20%, 50%, 80%) along the
/// vertical midline of `bbox`.
///
/// Starts from an opaque white base. An `Unclear` layer hitting any sample point, or a solid
/// layer covering only 1–2 sample points, makes the background unclear. A later solid layer
/// covering all 3 sample points with `alpha >= 0.999` fully repaints the background and makes it
/// known again (e.g. an opaque card over a gradient or over a transparent page). A
/// semi-transparent layer covering all 3 points composites over a known background and leaves
/// an unclear background unclear. Returns `Err(reason)` if the final state is unclear.
pub(crate) fn resolve_background(layers: &[PaintLayer], bbox: Box2D) -> Result<Rgba, &'static str> {
    let (cx, cy) = bbox.center();
    let sample_pts = [
        (bbox.x0 + bbox.width() * 0.2, cy),
        (cx, cy),
        (bbox.x0 + bbox.width() * 0.8, cy),
    ];

    let mut state = BgState::Known(Rgba::WHITE);
    for layer in layers {
        match *layer {
            PaintLayer::Solid {
                bbox: lbb,
                color: c,
            } => {
                let hits = sample_pts
                    .iter()
                    .filter(|&&(x, y)| lbb.contains_point(x, y))
                    .count();
                state = match (hits, state) {
                    (0, s) => s,
                    (3, _) if c.a >= 0.999 => BgState::Known(c),
                    (3, BgState::Known(prev)) => BgState::Known(c.composite_over(prev)),
                    (3, s @ BgState::Unclear(_)) => s,
                    _ => BgState::Unclear("partial-shape"),
                };
            }
            PaintLayer::Unclear { bbox: lbb, reason } => {
                if sample_pts.iter().any(|&(x, y)| lbb.contains_point(x, y)) {
                    state = BgState::Unclear(reason);
                }
            }
        }
    }
    match state {
        BgState::Known(bg) => Ok(bg),
        BgState::Unclear(reason) => Err(reason),
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::TextFlags;

    fn mk_text(
        fg: Rgba,
        size: f64,
        bold: bool,
        flags: TextFlags,
        raw_id: Option<usize>,
        layers: usize,
    ) -> TextRun {
        let bb = Box2D::from_xywh(20.0, 20.0, 80.0, 12.0);
        TextRun {
            ink_bbox: bb,
            cap_bbox: bb,
            visible_bbox: Some(bb),
            text: "Sample".into(),
            font_family: "Test".into(),
            font_size_pt: size,
            is_bold: bold,
            fill: FillKind::Solid(fg),
            flags,
            raw_block_id: raw_id,
            layer_snapshot_len: layers,
            location: None,
        }
    }

    #[test]
    fn skips_gradient_and_deduplicates_raw_block_tokens() {
        let full = Box2D::from_xywh(0.0, 0.0, 595.0, 842.0);
        let pale_red = Rgba::new(
            0xd7 as f64 / 255.0,
            0x3a as f64 / 255.0,
            0x49 as f64 / 255.0,
            1.0,
        );
        let light_gray = Rgba::new(
            0xf1 as f64 / 255.0,
            0xf5 as f64 / 255.0,
            0xf9 as f64 / 255.0,
            1.0,
        );
        let layers = vec![
            PaintLayer::Solid {
                bbox: full,
                color: Rgba::WHITE,
            },
            PaintLayer::Solid {
                bbox: full,
                color: light_gray,
            },
            PaintLayer::Unclear {
                bbox: full,
                reason: "gradient",
            },
        ];
        let raw_flags = TextFlags {
            in_raw: true,
            ..Default::default()
        };
        let page = PageModel {
            page_number: 1,
            page_rect: full,
            bleed_rect: full,
            missing_glyphs: vec![],
            texts: vec![
                mk_text(pale_red, 8.0, false, raw_flags, Some(0), 2),
                mk_text(pale_red, 8.0, false, raw_flags, Some(0), 2),
                mk_text(pale_red, 8.0, false, raw_flags, Some(0), 2),
                // Text over gradient layer (layers = 3) -> skipped!
                mk_text(pale_red, 10.0, false, TextFlags::default(), None, 3),
            ],
            containers: vec![],
            paint_layers: layers,
        };

        let mut out = Vec::new();
        check(&page, Severity::Warn, &ContrastConfig::default(), &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].metrics["occurrences_in_raw_block"], 3);

        // With check_raw = false -> 0 findings
        let mut out_off = Vec::new();
        let cfg_off = ContrastConfig {
            check_raw: false,
            ..Default::default()
        };
        check(&page, Severity::Warn, &cfg_off, &mut out_off);
        assert!(out_off.is_empty());
    }

    #[test]
    fn reports_wcag21_metrics_without_apca() {
        let full = Box2D::from_xywh(0.0, 0.0, 595.0, 842.0);
        let pale = Rgba::new(0.75, 0.75, 0.75, 1.0);
        let page = PageModel {
            page_number: 1,
            page_rect: full,
            bleed_rect: full,
            missing_glyphs: vec![],
            texts: vec![mk_text(pale, 10.0, false, TextFlags::default(), None, 1)],
            containers: vec![],
            paint_layers: vec![PaintLayer::Solid {
                bbox: full,
                color: Rgba::WHITE,
            }],
        };
        let mut out = Vec::new();
        check(&page, Severity::Warn, &ContrastConfig::default(), &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].metrics["standard"], "wcag21");
        assert!(out[0].metrics.get("apca_lc").is_none());
        assert!(out[0].related_locations.is_empty());
        let colors_note = out[0]
            .notes
            .iter()
            .find(|n| n.starts_with("colors: "))
            .expect("colors note");
        assert!(colors_note.ends_with(":1)"), "{colors_note}");
        assert!(!colors_note.contains("APCA"), "{colors_note}");
    }

    fn hex(rgb: u32) -> Rgba {
        Rgba::new(
            ((rgb >> 16) & 0xff) as f64 / 255.0,
            ((rgb >> 8) & 0xff) as f64 / 255.0,
            (rgb & 0xff) as f64 / 255.0,
            1.0,
        )
    }

    fn page_with(text: TextRun, layers: Vec<PaintLayer>) -> PageModel {
        let full = Box2D::from_xywh(0.0, 0.0, 595.0, 842.0);
        PageModel {
            page_number: 1,
            page_rect: full,
            bleed_rect: full,
            missing_glyphs: vec![],
            texts: vec![text],
            containers: vec![],
            paint_layers: layers,
        }
    }

    fn run(page: &PageModel) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        check(page, Severity::Warn, &ContrastConfig::default(), &mut out);
        out
    }

    #[test]
    fn opaque_card_over_gradient_is_checked_but_translucent_card_is_skipped() {
        let full = Box2D::from_xywh(0.0, 0.0, 595.0, 842.0);
        let card = Box2D::from_xywh(10.0, 10.0, 200.0, 40.0);
        let gray_aa = hex(0xaaaaaa);

        // Opaque white card painted over a gradient: background is known again -> flagged.
        let opaque_layers = vec![
            PaintLayer::Solid {
                bbox: full,
                color: Rgba::WHITE,
            },
            PaintLayer::Unclear {
                bbox: full,
                reason: "gradient",
            },
            PaintLayer::Solid {
                bbox: card,
                color: Rgba::WHITE,
            },
        ];
        let page = page_with(
            mk_text(gray_aa, 10.0, false, TextFlags::default(), None, 3),
            opaque_layers,
        );
        let out = run(&page);
        assert_eq!(out.len(), 1, "{out:#?}");
        assert_eq!(out[0].metrics["bg"], "#ffffff");
        assert_eq!(out[0].metrics["fg"], "#aaaaaa");

        // 50% white card over the same gradient: background stays unclear -> skipped.
        let translucent_layers = vec![
            PaintLayer::Solid {
                bbox: full,
                color: Rgba::WHITE,
            },
            PaintLayer::Unclear {
                bbox: full,
                reason: "gradient",
            },
            PaintLayer::Solid {
                bbox: card,
                color: Rgba::new(1.0, 1.0, 1.0, 0.5),
            },
        ];
        let page = page_with(
            mk_text(gray_aa, 10.0, false, TextFlags::default(), None, 3),
            translucent_layers,
        );
        assert!(run(&page).is_empty());
    }

    #[test]
    fn resolve_background_state_transitions() {
        let text_bb = Box2D::from_xywh(20.0, 20.0, 80.0, 12.0);
        let full = Box2D::from_xywh(0.0, 0.0, 595.0, 842.0);
        let card = Box2D::from_xywh(10.0, 10.0, 200.0, 40.0);
        // Covers only the left sample point (x = 36) of the text box.
        let partial = Box2D::from_xywh(0.0, 0.0, 40.0, 100.0);
        let navy = hex(0x1e3a5f);

        // Transparent page + opaque card covering all sample points -> known card color.
        let layers = [
            PaintLayer::Unclear {
                bbox: full,
                reason: "page-transparent",
            },
            PaintLayer::Solid {
                bbox: card,
                color: navy,
            },
        ];
        assert_eq!(resolve_background(&layers, text_bb), Ok(navy));

        // Transparent page without a card stays unclear.
        assert_eq!(
            resolve_background(&layers[..1], text_bb),
            Err("page-transparent")
        );

        // Partial shape is unclear, but a later opaque card repaints it.
        let layers = [
            PaintLayer::Solid {
                bbox: partial,
                color: Rgba::BLACK,
            },
            PaintLayer::Solid {
                bbox: card,
                color: Rgba::WHITE,
            },
        ];
        assert_eq!(
            resolve_background(&layers[..1], text_bb),
            Err("partial-shape")
        );
        assert_eq!(resolve_background(&layers, text_bb), Ok(Rgba::WHITE));

        // A gradient painted after an opaque card wins again.
        let layers = [
            PaintLayer::Solid {
                bbox: card,
                color: Rgba::WHITE,
            },
            PaintLayer::Unclear {
                bbox: card,
                reason: "gradient",
            },
        ];
        assert_eq!(resolve_background(&layers, text_bb), Err("gradient"));

        // Semi-transparent layer over a known background composites.
        let layers = [PaintLayer::Solid {
            bbox: card,
            color: Rgba::new(0.0, 0.0, 0.0, 0.5),
        }];
        let bg = resolve_background(&layers, text_bb).expect("known");
        assert!((bg.r - 0.5).abs() < 1e-9 && (bg.a - 1.0).abs() < 1e-9);
    }

    #[test]
    fn hint_direction_depends_on_background_luminance() {
        let full = Box2D::from_xywh(0.0, 0.0, 595.0, 842.0);

        // Muted blue text on dark navy background -> lighten the text.
        let dark = page_with(
            mk_text(hex(0x4a6a8f), 10.0, false, TextFlags::default(), None, 1),
            vec![PaintLayer::Solid {
                bbox: full,
                color: hex(0x1e3a5f),
            }],
        );
        let out = run(&dark);
        assert_eq!(out.len(), 1, "{out:#?}");
        let hint = out[0].hint.as_deref().expect("hint");
        assert!(
            hint.starts_with("Lighten the text or darken the background"),
            "{hint}"
        );
        assert!(hint.contains("4.5:1"), "{hint}");

        // Light gray text on white background -> darken the text.
        let light = page_with(
            mk_text(hex(0xaaaaaa), 10.0, false, TextFlags::default(), None, 1),
            vec![PaintLayer::Solid {
                bbox: full,
                color: Rgba::WHITE,
            }],
        );
        let out = run(&light);
        assert_eq!(out.len(), 1, "{out:#?}");
        let hint = out[0].hint.as_deref().expect("hint");
        assert!(
            hint.starts_with("Darken the text or lighten the background"),
            "{hint}"
        );
    }

    #[test]
    fn hint_direction_follows_text_vs_background_luminance() {
        let full = Box2D::from_xywh(0.0, 0.0, 595.0, 842.0);

        // White text on a light (gold) background: the text is already the lighter side,
        // so "lighten the background" would reduce contrast further.
        let white_on_gold = page_with(
            mk_text(Rgba::WHITE, 10.0, false, TextFlags::default(), None, 1),
            vec![PaintLayer::Solid {
                bbox: full,
                color: hex(0xffd700),
            }],
        );
        assert!(
            hex(0xffd700).rel_luminance() >= 0.5,
            "gold is a light background"
        );
        let out = run(&white_on_gold);
        assert_eq!(out.len(), 1, "{out:#?}");
        let hint = out[0].hint.as_deref().expect("hint");
        assert!(
            hint.starts_with("Lighten the text or darken the background"),
            "{hint}"
        );
        assert!(!hint.contains("lighten the background"), "{hint}");

        // Dark text on a dark background that is still lighter than the text.
        let black_on_navy = page_with(
            mk_text(hex(0x0b1020), 10.0, false, TextFlags::default(), None, 1),
            vec![PaintLayer::Solid {
                bbox: full,
                color: hex(0x1e3a5f),
            }],
        );
        let out = run(&black_on_navy);
        assert_eq!(out.len(), 1, "{out:#?}");
        let hint = out[0].hint.as_deref().expect("hint");
        assert!(
            hint.starts_with("Darken the text or lighten the background"),
            "{hint}"
        );
    }
}
