use std::io::Write;

use serde::Serialize;

use crate::model::{
    CompilerWarning, Diagnostic, Report, RuleId, Severity, SourceLocation, SpanOrigin,
};

pub const REPORT_SCHEMA: &str = "typst-lens.report.v1";
pub const BATCH_SCHEMA: &str = "typst-lens.batch.v1";
pub const TYPST_VERSION: &str = "0.15.1";

#[derive(Serialize)]
struct ToolInfo {
    name: &'static str,
    version: &'static str,
    typst_version: &'static str,
}

#[derive(Serialize)]
struct SummaryJson {
    pages: usize,
    checked_pages: usize,
    errors: usize,
    warnings: usize,
    suppressed: usize,
    compiler_warnings: usize,
    font_warnings: usize,
    truncated: bool,
    duration_ms: f64,
}

#[derive(Serialize)]
struct LocationJson<'a> {
    file: &'a str,
    line: usize,
    column: usize,
    origin: SpanOrigin,
}

#[derive(Serialize)]
struct DiagnosticJson<'a> {
    rule: RuleId,
    severity: Severity,
    page: usize,
    message: &'a str,
    location: Option<LocationJson<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    related_locations: Vec<LocationJson<'a>>,
    metrics: &'a serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<&'a str>,
}

#[derive(Serialize)]
struct ReportJson<'a> {
    schema: &'static str,
    tool: ToolInfo,
    input: &'a str,
    ok: bool,
    summary: SummaryJson,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    notes: &'a [String],
    compiler_warnings: &'a [CompilerWarning],
    diagnostics: Vec<DiagnosticJson<'a>>,
}

#[derive(Serialize)]
struct BatchReportJson<'a> {
    schema: &'static str,
    ok: bool,
    reports: Vec<ReportJson<'a>>,
}

/// Serializes 1 report as `typst-lens.report.v1`, or multiple reports as `typst-lens.batch.v1`.
pub fn write_json(reports: &[Report], out: &mut dyn Write) -> Result<(), String> {
    if reports.len() == 1 {
        let payload = build_report_json(&reports[0]);
        serde_json::to_writer_pretty(&mut *out, &payload)
            .map_err(|e| format!("failed to serialize JSON report: {e}"))?;
    } else {
        let payload = BatchReportJson {
            schema: BATCH_SCHEMA,
            ok: reports.iter().all(|r| r.ok),
            reports: reports.iter().map(build_report_json).collect(),
        };
        serde_json::to_writer_pretty(&mut *out, &payload)
            .map_err(|e| format!("failed to serialize batch JSON report: {e}"))?;
    }
    writeln!(out).map_err(|e| e.to_string())
}

fn build_report_json(report: &Report) -> ReportJson<'_> {
    ReportJson {
        schema: REPORT_SCHEMA,
        tool: ToolInfo {
            name: "typst-lens",
            version: env!("CARGO_PKG_VERSION"),
            typst_version: TYPST_VERSION,
        },
        input: &report.input,
        ok: report.ok,
        summary: SummaryJson {
            pages: report.pages,
            checked_pages: report.checked_pages,
            errors: report.errors,
            warnings: report.warnings,
            suppressed: report.suppressed,
            compiler_warnings: report.compiler_warnings.len(),
            font_warnings: report.font_warnings,
            truncated: report.truncated,
            duration_ms: (report.duration_ms * 10.0).round() / 10.0,
        },
        notes: &report.notes,
        compiler_warnings: &report.compiler_warnings,
        diagnostics: report.diagnostics.iter().map(build_diag_json).collect(),
    }
}

fn build_diag_json(d: &Diagnostic) -> DiagnosticJson<'_> {
    DiagnosticJson {
        rule: d.rule,
        severity: d.severity,
        page: d.page,
        message: &d.message,
        location: d.location.as_ref().map(location_json),
        related_locations: d.related_locations.iter().map(location_json).collect(),
        metrics: &d.metrics,
        hint: d.hint.as_deref(),
    }
}

fn location_json(loc: &SourceLocation) -> LocationJson<'_> {
    LocationJson {
        file: &loc.file,
        line: loc.line,
        column: loc.column,
        origin: loc.origin,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::model::{CompilerWarningKind, SourceIndex};

    fn loc(file: &str, line: usize, column: usize) -> SourceLocation {
        SourceLocation {
            file: file.to_string(),
            file_id_key: 1,
            line,
            column,
            byte_range: 0..1,
            origin: SpanOrigin::Project,
        }
    }

    fn diag(related: Vec<SourceLocation>) -> Diagnostic {
        Diagnostic {
            rule: RuleId::LayoutTextOverlap,
            severity: Severity::Error,
            page: 1,
            message: "text overlaps".to_string(),
            location: Some(loc("main.typ", 4, 2)),
            related_locations: related,
            notes: Vec::new(),
            hint: None,
            metrics: serde_json::json!({ "overlap_pt": 3.0 }),
        }
    }

    fn report() -> Report {
        Report {
            input: "main.typ".to_string(),
            root_dir: PathBuf::from("/repo"),
            pages: 3,
            checked_pages: 2,
            total_text_runs: 10,
            font_warnings: 1,
            truncated: true,
            notes: vec!["output truncated".to_string()],
            ok: false,
            errors: 2,
            warnings: 0,
            suppressed: 1,
            duration_ms: 12.34,
            compiler_warnings: vec![CompilerWarning {
                message: "unknown font family: foo".to_string(),
                kind: CompilerWarningKind::UnknownFontFamily,
                font_family: Some("foo".to_string()),
                location: None,
                hints: Vec::new(),
            }],
            diagnostics: vec![diag(vec![loc("main.typ", 2, 7)]), diag(Vec::new())],
            source_index: SourceIndex::default(),
        }
    }

    fn to_value(reports: &[Report]) -> serde_json::Value {
        let mut buf = Vec::new();
        write_json(reports, &mut buf).unwrap();
        serde_json::from_slice(&buf).unwrap()
    }

    #[test]
    fn summary_contains_extended_fields() {
        let v = to_value(&[report()]);
        assert_eq!(v["schema"], REPORT_SCHEMA);
        assert_eq!(v["ok"], false);
        let s = &v["summary"];
        assert_eq!(s["pages"], 3);
        assert_eq!(s["checked_pages"], 2);
        assert_eq!(s["errors"], 2);
        assert_eq!(s["warnings"], 0);
        assert_eq!(s["suppressed"], 1);
        assert_eq!(s["compiler_warnings"], 1);
        assert_eq!(s["font_warnings"], 1);
        assert_eq!(s["truncated"], true);
        assert_eq!(s["duration_ms"], 12.3);
        assert_eq!(v["compiler_warnings"][0]["kind"], "unknown_font_family");
        assert_eq!(v["compiler_warnings"][0]["font_family"], "foo");
    }

    #[test]
    fn notes_and_related_locations_are_serialized() {
        let v = to_value(&[report()]);
        assert_eq!(v["notes"], serde_json::json!(["output truncated"]));
        let diags = v["diagnostics"].as_array().unwrap();
        assert_eq!(
            diags[0]["related_locations"],
            serde_json::json!([{ "file": "main.typ", "line": 2, "column": 7, "origin": "project" }])
        );
        assert_eq!(diags[0]["location"]["line"], 4);
        assert!(diags[1].get("related_locations").is_none());
    }

    #[test]
    fn empty_notes_are_omitted_and_batch_schema_used() {
        let mut clean = report();
        clean.notes.clear();
        clean.ok = true;
        let v = to_value(&[clean.clone()]);
        assert!(v.get("notes").is_none());

        let batch = to_value(&[clean, report()]);
        assert_eq!(batch["schema"], BATCH_SCHEMA);
        assert_eq!(batch["ok"], false);
        assert_eq!(batch["reports"].as_array().unwrap().len(), 2);
        assert_eq!(batch["reports"][1]["summary"]["checked_pages"], 2);
    }
}
