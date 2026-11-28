//! CLI command implementations.

pub mod list;
pub mod read_properties;
pub mod to_prompt;
pub mod validate;

use std::path::{Path, PathBuf};

use agent_skills::{LoadDiagnostic, LoadError, SkillDirectory};

use crate::error::CliError;

/// How strictly skills are loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadPolicy {
    /// Enforce the Agent Skills specification exactly.
    #[default]
    Strict,
    /// Accept unknown top-level fields, overlong names, and directory-name
    /// mismatches, reporting each as a warning.
    Lenient,
}

impl LoadPolicy {
    /// Selects the policy from the `--lenient` flag.
    #[must_use]
    pub const fn from_lenient_flag(lenient: bool) -> Self {
        if lenient { Self::Lenient } else { Self::Strict }
    }
}

/// The parts of a loaded skill that commands report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedSkill {
    /// The skill name as declared in frontmatter.
    pub name: String,
    /// The skill description.
    pub description: String,
    /// Nonfatal diagnostics; always empty under [`LoadPolicy::Strict`].
    pub diagnostics: Vec<LoadDiagnostic>,
}

/// Loads a skill directory under the given policy.
///
/// # Errors
///
/// Returns the loader's [`LoadError`] when the skill is invalid under the policy.
pub fn load_skill(path: &Path, policy: LoadPolicy) -> Result<LoadedSkill, LoadError> {
    match policy {
        LoadPolicy::Strict => {
            let dir = SkillDirectory::load(path)?;
            let skill = dir.skill();
            Ok(LoadedSkill {
                name: skill.name().as_str().to_string(),
                description: skill.description().as_str().to_string(),
                diagnostics: Vec::new(),
            })
        }
        LoadPolicy::Lenient => {
            let dir = SkillDirectory::load_lenient(path)?;
            let skill = dir.skill();
            Ok(LoadedSkill {
                name: skill.name().to_string(),
                description: skill.description().as_str().to_string(),
                diagnostics: dir.diagnostics().to_vec(),
            })
        }
    }
}

/// Resolves a skill path, handling SKILL.md files.
///
/// If the path points to a SKILL.md file, returns the parent directory.
/// Otherwise, returns the path as-is (if it exists).
///
/// # Errors
///
/// Returns `CliError::PathNotFound` if the path doesn't exist.
pub fn resolve_skill_path(path: &Path) -> Result<PathBuf, CliError> {
    if !path.exists() {
        return Err(CliError::PathNotFound {
            path: path.to_path_buf(),
        });
    }

    // If path is a SKILL.md file, use parent directory
    if path.is_file()
        && path.file_name().is_some_and(|name| name == "SKILL.md")
        && let Some(parent) = path.parent()
    {
        return Ok(parent.to_path_buf());
    }

    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_skill_dir(temp: &TempDir, name: &str) -> PathBuf {
        let skill_dir = temp.path().join(name);
        fs::create_dir(&skill_dir).ok();
        let content = format!(
            r"---
name: {name}
description: Test skill.
---
# Instructions
"
        );
        fs::write(skill_dir.join("SKILL.md"), content).ok();
        skill_dir
    }

    fn write_skill(temp: &TempDir, dir_name: &str, frontmatter: &str) -> std::io::Result<PathBuf> {
        let skill_dir = temp.path().join(dir_name);
        fs::create_dir_all(&skill_dir)?;
        fs::write(
            skill_dir.join("SKILL.md"),
            format!("---\n{frontmatter}\n---\nBody\n"),
        )?;
        Ok(skill_dir)
    }

    #[test]
    fn load_policy_from_flag() {
        assert_eq!(LoadPolicy::from_lenient_flag(false), LoadPolicy::Strict);
        assert_eq!(LoadPolicy::from_lenient_flag(true), LoadPolicy::Lenient);
    }

    #[test]
    fn strict_policy_rejects_runtime_fields() -> std::io::Result<()> {
        let temp = TempDir::new()?;
        let dir = write_skill(
            &temp,
            "my-skill",
            "name: my-skill\ndescription: Test.\ndisable-model-invocation: true",
        )?;
        assert!(matches!(
            load_skill(&dir, LoadPolicy::Strict),
            Err(LoadError::ParseError(
                agent_skills::ParseError::UnknownFields(_)
            ))
        ));
        Ok(())
    }

    #[test]
    fn lenient_policy_accepts_runtime_fields_with_diagnostics()
    -> Result<(), Box<dyn std::error::Error>> {
        let temp = TempDir::new()?;
        let dir = write_skill(
            &temp,
            "my-skill",
            "name: my-skill\ndescription: Test.\ndisable-model-invocation: true",
        )?;
        let loaded = load_skill(&dir, LoadPolicy::Lenient)?;
        assert_eq!(loaded.name, "my-skill");
        assert_eq!(loaded.description, "Test.");
        assert_eq!(
            loaded.diagnostics,
            [LoadDiagnostic::UnknownField(
                agent_skills::UnknownField::new("disable-model-invocation")
            )]
        );
        Ok(())
    }

    #[test]
    fn both_policies_agree_on_conforming_skills() -> Result<(), Box<dyn std::error::Error>> {
        let temp = TempDir::new()?;
        let dir = write_skill(&temp, "my-skill", "name: my-skill\ndescription: Test.")?;
        assert_eq!(
            load_skill(&dir, LoadPolicy::Strict)?,
            load_skill(&dir, LoadPolicy::Lenient)?
        );
        Ok(())
    }

    #[test]
    fn resolve_skill_path_returns_directory_unchanged() {
        let temp = TempDir::new().ok();
        let temp = temp.as_ref();
        if let Some(temp) = temp {
            let skill_dir = create_skill_dir(temp, "my-skill");
            let result = resolve_skill_path(&skill_dir);
            assert!(result.is_ok());
            assert_eq!(result.ok(), Some(skill_dir));
        }
    }

    #[test]
    fn resolve_skill_path_returns_parent_for_skill_md() {
        let temp = TempDir::new().ok();
        let temp = temp.as_ref();
        if let Some(temp) = temp {
            let skill_dir = create_skill_dir(temp, "my-skill");
            let skill_md = skill_dir.join("SKILL.md");
            let result = resolve_skill_path(&skill_md);
            assert!(result.is_ok());
            assert_eq!(result.ok(), Some(skill_dir));
        }
    }

    #[test]
    fn resolve_skill_path_returns_error_for_nonexistent() {
        let result = resolve_skill_path(Path::new("/nonexistent/path"));
        assert!(result.is_err());
        if let Err(CliError::PathNotFound { path }) = result {
            assert_eq!(path, PathBuf::from("/nonexistent/path"));
        } else {
            panic!("Expected PathNotFound error");
        }
    }
}
