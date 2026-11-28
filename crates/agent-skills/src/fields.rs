//! Detection of top-level frontmatter fields outside the specification.

use std::fmt;

use serde_yml::Value;

/// Top-level frontmatter fields defined by the Agent Skills specification.
pub const KNOWN_FIELDS: [&str; 6] = [
    "name",
    "description",
    "license",
    "compatibility",
    "metadata",
    "allowed-tools",
];

/// A top-level frontmatter field that the specification does not define.
///
/// Agent runtimes may define their own top-level fields, such as
/// `disable-model-invocation`. Strict parsing rejects them, while lenient
/// loading reports them as [`LoadDiagnostic::UnknownField`](crate::LoadDiagnostic::UnknownField).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownField {
    name: String,
    suggestion: Option<&'static str>,
}

impl UnknownField {
    /// Creates an unknown field, suggesting a likely intended known field.
    ///
    /// # Examples
    ///
    /// ```
    /// use agent_skills::UnknownField;
    ///
    /// let field = UnknownField::new("descripton");
    /// assert_eq!(field.suggestion(), Some("description"));
    /// assert_eq!(UnknownField::new("disable-model-invocation").suggestion(), None);
    /// ```
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let suggestion = suggest_known_field(&name);
        Self { name, suggestion }
    }

    /// Returns the field name exactly as written in the frontmatter.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the known field this was probably meant to be, if any.
    #[must_use]
    pub const fn suggestion(&self) -> Option<&'static str> {
        self.suggestion
    }
}

impl fmt::Display for UnknownField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "'{}'", self.name)?;
        if let Some(suggestion) = self.suggestion {
            write!(f, " (did you mean '{suggestion}'?)")?;
        }
        Ok(())
    }
}

/// Lists top-level keys of a frontmatter mapping that are not known fields.
///
/// Keys are returned in document order. Non-mapping values have no fields.
pub fn unknown_fields(frontmatter: &Value) -> Vec<UnknownField> {
    let Value::Mapping(mapping) = frontmatter else {
        return Vec::new();
    };
    mapping
        .keys()
        .map(key_to_string)
        .filter(|key| !KNOWN_FIELDS.contains(&key.as_str()))
        .map(UnknownField::new)
        .collect()
}

/// Renders a YAML mapping key for diagnostics.
fn key_to_string(key: &Value) -> String {
    match key {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        Value::Null => "null".to_string(),
        Value::Sequence(_) | Value::Mapping(_) | Value::Tagged(_) => "<non-scalar key>".to_string(),
    }
}

/// Suggests a known field for a likely misspelling.
///
/// Matching ignores case and treats underscores as hyphens. Otherwise, the
/// closest known field is suggested when its edit distance is at most two and
/// at most a third of the known field's length.
pub fn suggest_known_field(name: &str) -> Option<&'static str> {
    let normalized = name.to_lowercase().replace('_', "-");
    KNOWN_FIELDS
        .iter()
        .map(|known| (*known, edit_distance(&normalized, known)))
        .filter(|(known, distance)| *distance <= 2 && distance * 3 <= known.chars().count())
        .min_by_key(|(_, distance)| *distance)
        .map(|(known, _)| known)
}

/// Computes the Levenshtein distance between two strings by Unicode scalar.
fn edit_distance(left: &str, right: &str) -> usize {
    let right: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    for (i, left_char) in left.chars().enumerate() {
        let mut current = Vec::with_capacity(right.len() + 1);
        current.push(i + 1);
        for (j, right_char) in right.iter().enumerate() {
            let substitution = previous[j] + usize::from(left_char != *right_char);
            let insertion = current[j] + 1;
            let deletion = previous[j + 1] + 1;
            current.push(substitution.min(insertion).min(deletion));
        }
        previous = current;
    }
    previous[right.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(yaml: &str) -> Result<Value, serde_yml::Error> {
        serde_yml::from_str(yaml)
    }

    #[test]
    fn edit_distance_handles_common_cases() {
        assert_eq!(edit_distance("", ""), 0);
        assert_eq!(edit_distance("name", ""), 4);
        assert_eq!(edit_distance("descripton", "description"), 1);
        assert_eq!(edit_distance("licence", "license"), 1);
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("é", "e"), 1);
    }

    #[test]
    fn suggests_misspellings_and_spelling_variants() {
        assert_eq!(suggest_known_field("descripton"), Some("description"));
        assert_eq!(suggest_known_field("licence"), Some("license"));
        assert_eq!(suggest_known_field("allowed_tools"), Some("allowed-tools"));
        assert_eq!(suggest_known_field("Name"), Some("name"));
        assert_eq!(suggest_known_field("meta-data"), Some("metadata"));
    }

    #[test]
    fn does_not_suggest_runtime_fields() {
        for field in [
            "disable-model-invocation",
            "user-invocable",
            "argument-hint",
            "model",
            "context",
            "agent",
            "hooks",
            "version",
            "tools",
        ] {
            assert_eq!(suggest_known_field(field), None, "suggested for {field}");
        }
    }

    #[test]
    fn lists_unknown_fields_in_document_order() -> Result<(), serde_yml::Error> {
        let value = parse(
            "name: a\nmodel: x\ndescription: b\ndisable-model-invocation: true\nmetadata:\n  inner: ok\n",
        )?;
        let names: Vec<_> = unknown_fields(&value)
            .iter()
            .map(|field| field.name().to_string())
            .collect();
        assert_eq!(names, ["model", "disable-model-invocation"]);
        Ok(())
    }

    #[test]
    fn known_fields_are_not_reported() -> Result<(), serde_yml::Error> {
        let value = parse(
            "name: a\ndescription: b\nlicense: MIT\ncompatibility: x\nmetadata: {}\nallowed-tools: Read\n",
        )?;
        assert_eq!(unknown_fields(&value), Vec::new());
        Ok(())
    }

    #[test]
    fn renders_non_string_keys() -> Result<(), serde_yml::Error> {
        let value = parse("1: a\ntrue: b\n")?;
        let names: Vec<_> = unknown_fields(&value)
            .iter()
            .map(|field| field.name().to_string())
            .collect();
        assert_eq!(names, ["1", "true"]);
        Ok(())
    }

    #[test]
    fn non_mappings_have_no_fields() -> Result<(), serde_yml::Error> {
        assert_eq!(unknown_fields(&parse("just text")?), Vec::new());
        assert_eq!(unknown_fields(&Value::Null), Vec::new());
        Ok(())
    }

    #[test]
    fn display_includes_suggestion_when_present() {
        assert_eq!(
            UnknownField::new("descripton").to_string(),
            "'descripton' (did you mean 'description'?)"
        );
        assert_eq!(UnknownField::new("model").to_string(), "'model'");
    }
}
