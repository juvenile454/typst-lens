use serde_json::json;

use crate::model::{Diagnostic, PageModel, RuleId, Severity};

pub fn check(page: &PageModel, severity: Severity, out: &mut Vec<Diagnostic>) {
    for item in &page.missing_glyphs {
        let joined_cp = item.codepoints.join(", ");
        let message = format!(
            "missing glyph {:?} ({joined_cp}) in font {:?}",
            item.text, item.font_family
        );
        let hint = format!(
            "Use a font that covers {joined_cp}, add a fallback font family, or keep `fallback: true`."
        );
        out.push(Diagnostic {
            rule: RuleId::GlyphMissing,
            severity,
            page: page.page_number,
            message,
            location: item.location.clone(),
            related_locations: Vec::new(),
            notes: vec![
                format!("page: {}", page.page_number),
                format!("font: {}", item.font_family),
            ],
            hint: Some(hint),
            metrics: json!({
                "text": item.text,
                "codepoints": item.codepoints,
                "font": item.font_family,
            }),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Box2D, MissingGlyphItem};

    #[test]
    fn reports_missing_glyph_items() {
        let page = PageModel {
            page_number: 1,
            page_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            bleed_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            missing_glyphs: vec![MissingGlyphItem {
                text: "\u{E000}".into(),
                codepoints: vec!["U+E000".into()],
                font_family: "Libertinus Serif".into(),
                location: None,
            }],
            texts: vec![],
            containers: vec![],
            paint_layers: vec![],
        };
        let mut out = Vec::new();
        check(&page, Severity::Error, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].rule, RuleId::GlyphMissing);
        assert!(out[0].message.contains("U+E000"));
        assert!(out[0].message.contains("Libertinus Serif"));
    }
}
