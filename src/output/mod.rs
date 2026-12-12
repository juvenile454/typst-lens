pub mod json;
pub mod pretty;
pub mod sarif;

use std::io::Write;

use crate::cli::{ColorChoice, OutputFormat, RulesFormat};
use crate::model::Report;
use crate::rules::all_rule_metadata;

/// Renders check reports in the selected [`OutputFormat`] to `stdout`.
pub fn emit_reports(
    reports: &[Report],
    format: OutputFormat,
    color: ColorChoice,
) -> Result<(), String> {
    match format {
        OutputFormat::Pretty => pretty::emit_stdout(reports, false, color),
        OutputFormat::Short => pretty::emit_stdout(reports, true, color),
        OutputFormat::Json => {
            let mut stdout = std::io::stdout().lock();
            json::write_json(reports, &mut stdout)
        }
        OutputFormat::Sarif => {
            let mut stdout = std::io::stdout().lock();
            sarif::write_sarif(reports, &mut stdout)
        }
    }
}

/// Renders the `typst-lens rules` catalog in `pretty` or `json` format.
pub fn emit_rules(format: RulesFormat, out: &mut dyn Write) -> Result<(), String> {
    let rules = all_rule_metadata();
    match format {
        RulesFormat::Json => {
            let payload = serde_json::json!({
                "schema": "typst-lens.rules.v1",
                "rules": rules,
            });
            serde_json::to_writer_pretty(&mut *out, &payload)
                .map_err(|e| format!("failed to serialize rules JSON: {e}"))?;
            writeln!(out).map_err(|e| e.to_string())
        }
        RulesFormat::Pretty => {
            writeln!(out, "{:<26} {:<8} DESCRIPTION", "RULE", "DEFAULT")
                .map_err(|e| e.to_string())?;
            writeln!(out, "{}", "-".repeat(86)).map_err(|e| e.to_string())?;
            for r in &rules {
                writeln!(
                    out,
                    "{:<26} {:<8} {}",
                    r.id.as_str(),
                    r.default_severity.as_str(),
                    r.summary
                )
                .map_err(|e| e.to_string())?;
                if !r.options.is_empty() {
                    writeln!(
                        out,
                        "{:<26} {:<8} options: {}",
                        "",
                        "",
                        r.options.join(", ")
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            Ok(())
        }
    }
}
