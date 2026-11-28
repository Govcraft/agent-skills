# agent-skills

Parse, validate, and work with [Agent Skills](https://agentskills.io)—the open standard for AI agent instruction packages.

## Installation

```bash
cargo add agent-skills
```

## Usage

Parse skill content directly or load a complete skill directory.

### Parse SKILL.md Content

```rust
use agent_skills::Skill;

let content = r#"---
name: my-skill
description: Does something useful.
---
# Instructions
Follow these steps...
"#;

let skill = Skill::parse(content)?;
assert_eq!(skill.name().as_str(), "my-skill");
```

### Load a Skill Directory

```rust
use agent_skills::SkillDirectory;
use std::path::Path;

let dir = SkillDirectory::load(Path::new("./my-skill"))?;
let skill = dir.skill();

println!("Name: {}", skill.name());
println!("Description: {}", skill.description());
```

Validation occurs automatically during parsing. Invalid skills return descriptive errors.

### Load with Client Diagnostics

Clients can explicitly accept runtime-specific top-level fields, overlong
names, and directory-name mismatches:

```rust
use agent_skills::SkillDirectory;

let loaded = SkillDirectory::load_lenient("./downloaded-skill")?;
for diagnostic in loaded.diagnostics() {
    eprintln!("warning: {diagnostic}");
}
println!("{}: {}", loaded.skill().name(), loaded.skill().description());
```

This returns `LenientSkillDirectory`, containing a separate `LenientSkill`
representation and structured `LoadDiagnostic` values. Names are preserved
exactly without normalization; lengths count Unicode scalar values. Use
`loaded.path()` to resolve supporting files relative to the skill directory.

Only unknown top-level fields, name length, and directory matching become
warnings. Unknown fields are ignored and reported as
`LoadDiagnostic::UnknownField`, with a suggestion when the key looks like a
misspelled specification field. Missing or blank required fields, invalid name
syntax, malformed YAML, and invalid optional fields still fail.
`Skill::parse`, `SkillDirectory::load`, and the CLI `validate` command remain
strict unless the CLI is given `--lenient`.

### Runtime-specific fields

The specification defines six top-level fields. Agent runtimes add their own,
such as Claude Code's `disable-model-invocation`, and read them only at the top
level. Strict parsing rejects these with `ParseError::UnknownFields`. Moving them
into `metadata` keeps a skill strictly valid, but the runtime will no longer
see them, and `metadata` holds only string values. Keep runtime fields where
the runtime expects them and load such skills leniently.

## Key Types

| Type | Purpose |
|------|---------|
| [`Skill`](https://docs.rs/agent-skills/latest/agent_skills/struct.Skill.html) | A parsed skill with frontmatter and body |
| [`SkillDirectory`](https://docs.rs/agent-skills/latest/agent_skills/struct.SkillDirectory.html) | A loaded skill directory with file access |
| [`Frontmatter`](https://docs.rs/agent-skills/latest/agent_skills/struct.Frontmatter.html) | YAML metadata (name, description, license, etc.) |
| [`SkillName`](https://docs.rs/agent-skills/latest/agent_skills/struct.SkillName.html) | A validated skill name |
| [`SkillDescription`](https://docs.rs/agent-skills/latest/agent_skills/struct.SkillDescription.html) | A validated description |

## Specification

This crate implements the [Agent Skills specification](https://agentskills.io).

## License

MIT
