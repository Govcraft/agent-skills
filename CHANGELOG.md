# Changelog

## 0.6.0 (CLI) / 0.4.0 (library) - 2026-11-28

## Runtime-specific frontmatter fields

This release lets skills that carry agent-runtime settings, such as Claude Code's `disable-model-invocation`, pass validation with warnings under the new `--lenient` flag. Strict validation remains the default, and its unknown-field errors now name every field and suggest fixes for misspellings.

### Changes

- Accept runtime-specific top-level frontmatter fields, such as `disable-model-invocation`, as warnings with the new `--lenient` flag on `validate` and `list`. Strict validation remains the default (#9).
- Report unknown top-level fields during lenient library loading as `LoadDiagnostic::UnknownField` instead of failing (#9).
- Report unknown top-level fields as `ParseError::UnknownFields`, listing every field with a suggestion for likely misspellings, instead of a generic YAML error. The CLI hint now explains `metadata` and `--lenient` (#9).
- Implement `Display` for `LoadDiagnostic`.
- Remove redundant `homepage` manifest fields.

### Compatibility

The library is version 0.4.0 and the CLI is version 0.6.0. `ParseError` gains a variant and is now `#[non_exhaustive]`, a breaking change for exhaustive matches. Callers that matched unknown fields as `ParseError::InvalidYaml` should match `ParseError::UnknownFields`. `SkillDirectory::load_lenient` now accepts unknown top-level fields. The 0.5.0 advice to move custom fields into `metadata` does not apply to fields that an agent runtime reads at the top level; use lenient loading for those.

## 0.5.0 (CLI) / 0.3.0 (library) - 2026-10-14

## Agent Skills conformance and interoperability

This release fixes validation of international skill names and multibyte descriptions, adds explicit lenient loading for embedding clients, and pins the upstream specification used for conformance review.

### Changes

- Accept Unicode alphanumeric skill names while retaining lowercase and hyphen constraints (#1).
- Count Unicode scalar values for name, description, and compatibility limits (#2).
- Reject unknown top-level frontmatter fields with actionable diagnostics. Custom properties remain supported inside metadata (#3).
- Add opt-in lenient loading with structured diagnostics for overlong names and directory mismatches. Strict types and CLI validation retain their guarantees (#4).
- Track the specification snapshot and document its source revision and conformance policy (#5).
- Preserve complete frontmatter values and body text in CRLF files (#6).
- Avoid UTF-8 truncation panics and align Unicode names in CLI list output (#7).
- Fix existing lint and documentation-test failures without lint suppressions.

### Compatibility

The library is version 0.3.0 and the CLI is version 0.5.0. Unknown top-level fields that were previously ignored now fail strict validation. Move custom fields into metadata. Names retain their original spelling without Unicode normalization; strict directory matching remains exact. Lenient loading is an explicit library API and does not relax the validate command.
