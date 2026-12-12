use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

fn bin() -> Command {
    assert_cmd::cargo::cargo_bin_cmd!("typst-lens")
}

#[test]
fn inline_and_trailing_ignores_suppress_diagnostics_and_count_suppressed() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("inline.typ");
    std::fs::write(
        &doc,
        r##"#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

// typst-lens: ignore[a11y/contrast] -- intentional muted caption
#text(fill: rgb("#B8C2CC"))[Suppressed by previous line comment]

#text(fill: rgb("#B8C2CC"))[Suppressed by trailing comment] // typst-lens: ignore[a11y/contrast]

#text(fill: rgb("#B8C2CC"))[Not suppressed — still reported]
"##,
    )
    .unwrap();

    let output = bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--format",
            "json",
            "--ignore-system-fonts",
            "--no-config",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let json: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(json["schema"], "typst-lens.report.v1");
    assert_eq!(json["summary"]["warnings"], 1);
    assert_eq!(json["summary"]["suppressed"], 2);
    assert_eq!(json["diagnostics"].as_array().unwrap().len(), 1);
    assert!(
        json["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Not suppressed")
    );
}

#[test]
fn string_literal_containing_ignore_directive_must_not_suppress() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("string_trap.typ");
    std::fs::write(
        &doc,
        r##"#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

#let trap = "// typst-lens: ignore[a11y/contrast]"
#text(fill: rgb("#B8C2CC"))[#trap]
"##,
    )
    .unwrap();

    let output = bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--format",
            "json",
            "--ignore-system-fonts",
            "--no-config",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let json: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(json["summary"]["warnings"], 1);
    assert_eq!(json["summary"]["suppressed"], 0);
}

#[test]
fn ignore_file_and_unknown_rule_warning_work() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("file_ignore.typ");
    std::fs::write(
        &doc,
        r##"// typst-lens: ignore-file[a11y/contrast]
// typst-lens: ignore[box-overflow]
#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt, fill: rgb("#0f172a"))

#text(fill: rgb("#B8C2CC"))[Muted line 1]
#text(fill: rgb("#CBD5E1"))[Muted line 2]
"##,
    )
    .unwrap();

    let assert = bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--format",
            "json",
            "--ignore-system-fonts",
            "--no-config",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("unknown rule `box-overflow`"));

    let json: Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    assert_eq!(json["summary"]["warnings"], 0);
    assert_eq!(json["summary"]["suppressed"], 2);
}

#[test]
fn init_generates_valid_config_and_auto_discovery_works() {
    let tmp = tempfile::tempdir().unwrap();

    // First init succeeds
    bin()
        .current_dir(tmp.path())
        .arg("init")
        .assert()
        .success()
        .stdout(predicate::str::contains("typst-lens.toml"));

    // Second init without --force fails with exit 2
    bin()
        .current_dir(tmp.path())
        .arg("init")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("already exists"));

    // Init with --force overwrites cleanly
    bin()
        .current_dir(tmp.path())
        .args(["init", "--force"])
        .assert()
        .success();

    // Run `check` inside a subdirectory so config auto-discovery finds parent `typst-lens.toml`
    let sub = tmp.path().join("docs");
    std::fs::create_dir_all(&sub).unwrap();
    let doc = sub.join("ok.typ");
    std::fs::write(
        &doc,
        r#"#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt)
Hello from a subdirectory with auto-discovered config.
"#,
    )
    .unwrap();

    bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--ignore-system-fonts",
            "--color",
            "never",
        ])
        .assert()
        .success();
}

#[test]
fn config_ignore_files_and_pages_and_cli_override_precedence() {
    let tmp = tempfile::tempdir().unwrap();
    let gen_dir = tmp.path().join("generated");
    std::fs::create_dir_all(&gen_dir).unwrap();

    std::fs::write(
        tmp.path().join("typst-lens.toml"),
        r#"
[project]
ignore_system_fonts = true

[rules]
"a11y/contrast" = "error"

[ignore]
pages = [1]
files = ["generated/*.typ"]
"#,
    )
    .unwrap();

    std::fs::write(
        gen_dir.join("part.typ"),
        r##"#text(fill: rgb("#B8C2CC"))[Ignored generated file contrast]"##,
    )
    .unwrap();

    let main = tmp.path().join("main.typ");
    std::fs::write(
        &main,
        r##"#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 10pt)
#text(fill: rgb("#B8C2CC"))[Ignored because page 1 is in ignore.pages]
#pagebreak()
#include "generated/part.typ"
#text(fill: rgb("#B8C2CC"))[Page 2 real contrast issue]
"##,
    )
    .unwrap();

    // Config escalates a11y/contrast to error -> fails on page 2 (page 1 skipped, generated/part.typ suppressed)
    let out = bin()
        .args(["check", main.to_str().unwrap(), "--format", "json"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let json: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(json["summary"]["errors"], 1);
    assert_eq!(json["summary"]["suppressed"], 1);
    assert_eq!(json["diagnostics"][0]["page"], 2);

    // CLI `--allow a11y/contrast` overrides config `"a11y/contrast" = "error"` -> exit 0!
    bin()
        .args([
            "check",
            main.to_str().unwrap(),
            "--allow",
            "a11y/contrast",
            "--format",
            "json",
        ])
        .assert()
        .success();
}

// ---------------------------------------------------------------------------
// Audit-remediation regressions (K4 comment targeting, pair suppression,
// README drop-shadow snippet, config-relative `[ignore].files`)
// ---------------------------------------------------------------------------

const PRE: &str = r##"#set page(paper: "a4", margin: 20mm)
#set text(font: "Libertinus Serif", size: 12pt, fill: rgb("#0f172a"))

"##;

/// Verbatim drop-shadow example from the README (must stay byte-identical and pass
/// standalone on a default white Typst page, even under `--strict`).
const README_SNIPPET: &str = r##"// Intentional drop-shadow overlay (overlap + contrast suppressed) and muted caption
#place(top + left)[#text(size: 16pt, weight: "bold")[Heading]]
// typst-lens: ignore[layout/text-overlap, a11y/contrast]
#place(top + left, dx: 1pt, dy: 1pt)[#text(size: 16pt, weight: "bold", fill: rgb("#cbd5e1"))[Heading]]

#v(28pt)
#text(fill: rgb("#94a3b8"))[Muted caption] // typst-lens: ignore[a11y/contrast]
"##;

/// Writes `src` to a temp file, runs `check --format json` and returns `(exit code, JSON)`.
fn check_json(src: &str) -> (i32, Value) {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("doc.typ");
    std::fs::write(&doc, src).unwrap();
    let out = bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--format",
            "json",
            "--ignore-system-fonts",
            "--no-config",
        ])
        .output()
        .unwrap();
    let json: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "stdout is not JSON ({e}): {}",
            String::from_utf8_lossy(&out.stdout)
        )
    });
    (out.status.code().unwrap(), json)
}

fn rules_of(json: &Value) -> Vec<String> {
    json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["rule"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn k4_prefix_block_comment_targets_its_own_line_not_the_next_one() {
    let src = format!(
        "{PRE}/* typst-lens: ignore[a11y/contrast] */ #text(fill: rgb(\"#aaaaaa\"))[Muted first]\n\n#text(fill: rgb(\"#aaaaaa\"))[Unignored second]\n"
    );
    let (code, json) = check_json(&src);
    assert_eq!(code, 0, "contrast is a warning by default");
    assert_eq!(json["summary"]["suppressed"], 1);
    assert_eq!(json["summary"]["warnings"], 1);
    let diags = json["diagnostics"].as_array().unwrap();
    assert_eq!(diags.len(), 1);
    assert!(
        diags[0]["message"]
            .as_str()
            .unwrap()
            .contains("Unignored second"),
        "the second line must stay reported: {}",
        diags[0]["message"]
    );
}

#[test]
fn k4_two_comments_on_one_line_target_the_following_code_line() {
    let src = format!(
        "{PRE}/* note */ // typst-lens: ignore[a11y/contrast]\n#text(fill: rgb(\"#aaaaaa\"))[Muted below]\n\n#text(fill: rgb(\"#aaaaaa\"))[Unignored later]\n"
    );
    let (code, json) = check_json(&src);
    assert_eq!(code, 0);
    assert_eq!(json["summary"]["suppressed"], 1);
    assert_eq!(json["summary"]["warnings"], 1);
    assert!(
        json["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Unignored later")
    );
}

#[test]
fn k4_multiline_block_comment_with_code_after_close_targets_end_line_only() {
    let src = format!(
        "{PRE}/* typst-lens: ignore[a11y/contrast]\n   because the caption is decorative */ #text(fill: rgb(\"#aaaaaa\"))[Muted on end line]\n#text(fill: rgb(\"#aaaaaa\"))[Directly following line]\n"
    );
    let (code, json) = check_json(&src);
    assert_eq!(code, 0);
    assert_eq!(json["summary"]["suppressed"], 1);
    assert_eq!(json["summary"]["warnings"], 1);
    assert!(
        json["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Directly following line"),
        "only the end line may be suppressed: {}",
        json["diagnostics"][0]["message"]
    );
}

#[test]
fn k4_overlap_pair_is_suppressed_from_either_side_and_reports_related_location_otherwise() {
    // Case A: ignore above the FIRST #place.
    let a = format!(
        "{PRE}// typst-lens: ignore[layout/text-overlap]\n#place(top + left)[First collision text]\n#place(top + left)[Second collision text]\n"
    );
    let (code, json) = check_json(&a);
    assert_eq!(code, 0, "ignore above the first element: {json}");
    assert_eq!(json["summary"]["suppressed"], 1);
    assert_eq!(json["summary"]["errors"], 0);
    assert!(json["diagnostics"].as_array().unwrap().is_empty());

    // Case B: ignore above the SECOND #place.
    let b = format!(
        "{PRE}#place(top + left)[First collision text]\n// typst-lens: ignore[layout/text-overlap]\n#place(top + left)[Second collision text]\n"
    );
    let (code, json) = check_json(&b);
    assert_eq!(code, 0, "ignore above the second element: {json}");
    assert_eq!(json["summary"]["suppressed"], 1);
    assert_eq!(json["summary"]["errors"], 0);
    assert!(json["diagnostics"].as_array().unwrap().is_empty());

    // Counter-proof: no ignore -> exit 1, and the other side is listed as related location.
    let none = format!(
        "{PRE}#place(top + left)[First collision text]\n#place(top + left)[Second collision text]\n"
    );
    let (code, json) = check_json(&none);
    assert_eq!(code, 1);
    assert_eq!(json["summary"]["suppressed"], 0);
    let diag = &json["diagnostics"][0];
    assert_eq!(diag["rule"], "layout/text-overlap");
    let related = diag["related_locations"]
        .as_array()
        .unwrap_or_else(|| panic!("related_locations missing: {diag}"));
    assert_eq!(related.len(), 1);
    assert_ne!(related[0]["line"], diag["location"]["line"]);
}

#[test]
fn readme_drop_shadow_snippet_is_clean_with_ignores_and_fails_without() {
    let readme = include_str!("../README.md").replace("\r\n", "\n");
    assert!(
        readme.contains(README_SNIPPET),
        "README.md must contain the exact verified drop-shadow snippet"
    );

    // Standalone on a plain default white page: 0 findings, 3 suppressed, exit 0 even with --strict.
    let (code, json) = check_json(README_SNIPPET);
    assert_eq!(code, 0, "README snippet must pass standalone: {json}");
    assert_eq!(json["summary"]["errors"], 0);
    assert_eq!(json["summary"]["warnings"], 0);
    assert_eq!(json["summary"]["suppressed"], 3);
    assert!(json["diagnostics"].as_array().unwrap().is_empty());

    // Without the ignore comments: both rules fire and the run fails.
    let stripped: String = README_SNIPPET
        .lines()
        .filter(|l| l.trim() != "// typst-lens: ignore[layout/text-overlap, a11y/contrast]")
        .map(|l| l.replace(" // typst-lens: ignore[a11y/contrast]", ""))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!stripped.contains("typst-lens: ignore["));
    let (code, json) = check_json(&format!("{stripped}\n"));
    assert_eq!(code, 1, "{json}");
    assert_eq!(json["summary"]["suppressed"], 0);
    let rules = rules_of(&json);
    assert!(
        rules.iter().any(|r| r == "layout/text-overlap"),
        "{rules:?}"
    );
    assert!(rules.iter().any(|r| r == "a11y/contrast"), "{rules:?}");
    let overlap = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["rule"] == "layout/text-overlap")
        .unwrap();
    assert!(
        !overlap["related_locations"].as_array().unwrap().is_empty(),
        "related_locations must be populated for un-ignored overlaps: {overlap}"
    );
}

#[test]
fn config_ignore_files_matching_related_location_suppresses_overlap() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("generated")).unwrap();
    std::fs::write(
        tmp.path().join("generated/part.typ"),
        "#place(top + left)[Second collision text]\n",
    )
    .unwrap();
    let main = tmp.path().join("main.typ");
    std::fs::write(
        &main,
        format!("{PRE}#place(top + left)[First collision text]\n#include \"generated/part.typ\"\n"),
    )
    .unwrap();

    let run = |extra: &[&str]| {
        let out = bin()
            .args([
                "check",
                main.to_str().unwrap(),
                "--format",
                "json",
                "--ignore-system-fonts",
            ])
            .args(extra)
            .output()
            .unwrap();
        let json: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "stdout not JSON ({e}): {} / stderr: {}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.code().unwrap(), json)
    };

    // Without the config: one overlap whose primary location is in `main.typ` and whose
    // related location is the ignored-to-be file `generated/part.typ`.
    let (code, json) = run(&["--no-config"]);
    assert_eq!(code, 1, "{json}");
    let diags = json["diagnostics"].as_array().unwrap();
    assert_eq!(diags.len(), 1, "{json}");
    let diag = &diags[0];
    assert_eq!(diag["rule"], "layout/text-overlap");
    assert_eq!(diag["location"]["file"], "main.typ", "{diag}");
    let related = diag["related_locations"].as_array().unwrap();
    assert_eq!(related.len(), 1, "{diag}");
    assert_eq!(related[0]["file"], "generated/part.typ", "{diag}");
    assert_eq!(related[0]["origin"], "project");

    // `[ignore].files` matching only the related file suppresses the overlap.
    let cfg = tmp.path().join("typst-lens.toml");
    std::fs::write(&cfg, "[ignore]\nfiles = [\"generated/*.typ\"]\n").unwrap();
    let (code, json) = run(&["--config", cfg.to_str().unwrap(), "--strict"]);
    assert_eq!(code, 0, "{json}");
    assert_eq!(json["summary"]["suppressed"], 1, "{json}");
    assert_eq!(json["summary"]["errors"], 0);
    assert!(json["diagnostics"].as_array().unwrap().is_empty());

    // Counter-proof: a pattern matching neither file keeps the finding.
    std::fs::write(&cfg, "[ignore]\nfiles = [\"vendor/*.typ\"]\n").unwrap();
    let (code, json) = run(&["--config", cfg.to_str().unwrap()]);
    assert_eq!(code, 1, "{json}");
    assert_eq!(json["summary"]["suppressed"], 0);
}

#[test]
fn config_ignore_files_resolve_relative_to_config_dir_without_root() {
    let tmp = tempfile::tempdir().unwrap();
    let project = tmp.path().join("project");
    std::fs::create_dir_all(project.join("generated")).unwrap();
    std::fs::create_dir_all(project.join("src")).unwrap();
    std::fs::write(
        project.join("typst-lens.toml"),
        "[project]\nignore_system_fonts = true\n\n[rules]\n\"a11y/contrast\" = \"error\"\n\n[ignore]\nfiles = [\"generated/*.typ\"]\n",
    )
    .unwrap();
    let defect = r##"#text(fill: rgb("#B8C2CC"))[Muted generated defect]"##;
    std::fs::write(project.join("generated/one.typ"), defect).unwrap();
    std::fs::write(project.join("src/two.typ"), defect).unwrap();

    let run = |cwd: &std::path::Path, input: &str| {
        let out = bin()
            .current_dir(cwd)
            .args(["check", input, "--format", "json"])
            .output()
            .unwrap();
        let json: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "stdout not JSON ({e}): {} / stderr: {}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.code().unwrap(), json)
    };

    // Relative invocation from the project directory, no `--root`.
    let (code, json) = run(&project, "generated/one.typ");
    assert_eq!(code, 0, "{json}");
    assert!(json["summary"]["suppressed"].as_u64().unwrap() >= 1);
    assert!(json["diagnostics"].as_array().unwrap().is_empty());

    // Absolute invocation from an unrelated working directory, no `--root`.
    let elsewhere = tmp.path().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let abs = project.join("generated/one.typ");
    let (code, json) = run(&elsewhere, abs.to_str().unwrap());
    assert_eq!(code, 0, "{json}");
    assert!(json["summary"]["suppressed"].as_u64().unwrap() >= 1);

    // Counter-proof: a file outside `generated/` is NOT ignored.
    let (code, json) = run(&project, "src/two.typ");
    assert_eq!(code, 1, "{json}");
    assert_eq!(json["summary"]["suppressed"], 0);
    assert_eq!(json["summary"]["errors"], 1);
}
