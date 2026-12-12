use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use typst_kit::fonts::FontStore;
use typst_lens::check_file;
use typst_lens::config::EffectiveConfig;
use typst_lens::model::{RuleId, Severity};
use typst_lens::world::{FontConfig, WorldOptions, build_font_store};

static EMBEDDED_FONTS: LazyLock<Arc<FontStore>> = LazyLock::new(|| {
    Arc::new(build_font_store(&FontConfig {
        font_paths: vec![],
        ignore_system_fonts: true,
        ignore_embedded_fonts: false,
    }))
});

fn fixtures_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn world_opts() -> WorldOptions {
    WorldOptions {
        root: Some(fixtures_root()),
        package_path: None,
        package_cache_path: None,
        offline: true,
        sys_inputs: vec![],
        creation_timestamp: Some(1_797_000_000),
        features: vec![],
    }
}

fn check_fixture(rel: &str, cfg: &EffectiveConfig) -> typst_lens::model::Report {
    let path = fixtures_root().join(rel);
    check_file(&path, &world_opts(), cfg, Arc::clone(&EMBEDDED_FONTS))
        .unwrap_or_else(|e| panic!("fixture `{rel}` failed to compile: {e:?}"))
        .report
}

fn rule_counts(report: &typst_lens::model::Report) -> BTreeMap<RuleId, usize> {
    let mut map = BTreeMap::new();
    for d in &report.diagnostics {
        *map.entry(d.rule).or_default() += 1;
    }
    map
}

#[test]
fn ok_corpus_zero_geometric_or_glyph_false_positives() {
    let ok_files = [
        "ok/01_business_report.typ",
        "ok/02_invoice_din.typ",
        "ok/03_modern_cv.typ",
        "ok/04_ieee_math_paper.typ",
        "ok/05_slides_presentation.typ",
        "ok/06_letter_din5008.typ",
        "ok/07_vector_diagram.typ",
        "ok/08_images_and_svg.typ",
        "ok/09_watermark_and_marginals.typ",
        "ok/10_code_and_tables.typ",
        "ok/11_typography_edge_cases.typ",
        "ok/12_multilingual_rtl.typ",
        "ok/13_rotated_and_scaled.typ",
        "ok/14_gradients_and_transparency.typ",
        "ok/15_tight_dashboard.typ",
        "ok/16_multifile_project/main.typ",
        "ok/17_bleed_footnotes_book.typ",
        "ok/18_dark_mode_and_badges.typ",
    ];

    let default_cfg = EffectiveConfig::default();
    for rel in ok_files {
        let report = check_fixture(rel, &default_cfg);
        assert!(
            report.ok,
            "OK fixture `{rel}` failed unexpectedly: {:?}",
            report.diagnostics
        );
        assert_eq!(
            report.errors, 0,
            "OK fixture `{rel}` had errors: {:?}",
            report.diagnostics
        );

        if rel == "ok/10_code_and_tables.typ" {
            // Raw syntax highlighting on #f1f5f9 has 3 tokens at 4.20:1, deduplicated into 1 warning.
            assert_eq!(report.diagnostics.len(), 1);
            assert_eq!(report.diagnostics[0].rule, RuleId::A11yContrast);
            assert_eq!(report.diagnostics[0].severity, Severity::Warn);
            assert_eq!(report.diagnostics[0].metrics["occurrences_in_raw_block"], 3);

            // Disabling check_raw suppresses the raw-block contrast warning cleanly.
            let mut cfg_no_raw = EffectiveConfig::default();
            cfg_no_raw.contrast.check_raw = false;
            let report_no_raw = check_fixture(rel, &cfg_no_raw);
            assert!(report_no_raw.diagnostics.is_empty());
        } else {
            assert!(
                report.diagnostics.is_empty(),
                "OK fixture `{rel}` produced unexpected findings: {:?}",
                report.diagnostics
            );
        }
    }
}

#[test]
fn fail_01_missing_glyph_exact_recall_and_ignores_default_ignorable() {
    let report = check_fixture(
        "fail/fail_01_missing_glyph.typ",
        &EffectiveConfig::default(),
    );
    assert!(!report.ok);
    assert_eq!(report.diagnostics.len(), 2);
    assert!(
        report
            .diagnostics
            .iter()
            .all(|d| d.rule == RuleId::GlyphMissing && d.page == 1)
    );
    assert!(report.diagnostics[0].message.contains("U+E000"));
    assert!(report.diagnostics[1].message.contains("U+1F680"));
}

#[test]
fn fail_02_clipped_overflow_skips_image_fit_cover() {
    let report = check_fixture(
        "fail/fail_02_clipped_overflow.typ",
        &EffectiveConfig::default(),
    );
    assert!(!report.ok);
    let counts = rule_counts(&report);
    assert_eq!(counts.get(&RuleId::LayoutClippedOverflow), Some(&2));
    assert_eq!(
        report.diagnostics.len(),
        2,
        "must not flag fit:cover image or false overlaps"
    );
    assert!(report.diagnostics.iter().all(|d| d.page == 1));
}

#[test]
fn fail_03_box_overflow_detects_block_box_and_soft_rect() {
    let report = check_fixture("fail/fail_03_box_overflow.typ", &EffectiveConfig::default());
    assert!(!report.ok);
    let counts = rule_counts(&report);
    assert_eq!(counts.get(&RuleId::LayoutBoxOverflow), Some(&3));
    assert_eq!(counts.get(&RuleId::LayoutTextOverlap), Some(&1));
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.rule == RuleId::LayoutBoxOverflow && d.metrics["container_kind"] == "rect"),
        "must detect Soft-Frame #rect overflow"
    );
}

#[test]
fn fail_04_page_overflow_skips_full_bleed_background_bar() {
    let report = check_fixture(
        "fail/fail_04_page_overflow.typ",
        &EffectiveConfig::default(),
    );
    assert!(!report.ok);
    let counts = rule_counts(&report);
    assert_eq!(counts.get(&RuleId::LayoutPageOverflow), Some(&2));
    assert_eq!(report.diagnostics.len(), 2);
}

#[test]
fn fail_05_text_overlap_respects_clip_counterproof() {
    let report = check_fixture("fail/fail_05_text_overlap.typ", &EffectiveConfig::default());
    assert!(!report.ok);
    let counts = rule_counts(&report);
    assert!(
        counts.get(&RuleId::LayoutTextOverlap).copied().unwrap_or(0) >= 2,
        "must detect table cell and unclipped block collisions"
    );
    assert_eq!(counts.get(&RuleId::LayoutBoxOverflow), Some(&1));
    assert_eq!(counts.get(&RuleId::LayoutClippedOverflow), Some(&1));
    // Verify the clipped block's hidden lines NEVER show up as a text-overlap diagnostic!
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|d| { d.rule == RuleId::LayoutTextOverlap && d.message.contains("Clipped line") }),
        "clipped hidden lines must not trigger false text-overlap"
    );
}

#[test]
fn fail_06_low_contrast_skips_large_text_and_gradient() {
    let report = check_fixture("fail/fail_06_low_contrast.typ", &EffectiveConfig::default());
    // Default a11y/contrast is warn -> ok == true without --strict
    assert!(report.ok);
    assert_eq!(report.errors, 0);
    assert_eq!(report.warnings, 3);
    assert!(
        report
            .diagnostics
            .iter()
            .all(|d| d.rule == RuleId::A11yContrast && d.page == 1)
    );
}

#[test]
fn fail_07_macros_imports_and_loops_resolve_exact_files() {
    let report = check_fixture(
        "fail/fail_07_macro_and_import_bugs/main.typ",
        &EffectiveConfig::default(),
    );
    assert!(!report.ok);
    let counts = rule_counts(&report);
    assert_eq!(counts.get(&RuleId::LayoutBoxOverflow), Some(&1));
    assert_eq!(counts.get(&RuleId::LayoutClippedOverflow), Some(&3));
    assert_eq!(counts.get(&RuleId::A11yContrast), Some(&1));

    // Verify spans point into both `components.typ` and `main.typ`.
    let files: Vec<&str> = report
        .diagnostics
        .iter()
        .filter_map(|d| d.location.as_ref().map(|l| l.file.as_str()))
        .collect();
    assert!(files.iter().any(|f| f.ends_with("components.typ")));
    assert!(files.iter().any(|f| f.ends_with("main.typ")));
}

#[test]
fn fail_08_rotated_page_overflow() {
    let report = check_fixture(
        "fail/fail_08_rotated_overflow.typ",
        &EffectiveConfig::default(),
    );
    assert!(!report.ok);
    assert_eq!(report.diagnostics.len(), 1);
    assert_eq!(report.diagnostics[0].rule, RuleId::LayoutPageOverflow);
    assert_eq!(report.diagnostics[0].page, 1);
}

#[test]
fn extractor_and_rules_handle_100_page_document_cleanly() {
    let tmp = tempfile::tempdir().unwrap();
    let doc_path = tmp.path().join("stress_100p.typ");
    let mut src = String::from(
        r##"#set page(paper: "a4", margin: 20mm, footer: context [Page #counter(page).display()])
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))
"##,
    );
    for i in 1..=100 {
        src.push_str(&format!(
            "= Section {i}\n#lorem(90)\n#table(columns: (1fr, 1fr, 1fr), inset: 5pt, stroke: 0.4pt + gray, [Metric], [Target], [Actual], [KPI-{i}], [100], [98.5])\n#pagebreak(weak: true)\n"
        ));
    }
    std::fs::write(&doc_path, src).unwrap();

    let opts = WorldOptions {
        root: Some(tmp.path().to_path_buf()),
        package_path: None,
        package_cache_path: None,
        offline: true,
        sys_inputs: vec![],
        creation_timestamp: Some(1_797_000_000),
        features: vec![],
    };
    let report = check_file(
        Path::new(&doc_path),
        &opts,
        &EffectiveConfig::default(),
        Arc::clone(&EMBEDDED_FONTS),
    )
    .expect("100-page doc must compile")
    .report;

    assert_eq!(report.pages, 100);
    assert!(report.ok);
    assert!(
        report.diagnostics.is_empty(),
        "expected 0 findings on clean 100-pager, got {:?}",
        report.diagnostics
    );
}

// ---------------------------------------------------------------------------
// Audit-remediation regressions (K2, K3, contrast precision)
// ---------------------------------------------------------------------------

/// Compiles an inline Typst source in a fresh temp project and returns its report.
fn check_source(src: &str, cfg: &EffectiveConfig) -> typst_lens::model::Report {
    let tmp = tempfile::tempdir().unwrap();
    let doc_path = tmp.path().join("main.typ");
    std::fs::write(&doc_path, src).unwrap();
    let opts = WorldOptions {
        root: Some(tmp.path().to_path_buf()),
        package_path: None,
        package_cache_path: None,
        offline: true,
        sys_inputs: vec![],
        creation_timestamp: Some(1_797_000_000),
        features: vec![],
    };
    check_file(&doc_path, &opts, cfg, Arc::clone(&EMBEDDED_FONTS))
        .unwrap_or_else(|e| panic!("inline source failed to compile: {e:?}\n{src}"))
        .report
}

fn count_rule(report: &typst_lens::model::Report, rule: RuleId) -> usize {
    report.diagnostics.iter().filter(|d| d.rule == rule).count()
}

fn strict_cfg() -> EffectiveConfig {
    EffectiveConfig {
        strict: true,
        ..EffectiveConfig::default()
    }
}

const BODY_PREAMBLE: &str = r##"#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 12pt, fill: rgb("#0f172a"))
"##;

#[test]
fn k2_full_page_foreground_block_with_zero_margin_reports_text_overlap() {
    let src = r##"#set page(margin: 0pt)
#set text(font: "Libertinus Serif", size: 12pt, fill: rgb("#0f172a"))
#block(width: 100%, height: 100%)[#place(top + left)[1111111] #place(top + left)[2222222]]
"##;
    let report = check_source(src, &EffectiveConfig::default());
    assert!(
        count_rule(&report, RuleId::LayoutTextOverlap) >= 1,
        "full-page block collision must not be treated as bleed background: {:?}",
        report.diagnostics
    );
    assert!(!report.ok);
}

#[test]
fn k2_header_and_footer_collisions_are_reported() {
    for slot in ["header", "footer"] {
        let src = format!(
            r##"#set page(paper: "a4", margin: 25mm, {slot}: [#place(top + left)[AAAAAAAAAA] #place(top + left)[BBBBBBBBBB]])
#set text(font: "Libertinus Serif", size: 12pt, fill: rgb("#0f172a"))
Body text.
"##
        );
        let report = check_source(&src, &EffectiveConfig::default());
        assert!(
            count_rule(&report, RuleId::LayoutTextOverlap) >= 1,
            "colliding texts inside page({slot}: ...) must be reported: {:?}",
            report.diagnostics
        );
        assert!(!report.ok, "{slot} collision must fail");
    }
}

#[test]
fn k2_unrotated_opaque_watermark_background_and_artifact_are_free_foreground_is_flagged() {
    let body = r##"#set text(font: "Libertinus Serif", size: 12pt, fill: rgb("#0f172a"))
"##;
    let mark = r##"place(top + left, dx: 20mm, dy: 20mm, text(size: 12pt, fill: rgb("#0f172a"))[CONFIDENTIAL DRAFT])"##;

    // page(background: ...) — opaque, unrotated, alpha = 1.0 — must stay free.
    let background = format!(
        "#set page(paper: \"a4\", margin: 20mm, background: {mark})\n{body}CONFIDENTIAL DRAFT body text over the mark.\n"
    );
    let report = check_source(&background, &EffectiveConfig::default());
    assert_eq!(
        count_rule(&report, RuleId::LayoutTextOverlap),
        0,
        "page.background must never collide with body text: {:?}",
        report.diagnostics
    );

    // #pdf.artifact(kind: "watermark") — opaque, unrotated — must stay free.
    let artifact = format!(
        "#set page(paper: \"a4\", margin: 20mm)\n{body}#pdf.artifact(kind: \"watermark\")[#place(top + left, text(size: 12pt, fill: rgb(\"#0f172a\"))[CONFIDENTIAL DRAFT])]\nCONFIDENTIAL DRAFT body text over the mark.\n"
    );
    let report = check_source(&artifact, &EffectiveConfig::default());
    assert_eq!(
        count_rule(&report, RuleId::LayoutTextOverlap),
        0,
        "pdf.artifact(kind: \"watermark\") must never collide with body text: {:?}",
        report.diagnostics
    );

    // page(foreground: ...) is NOT an artifact in Typst 0.15.1 -> real collision (documented).
    let foreground = format!(
        "#set page(paper: \"a4\", margin: 20mm, foreground: {mark})\n{body}CONFIDENTIAL DRAFT body text over the mark.\n"
    );
    let report = check_source(&foreground, &EffectiveConfig::default());
    assert!(
        count_rule(&report, RuleId::LayoutTextOverlap) >= 1,
        "unrotated opaque page.foreground text over body text must be flagged: {:?}",
        report.diagnostics
    );
}

#[test]
fn k2_real_collision_survives_eleven_ignored_stacked_texts_and_is_not_truncated() {
    let src = format!(
        r##"{BODY_PREAMBLE}#for i in range(11) {{
  // typst-lens: ignore[layout/text-overlap]
  place(top + left, text(size: 12pt)[Stacked intentionally])
}}
#place(top + left, dy: 110pt)[Real collision one]
#place(top + left, dy: 110pt)[Real collision two]
"##
    );
    let report = check_source(&src, &strict_cfg());
    assert!(
        report.suppressed >= 55,
        "11 stacked texts = 55 suppressed pairs, got {}",
        report.suppressed
    );
    assert!(
        !report.truncated,
        "55 suppressed pairs must not exhaust the cap: {:?}",
        report.notes
    );
    let overlaps: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.rule == RuleId::LayoutTextOverlap)
        .collect();
    assert_eq!(
        overlaps.len(),
        1,
        "the unsuppressed collision must still be reported: {:?}",
        report.diagnostics
    );
    assert!(!report.ok, "unsuppressed collision must fail (exit 1)");
}

#[test]
fn k2_more_than_fifty_unsuppressed_overlaps_truncate_visibly_and_fail_strict() {
    let src = format!(
        r##"{BODY_PREAMBLE}#for i in range(12) {{
  place(top + left, text(size: 12pt)[Pile])
}}
"##
    );
    let report = check_source(&src, &EffectiveConfig::default());
    assert_eq!(count_rule(&report, RuleId::LayoutTextOverlap), 50);
    assert!(report.truncated, "66 pairs must trip the 50-diagnostic cap");
    assert!(
        !report.notes.is_empty(),
        "truncation must be explained in report notes"
    );

    // The collisions are errors by default, so also prove the strict path explicitly
    // with the overlap rule downgraded to a warning.
    let mut cfg = strict_cfg();
    cfg.severities
        .insert(RuleId::LayoutTextOverlap, Severity::Warn);
    let report = check_source(&src, &cfg);
    assert!(report.truncated);
    assert!(!report.ok, "--strict must fail on truncation / warnings");
}

#[test]
fn k2_hardcap_truncation_with_all_collisions_suppressed_fails_strict_only() {
    let src = format!(
        r##"{BODY_PREAMBLE}#for i in range(65) {{
  // typst-lens: ignore[layout/text-overlap]
  place(top + left, text(size: 12pt)[Stacked])
}}
"##
    );
    let report = check_source(&src, &EffectiveConfig::default());
    assert!(
        report.truncated,
        "65 stacked texts = 2080 candidate pairs > 2000 cap"
    );
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    assert!(!report.notes.is_empty());
    assert!(report.ok, "truncation alone must not fail without --strict");

    let strict = check_source(&src, &strict_cfg());
    assert!(strict.truncated);
    assert!(strict.diagnostics.is_empty());
    assert!(!strict.ok, "--strict must turn truncation into exit 1");
}

// --- K3: nested clip & outer container --------------------------------------

fn k3_report(inner_and_outer: &str) -> typst_lens::model::Report {
    let src = format!(
        "#set page(paper: \"a4\", margin: 20mm)\n#set text(font: \"Libertinus Serif\", size: 12pt, fill: rgb(\"#0f172a\"))\n{inner_and_outer}\n"
    );
    check_source(&src, &EffectiveConfig::default())
}

#[test]
fn k3_outer_block_with_inner_clip_reports_only_the_inner_clipping() {
    let report = k3_report(
        r#"#block(width: 120pt, height: 20pt)[#block(width: 100pt, height: 15pt, clip: true)[One \ Two \ Three]]"#,
    );
    assert!(count_rule(&report, RuleId::LayoutClippedOverflow) >= 1);
    assert_eq!(
        count_rule(&report, RuleId::LayoutBoxOverflow),
        0,
        "clipped text is not visible, so the outer block must not overflow: {:?}",
        report.diagnostics
    );
}

#[test]
fn k3_counterproof_without_inner_clip_reports_outer_box_overflow() {
    let report = k3_report(
        r#"#block(width: 120pt, height: 20pt)[#block(width: 100pt, height: 15pt)[One \ Two \ Three]]"#,
    );
    assert!(
        count_rule(&report, RuleId::LayoutBoxOverflow) >= 1,
        "{:?}",
        report.diagnostics
    );
    assert_eq!(count_rule(&report, RuleId::LayoutClippedOverflow), 0);
}

#[test]
fn k3_counterproof_protruding_inner_clip_still_overflows_outer_block() {
    let report = k3_report(
        r#"#block(width: 120pt, height: 20pt)[#block(width: 100pt, height: 40pt, clip: true)[One \ Two \ Three \ Four \ Five]]"#,
    );
    assert!(
        count_rule(&report, RuleId::LayoutBoxOverflow) >= 1,
        "visible part of the inner clip exceeds the 20pt outer block: {:?}",
        report.diagnostics
    );
}

#[test]
fn k3_counterproof_outer_clip_does_not_hide_inner_block_overflow() {
    let report = k3_report(
        r#"#block(width: 120pt, height: 50pt, clip: true)[#block(width: 100pt, height: 15pt)[One \ Two \ Three]]"#,
    );
    assert!(
        count_rule(&report, RuleId::LayoutBoxOverflow) >= 1,
        "inner block overflow must survive an enclosing clip: {:?}",
        report.diagnostics
    );
}

// --- Contrast precision ------------------------------------------------------

fn contrast_report(body: &str) -> typst_lens::model::Report {
    let src = format!(
        "#set page(paper: \"a4\", margin: 20mm)\n#set text(font: \"Libertinus Serif\", size: 12pt)\n{body}\n"
    );
    check_source(&src, &EffectiveConfig::default())
}

#[test]
fn contrast_scaled_font_size_is_not_treated_as_large_text() {
    let scaled = contrast_report(
        r##"#scale(50%)[#text(size: 20pt, fill: rgb("#888888"))[Scaled down text]]"##,
    );
    assert_eq!(
        count_rule(&scaled, RuleId::A11yContrast),
        1,
        "20pt @ 50% = 10pt effective -> 3.54:1 < 4.5:1: {:?}",
        scaled.diagnostics
    );

    let unscaled =
        contrast_report(r##"#text(size: 20pt, fill: rgb("#888888"))[Unscaled large text]"##);
    assert_eq!(
        count_rule(&unscaled, RuleId::A11yContrast),
        0,
        "unscaled 20pt #888 is large text (>= 3.0:1): {:?}",
        unscaled.diagnostics
    );
}

#[test]
fn contrast_opaque_card_over_gradient_is_measured_against_the_card() {
    let report = contrast_report(
        r##"#block(fill: gradient.linear(rgb("#1e3a8a"), rgb("#0ea5e9")), inset: 8pt)[#block(fill: white, inset: 6pt)[#text(fill: rgb("#aaaaaa"))[Faint on opaque white card]]]"##,
    );
    assert_eq!(
        count_rule(&report, RuleId::A11yContrast),
        1,
        "opaque white card must override the unclear gradient: {:?}",
        report.diagnostics
    );
}

#[test]
fn contrast_hint_on_dark_background_says_lighten_not_darken() {
    let report = contrast_report(
        r##"#block(fill: rgb("#1e3a5f"), inset: 8pt)[#text(fill: rgb("#334155"))[Dark on dark]]"##,
    );
    let diag = report
        .diagnostics
        .iter()
        .find(|d| d.rule == RuleId::A11yContrast)
        .unwrap_or_else(|| panic!("dark-on-dark must be flagged: {:?}", report.diagnostics));
    let hint = diag.hint.as_deref().unwrap_or_default();
    assert!(hint.contains("Lighten the text"), "hint was: {hint:?}");
    assert!(!hint.contains("Darken the text"), "hint was: {hint:?}");
}

// --- Justified hanging punctuation overhang (LTR and RTL) ---------------------------

#[test]
fn justified_hyphenated_paragraph_hyphen_overhang_is_not_box_overflow() {
    // Typst hangs line-final punctuation of justified lines into the right margin: the soft
    // hyphen of hyphenated lines (~0.15em) and trailing commas/periods (visible at 16pt).
    // That intentional overhang must not be reported as a block overflow.
    for size in ["11pt", "16pt"] {
        let src = format!(
            "#set text(font: \"Libertinus Serif\", size: {size})\n#set par(justify: true)\n#block(width: 6cm)[#lorem(150)]\n"
        );
        let report = check_source(&src, &strict_cfg());
        assert_eq!(
            count_rule(&report, RuleId::LayoutBoxOverflow),
            0,
            "{size}: {:?}",
            report.diagnostics
        );
        assert!(report.ok, "{size}: {:?}", report.diagnostics);
    }
}

#[test]
fn justified_paragraph_in_too_narrow_block_still_overflows() {
    // Counter-proof: a real overflow (an unbreakable digit run wider than the block) is
    // still reported with justification enabled.
    let src = "#set text(font: \"Libertinus Serif\", size: 11pt)\n#set par(justify: true)\n#block(width: 2cm)[0123456789012345678901234567890123456789]\n";
    let report = check_source(src, &EffectiveConfig::default());
    assert!(
        count_rule(&report, RuleId::LayoutBoxOverflow) >= 1,
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn justified_rtl_hebrew_hanging_punctuation_is_not_box_overflow() {
    // Typst hangs line-final RTL punctuation into the left margin.
    let src = concat!(
        "#set text(font: \"Libertinus Serif\", size: 20pt, dir: rtl, lang: \"he\")\n",
        "#set par(justify: true)\n",
        "#block(width: 200pt, height: 500pt)[\n",
        "  שלום עולם, זהו משפט ארוך בעברית כדי לבדוק שורות מיושרות עם סימני פיסוק. ",
        "עוד משפט נוסף, עם פסיקים ונקודות, כדי שהטקסט יישבר למספר שורות בתוך התיבה.\n",
        "]\n",
    );
    let report = check_source(src, &EffectiveConfig::default());
    assert_eq!(
        count_rule(&report, RuleId::LayoutBoxOverflow),
        0,
        "RTL hanging punctuation must not be reported as box overflow: {:?}",
        report.diagnostics
    );
}
