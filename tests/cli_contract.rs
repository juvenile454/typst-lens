use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

fn bin() -> Command {
    assert_cmd::cargo::cargo_bin_cmd!("typst-lens")
}

fn fixture(rel: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(rel)
        .to_string_lossy()
        .into_owned()
}

fn fixtures_root() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .to_string_lossy()
        .into_owned()
}

/// Captured result of one CLI invocation.
struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Run {
    fn json(&self) -> Value {
        serde_json::from_str(&self.stdout)
            .unwrap_or_else(|e| panic!("stdout is not JSON ({e}):\n{}", self.stdout))
    }
}

fn run_in(cwd: Option<&Path>, args: &[&str]) -> Run {
    let mut cmd = bin();
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let out = cmd.args(args).output().unwrap();
    Run {
        code: out.status.code().expect("process terminated by signal"),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

/// `typst-lens check <doc> -f <format> --no-config --color never <extra...>`.
fn check(doc: &Path, format: &str, extra: &[&str]) -> Run {
    let mut args = vec![
        "check",
        doc.to_str().unwrap(),
        "-f",
        format,
        "--no-config",
        "--color",
        "never",
    ];
    args.extend_from_slice(extra);
    run_in(None, &args)
}

fn write_doc(dir: &Path, name: &str, content: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path
}

/// Writes only the embedded `DejaVu Sans Mono` faces into a fresh temp dir.
///
/// Using the fonts embedded in `typst-assets` keeps the tests independent of system fonts
/// (no hardcoded Linux font directories) on Linux, macOS and Windows. Requires the
/// default `embedded-fonts` feature (`typst_kit::fonts::embedded`).
#[cfg(feature = "embedded-fonts")]
fn dejavu_mono_only_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut written = 0;
    for (font, info) in typst_kit::fonts::embedded() {
        if info.family != "DejaVu Sans Mono" {
            continue;
        }
        let bytes = typst_kit::fonts::FontSource::load(&font)
            .expect("embedded font loads")
            .data()
            .as_slice()
            .to_vec();
        std::fs::write(dir.path().join(format!("dejavu-mono-{written}.ttf")), bytes).unwrap();
        written += 1;
    }
    assert!(written > 0, "no embedded DejaVu Sans Mono face found");
    dir
}

/// Flags that restrict font discovery to exactly one directory.
#[cfg(feature = "embedded-fonts")]
fn only_font_dir(dir: &str) -> [&str; 4] {
    [
        "--ignore-system-fonts",
        "--ignore-embedded-fonts",
        "--font-path",
        dir,
    ]
}

/// All four output formats of one invocation (same document, same flags).
struct AllFormats {
    pretty: Run,
    short: Run,
    json: Value,
    sarif: Value,
}

fn run_all_formats(doc: &Path, extra: &[&str], expected_code: i32) -> AllFormats {
    let go = |format: &str| {
        let run = check(doc, format, extra);
        assert_eq!(
            run.code, expected_code,
            "format {format}: unexpected exit code\nstdout:\n{}\nstderr:\n{}",
            run.stdout, run.stderr
        );
        run
    };
    let json = go("json").json();
    let sarif = go("sarif").json();
    AllFormats {
        pretty: go("pretty"),
        short: go("short"),
        json,
        sarif,
    }
}

fn sarif_notifications(sarif: &Value) -> Vec<(String, String)> {
    sarif["runs"][0]["invocations"][0]["toolExecutionNotifications"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|n| {
                    (
                        n["descriptor"]["id"].as_str().unwrap().to_string(),
                        n["message"]["text"].as_str().unwrap().to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn has_sarif_notification(sarif: &Value, id: &str, needle: &str) -> bool {
    sarif_notifications(sarif)
        .iter()
        .any(|(i, m)| i == id && m.contains(needle))
}

fn json_notes_contain(json: &Value, needle: &str) -> bool {
    json["notes"]
        .as_array()
        .is_some_and(|n| n.iter().any(|v| v.as_str().unwrap().contains(needle)))
}

/// Equivalent of JavaScript's `decodeURIComponent` for one URI path segment.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap();
            out.push(u8::from_str_radix(hex, 16).unwrap());
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

const MISSING_GLYPH_DOC: &str =
    "#set page(width: 200pt, height: 100pt)\n#text(fallback: false)[#\"\\u{1F680}\"]\n";

#[test]
fn exit_codes_0_1_2_and_strict_mode() {
    // Exit 0 on clean document
    bin()
        .args([
            "check",
            &fixture("ok/15_tight_dashboard.typ"),
            "--ignore-system-fonts",
            "--no-config",
            "--color",
            "never",
        ])
        .assert()
        .code(0)
        .stdout(predicate::str::contains("ok:"));

    // Exit 1 on error findings
    bin()
        .args([
            "check",
            &fixture("fail/fail_01_missing_glyph.typ"),
            "--ignore-system-fonts",
            "--no-config",
            "--color",
            "never",
        ])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("glyph/missing"));

    // Warn-only document: Exit 0 normally, Exit 1 with --strict
    bin()
        .args([
            "check",
            &fixture("fail/fail_06_low_contrast.typ"),
            "--ignore-system-fonts",
            "--no-config",
            "--color",
            "never",
        ])
        .assert()
        .code(0);

    bin()
        .args([
            "check",
            &fixture("fail/fail_06_low_contrast.typ"),
            "--strict",
            "--ignore-system-fonts",
            "--no-config",
            "--color",
            "never",
        ])
        .assert()
        .code(1);

    // Exit 2 on missing input file
    bin()
        .args(["check", "/nonexistent/path/does_not_exist.typ"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("error:"));

    // Exit 2 on Typst syntax error
    let tmp = tempfile::tempdir().unwrap();
    let bad = tmp.path().join("syntax_err.typ");
    std::fs::write(&bad, "#let broken = (\n").unwrap();
    bin()
        .args([
            "check",
            bad.to_str().unwrap(),
            "--ignore-system-fonts",
            "--color",
            "never",
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("unclosed delimiter"));
}

#[test]
fn offline_mode_blocks_uncached_preview_package_with_exit_2() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("pkg.typ");
    let pkg_cache = tmp.path().join("pkg_cache");
    std::fs::create_dir_all(&pkg_cache).unwrap();
    std::fs::write(
        &doc,
        "#import \"@preview/nonexistent-pkg-for-test:0.1.0\": *\nHello\n",
    )
    .unwrap();

    bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--offline",
            "--package-cache-path",
            pkg_cache.to_str().unwrap(),
            "--ignore-system-fonts",
            "--color",
            "never",
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("network disabled (--offline)"));
}

#[test]
fn json_single_and_batch_schemas_and_determinism() {
    let args = [
        "check",
        &fixture("fail/fail_03_box_overflow.typ"),
        "--root",
        &fixtures_root(),
        "--format",
        "json",
        "--ignore-system-fonts",
        "--no-config",
    ];
    let out1 = bin()
        .args(args)
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out2 = bin()
        .args(args)
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();

    let j1: Value = serde_json::from_slice(&out1).unwrap();
    let j2: Value = serde_json::from_slice(&out2).unwrap();
    assert_eq!(j1["schema"], "typst-lens.report.v1");
    assert_eq!(j1["tool"]["name"], "typst-lens");
    assert_eq!(j1["tool"]["typst_version"], "0.15.1");
    assert_eq!(j1["ok"], false);
    assert_eq!(j1["summary"]["pages"], 1);
    assert_eq!(j1["summary"]["errors"], 4);
    // Diagnostics array must be byte-for-byte deterministic across runs.
    assert_eq!(j1["diagnostics"], j2["diagnostics"]);

    // Multi-file check emits `typst-lens.batch.v1`
    let batch_out = bin()
        .args([
            "check",
            &fixture("ok/15_tight_dashboard.typ"),
            &fixture("fail/fail_01_missing_glyph.typ"),
            "--root",
            &fixtures_root(),
            "--format",
            "json",
            "--ignore-system-fonts",
            "--no-config",
        ])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let batch: Value = serde_json::from_slice(&batch_out).unwrap();
    assert_eq!(batch["schema"], "typst-lens.batch.v1");
    assert_eq!(batch["ok"], false);
    assert_eq!(batch["reports"].as_array().unwrap().len(), 2);
    assert_eq!(batch["reports"][0]["ok"], true);
    assert_eq!(batch["reports"][1]["ok"], false);
}

#[test]
fn sarif_2_1_0_structure_is_valid() {
    let out = bin()
        .args([
            "check",
            &fixture("fail/fail_02_clipped_overflow.typ"),
            "--root",
            &fixtures_root(),
            "--format",
            "sarif",
            "--ignore-system-fonts",
            "--no-config",
        ])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();

    let sarif: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(sarif["version"], "2.1.0");
    assert_eq!(
        sarif["$schema"],
        "https://json.schemastore.org/sarif-2.1.0.json"
    );
    let runs = sarif["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["tool"]["driver"]["name"], "typst-lens");
    assert_eq!(
        runs[0]["tool"]["driver"]["rules"].as_array().unwrap().len(),
        6
    );

    // OASIS SARIF 2.1.0 §3.14.27: Typst columns are Unicode code points.
    assert_eq!(runs[0]["columnKind"], "unicodeCodePoints");

    let results = runs[0]["results"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    for r in results {
        assert_eq!(r["ruleId"], "layout/clipped-overflow");
        assert_eq!(r["level"], "error");
        assert!(!r["message"]["text"].as_str().unwrap().is_empty());
        let phys = &r["locations"][0]["physicalLocation"];
        assert!(!phys["artifactLocation"]["uri"].as_str().unwrap().is_empty());
        assert!(phys["region"]["startLine"].as_u64().unwrap() >= 1);
        assert!(phys["region"]["startColumn"].as_u64().unwrap() >= 1);
        // GitHub computes its own line hash; we must not emit a (non-normative) one.
        assert!(r.get("partialFingerprints").is_none(), "{r}");
        assert!(!r.to_string().contains("primaryLocationLineHash"));
    }

    // `executionSuccessful` = the tool ran to completion (§3.20.14), `exitCode` = 1 (§3.20.15).
    let inv = &runs[0]["invocations"][0];
    assert_eq!(inv["executionSuccessful"], true);
    assert_eq!(inv["exitCode"], 1);
    assert!(
        inv.get("toolExecutionNotifications").is_none(),
        "no notifications expected: {inv}"
    );
}

#[test]
fn sarif_clean_file_reports_exit_code_0_and_no_fingerprints() {
    let out = bin()
        .args([
            "check",
            &fixture("ok/15_tight_dashboard.typ"),
            "--root",
            &fixtures_root(),
            "--format",
            "sarif",
            "--ignore-system-fonts",
            "--no-config",
        ])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let sarif: Value = serde_json::from_slice(&out).unwrap();
    let run = &sarif["runs"][0];
    assert_eq!(run["columnKind"], "unicodeCodePoints");
    assert_eq!(run["results"].as_array().unwrap().len(), 0);
    assert_eq!(run["invocations"][0]["executionSuccessful"], true);
    assert_eq!(run["invocations"][0]["exitCode"], 0);
    assert!(!sarif.to_string().contains("primaryLocationLineHash"));
}

#[test]
fn sarif_column_is_one_based_unicode_code_point_column() {
    let tmp = tempfile::tempdir().unwrap();
    // The non-BMP emoji (4 UTF-8 bytes, 2 UTF-16 units) precedes the finding on the same line.
    let src = "#set page(width: 200pt, height: 100pt)\n\
               /* \u{1F680} */ #text(fallback: false)[Go #\"\\u{1F680}\"]\n";
    let doc = write_doc(tmp.path(), "emoji.typ", src);

    let line = src.lines().nth(1).unwrap();
    let marker = "\"\\u{1F680}\"";
    let byte_idx = line.find(marker).unwrap();
    let code_point_col = line[..byte_idx].chars().count() + 1;
    let byte_col = byte_idx + 1;
    assert_eq!(byte_col, code_point_col + 3, "emoji must skew byte columns");

    let run = check(&doc, "sarif", &["--ignore-system-fonts"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    let sarif = run.json();
    let results = sarif["runs"][0]["results"].as_array().unwrap();
    assert_eq!(results.len(), 1, "{results:?}");
    assert_eq!(results[0]["ruleId"], "glyph/missing");
    let region = &results[0]["locations"][0]["physicalLocation"]["region"];
    assert_eq!(region["startLine"], 2);
    assert_eq!(region["startColumn"], code_point_col as u64);

    // The JSON report uses the same code point columns.
    let json = check(&doc, "json", &["--ignore-system-fonts"]).json();
    assert_eq!(
        json["diagnostics"][0]["location"]["column"],
        code_point_col as u64
    );
}

#[test]
fn sarif_uri_percent_encodes_special_characters_per_segment() {
    let tmp = tempfile::tempdir().unwrap();
    let name = "user#100% draft.typ";
    write_doc(tmp.path(), name, MISSING_GLYPH_DOC);

    let run = run_in(
        Some(tmp.path()),
        &[
            "check",
            name,
            "-f",
            "sarif",
            "--no-config",
            "--ignore-system-fonts",
        ],
    );
    assert_eq!(run.code, 1, "{}", run.stderr);
    let sarif = run.json();
    let uri = sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["artifactLocation"]
        ["uri"]
        .as_str()
        .unwrap();
    assert_eq!(uri, "user%23100%25%20draft.typ");
    assert!(uri.ends_with("user%23100%25%20draft.typ"));
    assert!(!uri.contains('#') && !uri.contains(' ') && !uri.contains("% "));
    // `decodeURIComponent` round trip.
    assert_eq!(percent_decode(uri), name);

    // The same encoding applies to the fallback URI used by notifications without a span:
    // an empty `--font-path` produces such a note.
    let empty_fonts = tempfile::tempdir().unwrap();
    let run = run_in(
        Some(tmp.path()),
        &[
            "check",
            name,
            "-f",
            "sarif",
            "--no-config",
            "--ignore-system-fonts",
            "--font-path",
            empty_fonts.path().to_str().unwrap(),
        ],
    );
    assert_eq!(run.code, 1, "{}", run.stderr);
    let sarif = run.json();
    let notifs = sarif["runs"][0]["invocations"][0]["toolExecutionNotifications"]
        .as_array()
        .expect("empty font path must produce a notification");
    assert!(!notifs.is_empty());
    for n in notifs {
        let uri = n["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
            .as_str()
            .unwrap();
        assert_eq!(uri, "user%23100%25%20draft.typ", "{n}");
    }
}

#[test]
fn sarif_uri_keeps_directory_components_for_root_outside_or_above_cwd() {
    let base = tempfile::tempdir().unwrap();
    let proj = base.path().join("proj");
    let doc_dir = proj.join("my dir");
    let inner = doc_dir.join("inner");
    let work = base.path().join("work");
    for d in [&inner, &work] {
        std::fs::create_dir_all(d).unwrap();
    }
    let doc = write_doc(&doc_dir, "doc#1.typ", MISSING_GLYPH_DOC);
    let doc_s = doc.to_str().unwrap();
    let root_s = proj.to_str().unwrap();

    let uri_from = |cwd: &Path| -> String {
        let run = run_in(
            Some(cwd),
            &[
                "check",
                doc_s,
                "--root",
                root_s,
                "-f",
                "sarif",
                "--no-config",
                "--ignore-system-fonts",
            ],
        );
        assert_eq!(run.code, 1, "{}", run.stderr);
        let sarif = run.json();
        assert_eq!(sarif["runs"][0]["results"].as_array().unwrap().len(), 1);
        sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["artifactLocation"]
            ["uri"]
            .as_str()
            .unwrap()
            .to_string()
    };

    // cwd is a sibling directory of the project root (outside it).
    assert_eq!(uri_from(&work), "../proj/my%20dir/doc%231.typ");
    // cwd is inside the root, above/below the document: still relative, never dropped.
    assert_eq!(uri_from(&doc_dir), "doc%231.typ");
    assert_eq!(uri_from(&inner), "../doc%231.typ");
    // cwd is the project root itself: the directory prefix survives.
    assert_eq!(uri_from(&proj), "my%20dir/doc%231.typ");
}

#[test]
fn sarif_and_json_expose_related_locations_for_text_overlap() {
    let args = |format: &'static str| {
        [
            "check",
            "tests/fixtures/fail/fail_05_text_overlap.typ",
            "--root",
            "tests/fixtures",
            "-f",
            format,
            "--ignore-system-fonts",
            "--no-config",
        ]
    };
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let sarif_run = run_in(Some(&manifest_dir), &args("sarif"));
    assert_eq!(sarif_run.code, 1, "{}", sarif_run.stderr);
    let sarif = sarif_run.json();
    let overlaps: Vec<&Value> = sarif["runs"][0]["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["ruleId"] == "layout/text-overlap")
        .collect();
    assert!(!overlaps.is_empty());
    let mut with_related = 0;
    for r in &overlaps {
        let Some(related) = r.get("relatedLocations") else {
            continue;
        };
        with_related += 1;
        let related = related.as_array().unwrap();
        assert!(!related.is_empty());
        let primary = &r["locations"][0]["physicalLocation"];
        for (i, rel) in related.iter().enumerate() {
            assert_eq!(rel["id"], (i + 1) as u64);
            let phys = &rel["physicalLocation"];
            assert_eq!(
                phys["artifactLocation"]["uri"],
                "tests/fixtures/fail/fail_05_text_overlap.typ"
            );
            assert!(phys["region"]["startLine"].as_u64().unwrap() >= 1);
            assert!(phys["region"]["startColumn"].as_u64().unwrap() >= 1);
            assert!(!rel["message"]["text"].as_str().unwrap().is_empty());
            // Two distinct locations collide.
            assert_ne!(phys["region"], primary["region"], "{r}");
        }
    }
    assert!(with_related > 0, "no overlap finding had relatedLocations");

    let json = run_in(Some(&manifest_dir), &args("json")).json();
    let json_with_related = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["rule"] == "layout/text-overlap" && d.get("related_locations").is_some())
        .count();
    assert_eq!(json_with_related, with_related);
    // Diagnostics without a second location omit the key entirely.
    for d in json["diagnostics"].as_array().unwrap() {
        if let Some(rel) = d.get("related_locations") {
            assert!(!rel.as_array().unwrap().is_empty());
            assert_eq!(rel[0]["origin"], "project");
        }
    }
}

#[test]
fn cli_flags_margin_pages_severity_and_sys_inputs() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("flags.typ");
    std::fs::write(
        &doc,
        r##"#set page(paper: "a4", margin: 6mm)
#set text(font: "Libertinus Serif", size: 10pt)
Mode: #sys.inputs.at("mode", default: "unset")
#place(top + right, dx: 2mm)[Near right edge]
#pagebreak()
#text(fill: rgb("#B8C2CC"))[Page 2 low contrast]
"##,
    )
    .unwrap();

    // Without --margin: page 1 has 0 errors, page 2 has 1 contrast warn -> Exit 0
    bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--input",
            "mode=ci",
            "--ignore-system-fonts",
            "--no-config",
            "--color",
            "never",
        ])
        .assert()
        .code(0);

    // With --margin 15mm: text at 6mm margin exceeds 15mm safety margin -> Exit 1!
    bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--margin",
            "15mm",
            "--pages",
            "1",
            "--format",
            "short",
            "--ignore-system-fonts",
            "--no-config",
            "--color",
            "never",
        ])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("layout/page-overflow"));

    // Restricting to --pages 1 with --deny a11y/contrast skips page 2 warning -> Exit 0!
    bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--pages",
            "1",
            "--deny",
            "a11y/contrast",
            "--ignore-system-fonts",
            "--no-config",
            "--color",
            "never",
        ])
        .assert()
        .code(0);

    // Restricting to --pages 2 with --deny a11y/contrast fails -> Exit 1!
    bin()
        .args([
            "check",
            doc.to_str().unwrap(),
            "--pages",
            "2",
            "--deny",
            "a11y/contrast",
            "--ignore-system-fonts",
            "--no-config",
            "--color",
            "never",
        ])
        .assert()
        .code(1);
}

#[test]
fn rules_subcommand_pretty_and_json() {
    bin()
        .args(["rules"])
        .assert()
        .success()
        .stdout(predicate::str::contains("glyph/missing"))
        .stdout(predicate::str::contains("a11y/contrast"));

    let out = bin()
        .args(["rules", "--format", "json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let json: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(json["schema"], "typst-lens.rules.v1");
    assert_eq!(json["rules"].as_array().unwrap().len(), 6);

    // L1: APCA was removed; `a11y/contrast` is WCAG 2.1 AA only.
    let json_text = String::from_utf8(out).unwrap().to_ascii_lowercase();
    assert!(!json_text.contains("apca"), "{json_text}");
    let contrast = json["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == "a11y/contrast")
        .unwrap();
    assert!(
        contrast["summary"]
            .as_str()
            .unwrap()
            .contains("WCAG 2.1 AA")
    );
    let options: Vec<&str> = contrast["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o.as_str().unwrap())
        .collect();
    assert!(options.iter().any(|o| o.starts_with("min_ratio")));
    assert!(options.iter().any(|o| o.starts_with("min_large_ratio")));
    assert!(
        !options
            .iter()
            .any(|o| o.starts_with("standard") || o.contains("lc")),
        "{options:?}"
    );

    let pretty = run_in(None, &["rules", "--format", "pretty"]);
    assert_eq!(pretty.code, 0);
    assert!(!pretty.stdout.to_ascii_lowercase().contains("apca"));
    assert!(pretty.stdout.contains("WCAG 2.1 AA"));
}

#[test]
fn contrast_metrics_declare_wcag21_without_apca() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let run = run_in(
        Some(&manifest_dir),
        &[
            "check",
            "examples/broken-report.typ",
            "--config",
            "examples/typst-lens.toml",
            "--ignore-system-fonts",
            "--format",
            "json",
        ],
    );
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(!run.stdout.to_ascii_lowercase().contains("apca"));
    let json = run.json();
    let contrast: Vec<&Value> = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["rule"] == "a11y/contrast")
        .collect();
    assert_eq!(contrast.len(), 1);
    let metrics = contrast[0]["metrics"].as_object().unwrap();
    assert_eq!(metrics["standard"], "wcag21");
    assert!(metrics.get("apca_lc").is_none(), "{metrics:?}");
    assert!(metrics["wcag_ratio"].as_f64().unwrap() < 4.5);
}

#[test]
fn quick_start_reports_match_the_documented_before_and_after() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let args = ["--ignore-system-fonts", "--offline", "--format", "json"];
    let mut before = vec!["check", "examples/broken-report.typ"];
    before.extend(args);
    let broken = run_in(Some(root), &before);
    assert_eq!(broken.code, 1, "{}", broken.stderr);
    let report = broken.json();
    assert_eq!(report["summary"]["errors"], 3);
    assert_eq!(report["summary"]["warnings"], 1);

    // The README illustration and the JSON guide show this exact clipping case.
    let clip = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["rule"] == "layout/clipped-overflow")
        .expect("the first card should clip its last line");
    assert_eq!(clip["location"]["line"], 22);
    assert_eq!(clip["location"]["column"], 73);
    assert_eq!(clip["metrics"]["overflow_pt"], 6.0);
    assert_eq!(
        clip["metrics"]["container_pt"],
        serde_json::json!([170.0, 47.3])
    );

    let mut after = vec!["check", "examples/fixed-report.typ", "--strict"];
    after.extend(args);
    let fixed = run_in(Some(root), &after);
    assert_eq!(fixed.code, 0, "{}\n{}", fixed.stderr, fixed.stdout);
    let report = fixed.json();
    assert_eq!(report["summary"]["checked_pages"], 1);
    assert_eq!(report["summary"]["suppressed"], 0);
    assert!(report["diagnostics"].as_array().unwrap().is_empty());
}

#[test]
fn examples_broken_report_and_example_config_self_check() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out = bin()
        .current_dir(&manifest_dir)
        .args([
            "check",
            "examples/broken-report.typ",
            "--config",
            "examples/typst-lens.toml",
            "--ignore-system-fonts",
            "--format",
            "sarif",
        ])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();

    let sarif: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(sarif["version"], "2.1.0");
    assert_eq!(sarif["runs"][0]["columnKind"], "unicodeCodePoints");
    let results = sarif["runs"][0]["results"].as_array().unwrap();
    assert_eq!(results.len(), 4);
    for r in results {
        assert_eq!(
            r["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
            "examples/broken-report.typ"
        );
    }
}

// ---------------------------------------------------------------------------
// Font validation, silent text-loss detection, allowlists, and `--pages`
// ---------------------------------------------------------------------------

const NONEXISTENT_FONT_DOC: &str = "#set text(font: \"NonexistentF0nt\", fallback: false)\nHello\n";
const MIXED_FONT_DOC: &str =
    "Normal text stays visible.\n#text(font: \"NonexistentF0nt\", fallback: false)[Lost]\n";

#[test]
fn zero_fonts_exit_2_with_empty_stdout_in_every_format() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(tmp.path(), "doc.typ", "Hello\n");
    for format in ["json", "sarif", "pretty", "short"] {
        let run = check(
            &doc,
            format,
            &["--ignore-system-fonts", "--ignore-embedded-fonts"],
        );
        assert_eq!(run.code, 2, "{format}: {}", run.stdout);
        assert!(run.stdout.is_empty(), "{format}: stdout={:?}", run.stdout);
        assert!(run.stderr.contains("error:"), "{format}: {}", run.stderr);
        assert!(run.stderr.contains("no fonts available"), "{}", run.stderr);
    }
}

#[test]
fn invalid_font_paths_exit_2_with_empty_stdout() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(tmp.path(), "doc.typ", "Hello\n");
    let missing = tmp.path().join("no_such_dir");
    let not_a_dir = write_doc(tmp.path(), "fonts.txt", "not a directory");

    for format in ["json", "sarif", "pretty"] {
        let run = check(
            &doc,
            format,
            &[
                "--ignore-system-fonts",
                "--font-path",
                missing.to_str().unwrap(),
            ],
        );
        assert_eq!(run.code, 2, "{format}");
        assert!(run.stdout.is_empty(), "{format}: stdout={:?}", run.stdout);
        assert!(run.stderr.contains("error:"), "{}", run.stderr);
        assert!(run.stderr.contains("does not exist"), "{}", run.stderr);

        let run = check(
            &doc,
            format,
            &[
                "--ignore-system-fonts",
                "--font-path",
                not_a_dir.to_str().unwrap(),
            ],
        );
        assert_eq!(run.code, 2, "{format}");
        assert!(run.stdout.is_empty(), "{format}: stdout={:?}", run.stdout);
        assert!(run.stderr.contains("error:"), "{}", run.stderr);
        assert!(run.stderr.contains("is not a directory"), "{}", run.stderr);
    }
}

#[test]
fn empty_font_path_warns_in_all_formats_but_exits_0() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(tmp.path(), "doc.typ", "Hello world\n");
    let empty = tempfile::tempdir().unwrap();
    let empty_s = empty.path().to_str().unwrap();

    let all = run_all_formats(&doc, &["--ignore-system-fonts", "--font-path", empty_s], 0);
    assert!(
        all.pretty.stdout.contains("no loadable fonts"),
        "{}",
        all.pretty.stdout
    );
    assert!(all.pretty.stdout.contains(empty_s), "{}", all.pretty.stdout);
    assert!(
        all.short.stdout.contains("no loadable fonts"),
        "{}",
        all.short.stdout
    );
    assert!(json_notes_contain(&all.json, "no loadable fonts"));
    assert!(json_notes_contain(&all.json, empty_s));
    assert!(has_sarif_notification(
        &all.sarif,
        "typst-lens/font-warning",
        "no loadable fonts"
    ));
    // The embedded fonts still cover everything: no text loss, so no font warning.
    assert_eq!(all.json["summary"]["font_warnings"], 0);
    // Machine formats stay pure on stdout.
    assert_eq!(all.json["schema"], "typst-lens.report.v1");
    assert_eq!(all.sarif["version"], "2.1.0");
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn valid_font_path_with_explicit_font_is_clean_under_strict() {
    let fonts = dejavu_mono_only_dir();
    let fonts_s = fonts.path().to_str().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(
        tmp.path(),
        "doc.typ",
        "#set text(font: \"DejaVu Sans Mono\")\nHello world\n",
    );

    let all = run_all_formats(
        &doc,
        &[&only_font_dir(fonts_s)[..], &["--strict"]].concat(),
        0,
    );
    assert_eq!(all.json["ok"], true);
    assert_eq!(all.json["summary"]["font_warnings"], 0);
    assert_eq!(all.json["summary"]["compiler_warnings"], 0);
    assert!(all.json.get("notes").is_none(), "{}", all.json["notes"]);
    assert!(all.pretty.stdout.contains("ok:"), "{}", all.pretty.stdout);
    assert!(sarif_notifications(&all.sarif).is_empty());
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn dejavu_only_with_fallback_false_detects_lost_default_font_text() {
    // Default `Libertinus Serif` is missing and `fallback: false` makes Typst drop the text
    // silently (no compiler warning).
    let fonts = dejavu_mono_only_dir();
    let fonts_s = fonts.path().to_str().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(
        tmp.path(),
        "doc.typ",
        "#set text(fallback: false)\n#place(dx: 150pt)[Plain default text]\n",
    );

    let strict: Vec<&str> = [&only_font_dir(fonts_s)[..], &["--strict"]].concat();
    let all = run_all_formats(&doc, &strict, 1);
    assert_eq!(all.json["ok"], false);
    assert!(all.json["summary"]["font_warnings"].as_u64().unwrap() >= 1);
    assert_eq!(all.json["summary"]["compiler_warnings"], 0);
    assert!(json_notes_contain(&all.json, "Libertinus Serif"));
    assert!(json_notes_contain(&all.json, "0 laid-out text runs"));
    for out in [&all.pretty.stdout, &all.short.stdout] {
        assert!(out.contains("Libertinus Serif"), "{out}");
        assert!(out.contains("0 laid-out text runs"), "{out}");
    }
    assert!(
        all.pretty.stdout.contains("failed:"),
        "{}",
        all.pretty.stdout
    );
    assert!(has_sarif_notification(
        &all.sarif,
        "typst-lens/font-warning",
        "Libertinus Serif"
    ));
    assert_eq!(all.sarif["runs"][0]["invocations"][0]["exitCode"], 1);

    // Without --strict the run passes but must not claim a clean `ok:`.
    let lenient = run_all_formats(&doc, &only_font_dir(fonts_s), 0);
    assert!(lenient.json["summary"]["font_warnings"].as_u64().unwrap() >= 1);
    assert!(
        lenient.pretty.stdout.contains("checked:"),
        "{}",
        lenient.pretty.stdout
    );
    assert!(
        !lenient.pretty.stdout.contains("ok:"),
        "{}",
        lenient.pretty.stdout
    );
    assert!(lenient.pretty.stdout.contains("font warning"));
    assert!(lenient.short.stdout.contains("Libertinus Serif"));
    assert!(has_sarif_notification(
        &lenient.sarif,
        "typst-lens/font-warning",
        "Libertinus Serif"
    ));

    // Total text loss is never silenced by the allowlist, not even for the default family.
    let allowed: Vec<&str> = [
        &only_font_dir(fonts_s)[..],
        &["--strict", "--allow-missing-font", "libertinus serif"],
    ]
    .concat();
    let run = check(&doc, "json", &allowed);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert!(run.json()["summary"]["font_warnings"].as_u64().unwrap() >= 1);
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn missing_default_font_with_laid_out_text_is_flagged_and_allowlistable() {
    // Missing default family while text still renders via fallback: flagged by default,
    // allowlistable via `--allow-missing-font`.
    let fonts = dejavu_mono_only_dir();
    let fonts_s = fonts.path().to_str().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(tmp.path(), "doc.typ", "Plain default text\n");

    let strict: Vec<&str> = [&only_font_dir(fonts_s)[..], &["--strict"]].concat();
    let all = run_all_formats(&doc, &strict, 1);
    assert_eq!(all.json["summary"]["font_warnings"], 1);
    assert!(json_notes_contain(&all.json, "Libertinus Serif"));
    assert!(!json_notes_contain(&all.json, "0 laid-out text runs"));
    assert!(all.short.stdout.contains("Libertinus Serif"));
    assert!(has_sarif_notification(
        &all.sarif,
        "typst-lens/font-warning",
        "Libertinus Serif"
    ));

    for family in ["Libertinus Serif", "libertinus serif"] {
        let allowed: Vec<&str> = [
            &only_font_dir(fonts_s)[..],
            &["--strict", "--allow-missing-font", family],
        ]
        .concat();
        let all = run_all_formats(&doc, &allowed, 0);
        assert_eq!(all.json["summary"]["font_warnings"], 0, "{family}");
        assert_eq!(all.json["ok"], true, "{family}");
        assert!(all.pretty.stdout.contains("ok:"), "{family}");
    }
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn dejavu_only_pure_cjk_text_is_detected_as_text_loss() {
    // Pure CJK text while only DejaVu Sans Mono is loaded (no CJK glyphs, default fallback).
    let fonts = dejavu_mono_only_dir();
    let fonts_s = fonts.path().to_str().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(tmp.path(), "cjk.typ", "中文测试\n");

    let strict: Vec<&str> = [&only_font_dir(fonts_s)[..], &["--strict"]].concat();
    let all = run_all_formats(&doc, &strict, 1);
    assert_eq!(all.json["summary"]["pages"], 1);
    assert_eq!(all.json["summary"]["checked_pages"], 1);
    assert!(all.json["summary"]["font_warnings"].as_u64().unwrap() >= 1);
    assert!(json_notes_contain(&all.json, "0 laid-out text runs"));
    assert!(
        all.pretty.stdout.contains("0 laid-out text runs"),
        "{}",
        all.pretty.stdout
    );
    assert!(
        all.short.stdout.contains("0 laid-out text runs"),
        "{}",
        all.short.stdout
    );
    assert!(has_sarif_notification(
        &all.sarif,
        "typst-lens/font-warning",
        "0 laid-out text runs"
    ));
}

#[test]
fn explicit_unknown_font_with_fallback_false_is_visible_in_all_formats() {
    let tmp = tempfile::tempdir().unwrap();
    for (name, content) in [
        ("pure.typ", NONEXISTENT_FONT_DOC),
        ("mixed.typ", MIXED_FONT_DOC),
    ] {
        let doc = write_doc(tmp.path(), name, content);

        // Without --strict: exit 0, but never a green `ok:`.
        let all = run_all_formats(&doc, &["--ignore-system-fonts"], 0);
        assert_eq!(all.json["ok"], true, "{name}");
        assert_eq!(all.json["summary"]["font_warnings"], 1, "{name}");
        assert_eq!(all.json["summary"]["compiler_warnings"], 1, "{name}");
        assert_eq!(
            all.json["compiler_warnings"][0]["kind"], "unknown_font_family",
            "{name}"
        );
        assert!(
            all.pretty.stdout.contains("checked:"),
            "{name}: {}",
            all.pretty.stdout
        );
        assert!(!all.pretty.stdout.contains("ok:"), "{name}");
        assert!(all.pretty.stdout.contains("warning[typst/font]"), "{name}");
        assert!(all.pretty.stdout.contains("1 font warning"), "{name}");
        assert!(!all.short.stdout.trim().is_empty(), "{name}");
        assert!(all.short.stdout.contains("warning[typst/font]"), "{name}");
        assert!(all.short.stdout.contains("nonexistentf0nt"), "{name}");
        assert!(
            has_sarif_notification(&all.sarif, "typst-lens/font-warning", "nonexistentf0nt"),
            "{name}"
        );
        assert_eq!(all.sarif["runs"][0]["invocations"][0]["exitCode"], 0);
        assert_eq!(
            all.sarif["runs"][0]["invocations"][0]["executionSuccessful"],
            true
        );

        // --strict: exit 1 in all formats.
        let strict = run_all_formats(&doc, &["--ignore-system-fonts", "--strict"], 1);
        assert_eq!(strict.json["ok"], false, "{name}");
        assert!(strict.pretty.stdout.contains("failed:"), "{name}");
        assert_eq!(strict.sarif["runs"][0]["invocations"][0]["exitCode"], 1);
        assert_eq!(
            strict.sarif["runs"][0]["invocations"][0]["executionSuccessful"],
            true
        );

        // Case-insensitive escape hatch: the warning stays visible but is allowed.
        let allowed = check(
            &doc,
            "json",
            &[
                "--ignore-system-fonts",
                "--strict",
                "--allow-missing-font",
                "NonexistentF0nt",
            ],
        );
        assert_eq!(
            allowed.code, 0,
            "{name}: {}{}",
            allowed.stdout, allowed.stderr
        );
        let json = allowed.json();
        assert_eq!(json["summary"]["font_warnings"], 0, "{name}");
        assert_eq!(json["summary"]["compiler_warnings"], 1, "{name}");
        assert_eq!(json["ok"], true, "{name}");
    }
}

#[test]
fn allow_missing_font_from_config_file_is_honored() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(tmp.path(), "doc.typ", MIXED_FONT_DOC);
    let cfg = write_doc(
        tmp.path(),
        "typst-lens.toml",
        "[project]\nallow_missing_fonts = [\"nonexistentf0nt\"]\n",
    );
    let run = run_in(
        None,
        &[
            "check",
            doc.to_str().unwrap(),
            "--config",
            cfg.to_str().unwrap(),
            "--ignore-system-fonts",
            "--strict",
            "-f",
            "json",
        ],
    );
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.json()["summary"]["font_warnings"], 0);
}

#[test]
fn pure_graphics_page_is_clean_under_strict() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(
        tmp.path(),
        "graphics.typ",
        "#set page(width: 200pt, height: 200pt)\n#rect(width: 80pt, height: 40pt, fill: blue)\n",
    );
    let all = run_all_formats(&doc, &["--ignore-system-fonts", "--strict"], 0);
    assert_eq!(all.json["ok"], true);
    assert_eq!(all.json["summary"]["font_warnings"], 0);
    assert_eq!(all.json["summary"]["compiler_warnings"], 0);
    assert!(all.json.get("notes").is_none());
    assert!(all.pretty.stdout.contains("ok:"), "{}", all.pretty.stdout);
    assert!(sarif_notifications(&all.sarif).is_empty());
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn pure_graphics_page_with_only_dejavu_is_clean_under_strict() {
    // Same document with only the DejaVu font and no text at all: still no false alarm.
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(
        tmp.path(),
        "graphics.typ",
        "#set page(width: 200pt, height: 200pt)\n#rect(width: 80pt, height: 40pt, fill: blue)\n",
    );
    let fonts = dejavu_mono_only_dir();
    let only = [
        &only_font_dir(fonts.path().to_str().unwrap())[..],
        &["--strict"],
    ]
    .concat();
    let all = run_all_formats(&doc, &only, 0);
    assert_eq!(all.json["summary"]["font_warnings"], 0);
    assert!(all.json.get("notes").is_none());
}

// --- Code-generated text with `fallback: false`, scoped font, and data files ----------

/// Asserts that a DejaVu-only `--strict` run flags the lost default-font text.
#[cfg(feature = "embedded-fonts")]
fn assert_dejavu_only_text_loss(src: &str, expect_zero_runs: bool) {
    let fonts = dejavu_mono_only_dir();
    let fonts_s = fonts.path().to_str().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(tmp.path(), "doc.typ", src);

    let strict: Vec<&str> = [&only_font_dir(fonts_s)[..], &["--strict"]].concat();
    let all = run_all_formats(&doc, &strict, 1);
    assert_eq!(all.json["ok"], false, "{src}");
    assert!(
        all.json["summary"]["font_warnings"].as_u64().unwrap() >= 1,
        "{src}: {}",
        all.json
    );
    assert!(json_notes_contain(&all.json, "Libertinus Serif"), "{src}");
    assert_eq!(
        json_notes_contain(&all.json, "0 laid-out text runs"),
        expect_zero_runs,
        "{src}: {}",
        all.json
    );
    assert!(
        all.pretty.stdout.contains("failed:"),
        "{src}: {}",
        all.pretty.stdout
    );
    assert!(all.short.stdout.contains("Libertinus Serif"), "{src}");
    assert!(
        has_sarif_notification(&all.sarif, "typst-lens/font-warning", "Libertinus Serif"),
        "{src}"
    );
    assert_eq!(all.sarif["runs"][0]["invocations"][0]["exitCode"], 1);
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn dejavu_only_fallback_false_with_lorem_is_text_loss() {
    // `#lorem(..)` has no markup text token; Typst drops the text silently.
    assert_dejavu_only_text_loss("#set text(fallback: false)\n#lorem(20)\n", true);
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn dejavu_only_fallback_false_with_code_strings_is_text_loss() {
    assert_dejavu_only_text_loss("#set text(fallback: false)\n#heading(\"Title\")\n", true);
    assert_dejavu_only_text_loss("#set text(fallback: false)\n#text(\"Hello\")\n", true);
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn dejavu_only_scoped_font_does_not_mask_lost_default_text() {
    // The scoped block renders `OK` in DejaVu (so text runs > 0), but the body text in the
    // default family is dropped. A scoped `set text(font: ..)` must not silence the signal.
    assert_dejavu_only_text_loss(
        "#[#set text(font: \"DejaVu Sans Mono\")\nOK]\n#set text(fallback: false)\nPlain default text\n",
        false,
    );
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn dejavu_only_top_level_font_with_fallback_false_is_clean() {
    let fonts = dejavu_mono_only_dir();
    let fonts_s = fonts.path().to_str().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(
        tmp.path(),
        "doc.typ",
        "#set text(font: \"DejaVu Sans Mono\", fallback: false)\nHello\n",
    );
    let strict: Vec<&str> = [&only_font_dir(fonts_s)[..], &["--strict"]].concat();
    let all = run_all_formats(&doc, &strict, 0);
    assert_eq!(all.json["ok"], true);
    assert_eq!(all.json["summary"]["font_warnings"], 0);
    assert!(all.json.get("notes").is_none(), "{}", all.json["notes"]);
    assert!(all.pretty.stdout.contains("ok:"), "{}", all.pretty.stdout);
    assert!(sarif_notifications(&all.sarif).is_empty());
}

#[test]
#[cfg(feature = "embedded-fonts")]
fn pure_graphics_page_reading_data_files_is_clean_under_strict() {
    // Data files are not Typst sources: their contents must not count as markup text.
    let tmp = tempfile::tempdir().unwrap();
    write_doc(tmp.path(), "data.csv", "name,value\nAlice,1\nBob,2\n");
    write_doc(
        tmp.path(),
        "data.json",
        "{\"title\": \"Quarterly numbers\", \"rows\": [1, 2, 3]}\n",
    );
    let doc = write_doc(
        tmp.path(),
        "graphics.typ",
        "#let rows = csv(\"data.csv\")\n#let meta = json(\"data.json\")\n\
         #set page(width: 200pt, height: 200pt)\n\
         #rect(width: 20pt * rows.len(), height: 40pt, fill: blue)\n",
    );

    let fonts = dejavu_mono_only_dir();
    let dejavu_only: Vec<&str> = [
        &only_font_dir(fonts.path().to_str().unwrap())[..],
        &["--strict"],
    ]
    .concat();
    let embedded: &[&str] = &["--ignore-system-fonts", "--strict"];
    for extra in [&dejavu_only[..], embedded] {
        let all = run_all_formats(&doc, extra, 0);
        assert_eq!(all.json["ok"], true, "{extra:?}");
        assert_eq!(all.json["summary"]["font_warnings"], 0, "{extra:?}");
        assert!(
            all.json.get("notes").is_none(),
            "{extra:?}: {}",
            all.json["notes"]
        );
        assert!(all.pretty.stdout.contains("ok:"), "{}", all.pretty.stdout);
        assert!(all.short.stdout.is_empty(), "{}", all.short.stdout);
        assert!(sarif_notifications(&all.sarif).is_empty(), "{extra:?}");
    }
}

#[test]
fn input_after_double_dash_is_accepted() {
    // `action.yml` passes `-- <inputs>` so that paths starting with `-` stay positional.
    let tmp = tempfile::tempdir().unwrap();
    write_doc(tmp.path(), "-dash.typ", "Hello world\n");
    let run = run_in(
        Some(tmp.path()),
        &[
            "check",
            "--no-config",
            "--ignore-system-fonts",
            "--strict",
            "-f",
            "json",
            "--",
            "-dash.typ",
        ],
    );
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.json()["ok"], true);
}

#[test]
fn explicit_pages_selection_without_match_exits_2() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(tmp.path(), "one_page.typ", "Hello world\n");
    for format in ["pretty", "short", "json", "sarif"] {
        let run = check(&doc, format, &["--ignore-system-fonts", "--pages", "2"]);
        assert_eq!(run.code, 2, "{format}: {}", run.stdout);
        assert!(run.stdout.is_empty(), "{format}: stdout={:?}", run.stdout);
        assert!(run.stderr.contains("error:"), "{}", run.stderr);
        assert!(run.stderr.contains("--pages"), "{}", run.stderr);
        assert!(run.stderr.contains("matched 0 pages"), "{}", run.stderr);
        assert!(run.stderr.contains("document has 1 page"), "{}", run.stderr);
    }
}

#[test]
fn ignore_pages_config_skips_page_but_exits_0_with_checked_pages_0() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = write_doc(tmp.path(), "one_page.typ", "Hello world\n");
    let cfg = write_doc(tmp.path(), "typst-lens.toml", "[ignore]\npages = [1]\n");
    let base = |format: &'static str| {
        run_in(
            None,
            &[
                "check",
                doc.to_str().unwrap(),
                "--config",
                cfg.to_str().unwrap(),
                "--ignore-system-fonts",
                "--color",
                "never",
                "--strict",
                "-f",
                format,
            ],
        )
    };

    let json_run = base("json");
    assert_eq!(json_run.code, 0, "{}{}", json_run.stdout, json_run.stderr);
    let json = json_run.json();
    assert_eq!(json["summary"]["pages"], 1);
    assert_eq!(json["summary"]["checked_pages"], 0);
    // Nothing was checked, so missing text is not a text-loss signal.
    assert_eq!(json["summary"]["font_warnings"], 0);

    let pretty = base("pretty");
    assert_eq!(pretty.code, 0);
    assert!(
        pretty.stdout.contains("0 of 1 page checked"),
        "{}",
        pretty.stdout
    );

    let sarif = base("sarif");
    assert_eq!(sarif.code, 0);
    assert_eq!(sarif.json()["runs"][0]["invocations"][0]["exitCode"], 0);
}

// ---------------------------------------------------------------------------
// Exit-2 machine-readable contract (`stderr` diagnostics, empty `stdout`)
// ---------------------------------------------------------------------------

#[test]
fn exit_2_keeps_stdout_empty_for_machine_formats() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("does_not_exist.typ");
    let broken = write_doc(tmp.path(), "broken.typ", "#let broken = (\n");

    for format in ["json", "sarif", "pretty", "short"] {
        let run = check(&missing, format, &["--ignore-system-fonts"]);
        assert_eq!(run.code, 2, "{format}");
        assert!(run.stdout.is_empty(), "{format}: stdout={:?}", run.stdout);
        assert!(run.stderr.contains("error:"), "{format}: {}", run.stderr);

        let run = check(&broken, format, &["--ignore-system-fonts"]);
        assert_eq!(run.code, 2, "{format}");
        assert!(run.stdout.is_empty(), "{format}: stdout={:?}", run.stdout);
        assert!(!run.stderr.is_empty());
    }

    // Batch: a failing second input must not leak a partial report for the first one.
    let ok_doc = write_doc(tmp.path(), "ok.typ", "Hello\n");
    for format in ["json", "sarif"] {
        let run = run_in(
            None,
            &[
                "check",
                ok_doc.to_str().unwrap(),
                missing.to_str().unwrap(),
                "-f",
                format,
                "--no-config",
                "--ignore-system-fonts",
            ],
        );
        assert_eq!(run.code, 2, "{format}");
        assert!(run.stdout.is_empty(), "{format}: stdout={:?}", run.stdout);
        assert!(run.stderr.contains("error:"), "{}", run.stderr);
    }
}
