//! Formatting of nonfatal load diagnostics.

use std::path::Path;

use agent_skills::LoadDiagnostic;
use serde::Serialize;

use crate::color::{self, ColorConfig};
use crate::output_mode::OutputMode;

/// Stable machine-readable code for a diagnostic.
#[must_use]
pub const fn code(diagnostic: &LoadDiagnostic) -> &'static str {
    match diagnostic {
        LoadDiagnostic::UnknownField(_) => "UNKNOWN_FIELD",
        LoadDiagnostic::NameTooLong { .. } => "NAME_TOO_LONG",
        LoadDiagnostic::NameMismatch { .. } => "NAME_MISMATCH",
        _ => "DIAGNOSTIC",
    }
}

/// Formats a diagnostic as a human-readable warning line.
#[must_use]
pub fn format_text(path: &Path, diagnostic: &LoadDiagnostic, color_config: ColorConfig) -> String {
    let symbol = color::warning_symbol(color_config);
    let label = color::warning_label("Warning:", color_config);
    let location = color::path(&format!("({})", path.display()), color_config);
    format!("{symbol} {label} {diagnostic} {location}")
}

/// Formats a diagnostic as a single-line JSON object.
#[must_use]
pub fn format_json(path: &Path, diagnostic: &LoadDiagnostic) -> String {
    #[derive(Serialize)]
    struct JsonWarning<'a> {
        warning: WarningDetails<'a>,
    }

    #[derive(Serialize)]
    struct WarningDetails<'a> {
        code: &'static str,
        message: String,
        path: &'a str,
    }

    let path = path.display().to_string();
    let warning = JsonWarning {
        warning: WarningDetails {
            code: code(diagnostic),
            message: diagnostic.to_string(),
            path: &path,
        },
    };
    serde_json::to_string(&warning)
        .unwrap_or_else(|_| format!(r#"{{"warning":{{"code":"{}"}}}}"#, code(diagnostic)))
}

/// Formats a diagnostic for the output mode: JSON in JSON mode, text otherwise.
#[must_use]
pub fn format_for_mode(
    path: &Path,
    diagnostic: &LoadDiagnostic,
    output_mode: OutputMode,
    color_config: ColorConfig,
) -> String {
    if output_mode.is_json() {
        format_json(path, diagnostic)
    } else {
        format_text(path, diagnostic, color_config)
    }
}

/// Writes each diagnostic to stderr as a warning.
///
/// Warnings are shown in every output mode, including quiet mode, because
/// they describe content that strict validation would reject.
pub fn emit(
    path: &Path,
    diagnostics: &[LoadDiagnostic],
    output_mode: OutputMode,
    color_config: ColorConfig,
) {
    for diagnostic in diagnostics {
        eprintln!(
            "{}",
            format_for_mode(path, diagnostic, output_mode, color_config)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_skills::UnknownField;

    fn unknown() -> LoadDiagnostic {
        LoadDiagnostic::UnknownField(UnknownField::new("disable-model-invocation"))
    }

    #[test]
    fn codes_are_stable() {
        assert_eq!(code(&unknown()), "UNKNOWN_FIELD");
        assert_eq!(
            code(&LoadDiagnostic::NameTooLong {
                length: 65,
                max: 64
            }),
            "NAME_TOO_LONG"
        );
        assert_eq!(
            code(&LoadDiagnostic::NameMismatch {
                directory_name: "a".to_string(),
                skill_name: "b".to_string(),
            }),
            "NAME_MISMATCH"
        );
    }

    #[test]
    fn text_warning_names_field_and_path() {
        let line = format_text(Path::new("/skills/x"), &unknown(), ColorConfig::new(false));
        assert_eq!(
            line,
            "⚠ Warning: unknown frontmatter field 'disable-model-invocation' is not defined by the Agent Skills specification and was ignored (/skills/x)"
        );
    }

    #[test]
    fn text_warning_is_colored_when_enabled() {
        let line = format_text(Path::new("/skills/x"), &unknown(), ColorConfig::new(true));
        assert!(line.contains(color::BRIGHT_YELLOW));
    }

    #[test]
    fn format_for_mode_selects_json_or_text() {
        let path = Path::new("/skills/x");
        let config = ColorConfig::new(false);
        assert_eq!(
            format_for_mode(path, &unknown(), OutputMode::Json, config),
            format_json(path, &unknown())
        );
        for mode in [OutputMode::Normal, OutputMode::Quiet, OutputMode::Verbose] {
            assert_eq!(
                format_for_mode(path, &unknown(), mode, config),
                format_text(path, &unknown(), config)
            );
        }
    }

    #[test]
    fn json_warning_is_structured() -> Result<(), serde_json::Error> {
        let json = format_json(Path::new("/skills/x"), &unknown());
        let value: serde_json::Value = serde_json::from_str(&json)?;
        assert_eq!(value["warning"]["code"], "UNKNOWN_FIELD");
        assert_eq!(value["warning"]["path"], "/skills/x");
        assert!(
            value["warning"]["message"]
                .as_str()
                .is_some_and(|message| message.contains("disable-model-invocation"))
        );
        Ok(())
    }
}
