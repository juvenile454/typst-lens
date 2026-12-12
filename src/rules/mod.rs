pub mod box_overflow;
pub mod clipped_overflow;
pub mod contrast;
pub mod missing_glyph;
pub mod page_overflow;
pub mod text_overlap;

use serde::Serialize;

use crate::config::EffectiveConfig;
use crate::model::{
    ContainerModel, Diagnostic, PageModel, RuleId, Severity, SourceLocation, SpanOrigin, TextRun,
};

/// Static metadata for a rule (used by `typst-lens rules` and SARIF `tool.driver.rules`).
#[derive(Debug, Clone, Serialize)]
pub struct RuleMeta {
    pub id: RuleId,
    pub default_severity: Severity,
    pub summary: &'static str,
    pub description: &'static str,
    pub options: &'static [&'static str],
}

/// Returns metadata for all v0.1 rules in stable order.
pub fn all_rule_metadata() -> Vec<RuleMeta> {
    vec![
        RuleMeta {
            id: RuleId::GlyphMissing,
            default_severity: Severity::Error,
            summary: "Detects missing glyphs (.notdef / tofu boxes)",
            description: "Flags non-ignorable characters that shaped to glyph ID 0 (.notdef) in the selected font.",
            options: &[],
        },
        RuleMeta {
            id: RuleId::LayoutClippedOverflow,
            default_severity: Severity::Error,
            summary: "Detects text silently cut off inside `clip: true` containers",
            description: "Checks text cap-boxes against their clipping bounds, skipping Typst's internal `image(..., fit: \"cover\")` clips.",
            options: &["tolerance_pt (default: 1.5)"],
        },
        RuleMeta {
            id: RuleId::LayoutBoxOverflow,
            default_severity: Severity::Error,
            summary: "Detects text overflowing `#block`, `#box`, `#rect`, or `#circle` bounds",
            description: "Checks text cap-boxes against unclipped container bounds (1.5pt slack, 3.0pt in equations) without flagging normal Typst auto-height descenders.",
            options: &[
                "tolerance_pt (default: 1.5)",
                "math_tolerance_pt (default: 3.0)",
            ],
        },
        RuleMeta {
            id: RuleId::LayoutPageOverflow,
            default_severity: Severity::Error,
            summary: "Detects visible text extending beyond the page edge or safety margin",
            description: "Checks clipped visible text bounding boxes against the physical page rectangle (optionally inset by `--margin`).",
            options: &["tolerance_pt (default: 1.0)", "margin (default: none)"],
        },
        RuleMeta {
            id: RuleId::LayoutTextOverlap,
            default_severity: Severity::Error,
            summary: "Detects visible text runs colliding with each other",
            description: "Uses a y-sorted sweep-line over clipped visible ink bounding boxes (headers and footers included), excluding equations, page backgrounds, explicit watermark artifacts, rotated text, and low-opacity (< 25%) text. Reports at most 50 unsuppressed collisions per page and marks the result as truncated when a safety cap is hit.",
            options: &[
                "min_overlap_pt (default: 2.0)",
                "min_vertical_ratio (default: 0.25)",
            ],
        },
        RuleMeta {
            id: RuleId::A11yContrast,
            default_severity: Severity::Warn,
            summary: "Checks text contrast against composited solid backgrounds (WCAG 2.1 AA)",
            description: "Resolves solid backgrounds in painter's order with alpha compositing; conservatively skips gradients, tilings, images, transparent pages, and complex curves.",
            options: &[
                "min_ratio (default: 4.5)",
                "min_large_ratio (default: 3.0)",
                "check_raw (default: true)",
            ],
        },
    ]
}

/// Result of running all rules with in-rule suppression filtering.
#[derive(Debug, Default)]
pub struct RuleRunResult {
    /// Unsuppressed diagnostics, in rule order per page.
    pub diagnostics: Vec<Diagnostic>,
    /// Number of diagnostics (across all rules) dropped because `is_suppressed` returned `true`.
    pub suppressed_in_rule: usize,
    /// Whether any rule stopped early because a per-page safety cap was reached.
    pub truncated: bool,
    /// Human-readable explanation for every cap that was hit.
    pub truncation_notes: Vec<String>,
}

/// Runs all enabled rules across the selected pages of a document without suppression.
///
/// Thin wrapper around [`run_all_filtered`] with a predicate that never suppresses, so the
/// returned diagnostics are the raw, unfiltered rule output.
pub fn run_all(pages: &[PageModel], config: &EffectiveConfig) -> Vec<Diagnostic> {
    run_all_filtered(pages, config, &|_| false).diagnostics
}

/// Runs all enabled rules and applies `is_suppressed` uniformly to the output of every rule.
///
/// Suppressed diagnostics are counted in [`RuleRunResult::suppressed_in_rule`] and never
/// returned. For `layout/text-overlap` the predicate is applied *inside* the rule, so its
/// per-page reporting limit only counts unsuppressed diagnostics.
pub fn run_all_filtered(
    pages: &[PageModel],
    config: &EffectiveConfig,
    is_suppressed: &dyn Fn(&Diagnostic) -> bool,
) -> RuleRunResult {
    let mut result = RuleRunResult::default();
    let mut batch = Vec::new();

    for page in pages {
        if !config.should_check_page(page.page_number) {
            continue;
        }

        if let Some(sev) = active_severity(config, RuleId::GlyphMissing) {
            missing_glyph::check(page, sev, &mut batch);
            absorb_filtered(&mut result, &mut batch, is_suppressed);
        }
        if let Some(sev) = active_severity(config, RuleId::LayoutClippedOverflow) {
            clipped_overflow::check(page, sev, &config.clipped_overflow, &mut batch);
            absorb_filtered(&mut result, &mut batch, is_suppressed);
        }
        if let Some(sev) = active_severity(config, RuleId::LayoutBoxOverflow) {
            box_overflow::check(page, sev, &config.box_overflow, &mut batch);
            absorb_filtered(&mut result, &mut batch, is_suppressed);
        }
        if let Some(sev) = active_severity(config, RuleId::LayoutPageOverflow) {
            page_overflow::check(page, sev, &config.page_overflow, &mut batch);
            absorb_filtered(&mut result, &mut batch, is_suppressed);
        }
        if let Some(sev) = active_severity(config, RuleId::LayoutTextOverlap) {
            text_overlap::check(page, sev, &config.text_overlap, is_suppressed, &mut result);
        }
        if let Some(sev) = active_severity(config, RuleId::A11yContrast) {
            contrast::check(page, sev, &config.contrast, &mut batch);
            absorb_filtered(&mut result, &mut batch, is_suppressed);
        }
    }

    result
}

/// Moves all diagnostics from `batch` into `result`, dropping and counting suppressed ones.
fn absorb_filtered(
    result: &mut RuleRunResult,
    batch: &mut Vec<Diagnostic>,
    is_suppressed: &dyn Fn(&Diagnostic) -> bool,
) {
    for diag in batch.drain(..) {
        if is_suppressed(&diag) {
            result.suppressed_in_rule += 1;
        } else {
            result.diagnostics.push(diag);
        }
    }
}

fn active_severity(config: &EffectiveConfig, rule: RuleId) -> Option<Severity> {
    match config.severity(rule) {
        Severity::Off => None,
        sev => Some(sev),
    }
}

/// Picks the best source location for a container finding, preferring user `Project` spans
/// over external `Package` spans when both are available.
pub(crate) fn select_container_location(
    container: &ContainerModel,
    page: &PageModel,
    worst_text: &TextRun,
    overflowing_indices: &[usize],
) -> (Option<SourceLocation>, Vec<String>) {
    let mut notes = Vec::new();
    let pkg_note = container.container_location.as_ref().and_then(|loc| {
        if loc.origin == SpanOrigin::Package {
            Some(format!("container defined in package `{}`", loc.file))
        } else {
            None
        }
    });

    if let Some(loc) = &worst_text.location
        && loc.origin == SpanOrigin::Project
    {
        if let Some(n) = pkg_note {
            notes.push(n);
        }
        return (Some(loc.clone()), notes);
    }

    for &idx in overflowing_indices {
        if let Some(loc) = &page.texts[idx].location
            && loc.origin == SpanOrigin::Project
        {
            if let Some(n) = pkg_note {
                notes.push(n);
            }
            return (Some(loc.clone()), notes);
        }
    }

    if let Some(loc) = &container.container_location
        && loc.origin == SpanOrigin::Project
    {
        return (Some(loc.clone()), notes);
    }

    let fallback = worst_text
        .location
        .clone()
        .or_else(|| container.container_location.clone());
    (fallback, notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Box2D, FillKind, PaintLayer, Rgba, TextFlags};

    fn mk_run(x: f64, y: f64, w: f64, h: f64, text: &str, fill: Rgba) -> TextRun {
        let bb = Box2D::from_xywh(x, y, w, h);
        TextRun {
            ink_bbox: bb,
            cap_bbox: bb,
            visible_bbox: Some(bb),
            text: text.into(),
            font_family: "Test".into(),
            font_size_pt: 10.0,
            is_bold: false,
            fill: FillKind::Solid(fill),
            flags: TextFlags::default(),
            raw_block_id: None,
            layer_snapshot_len: 1,
            location: None,
        }
    }

    fn sample_page() -> PageModel {
        let full = Box2D::from_xywh(0.0, 0.0, 595.0, 842.0);
        let pale = Rgba::new(0.75, 0.75, 0.75, 1.0);
        PageModel {
            page_number: 1,
            page_rect: full,
            bleed_rect: full,
            missing_glyphs: vec![],
            texts: vec![
                // Overlapping pair (layout/text-overlap).
                mk_run(10.0, 40.0, 90.0, 10.0, "first", Rgba::BLACK),
                mk_run(50.0, 42.0, 90.0, 10.0, "second", Rgba::BLACK),
                // Low contrast text (a11y/contrast).
                mk_run(10.0, 200.0, 90.0, 10.0, "pale", pale),
            ],
            containers: vec![],
            paint_layers: vec![PaintLayer::Solid {
                bbox: full,
                color: Rgba::WHITE,
            }],
        }
    }

    #[test]
    fn run_all_is_unfiltered_wrapper() {
        let pages = vec![sample_page()];
        let config = EffectiveConfig::default();
        let raw = run_all(&pages, &config);
        let rules: Vec<RuleId> = raw.iter().map(|d| d.rule).collect();
        assert_eq!(rules, vec![RuleId::LayoutTextOverlap, RuleId::A11yContrast]);

        let filtered = run_all_filtered(&pages, &config, &|_| false);
        assert_eq!(filtered.diagnostics.len(), raw.len());
        assert_eq!(filtered.suppressed_in_rule, 0);
        assert!(!filtered.truncated);
    }

    #[test]
    fn run_all_filtered_applies_predicate_to_every_rule() {
        let pages = vec![sample_page()];
        let config = EffectiveConfig::default();

        let all = run_all_filtered(&pages, &config, &|_| true);
        assert!(all.diagnostics.is_empty());
        assert_eq!(all.suppressed_in_rule, 2);

        let only_contrast = run_all_filtered(&pages, &config, &|d| d.rule == RuleId::A11yContrast);
        assert_eq!(only_contrast.suppressed_in_rule, 1);
        assert_eq!(only_contrast.diagnostics.len(), 1);
        assert_eq!(only_contrast.diagnostics[0].rule, RuleId::LayoutTextOverlap);
    }
}
