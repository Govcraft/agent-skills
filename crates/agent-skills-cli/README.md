# agent-skills-cli

Command-line tool for validating and working with [Agent Skills](https://agentskills.io).

## Installation

Install the `agent-skills` binary using any of these methods:

### Shell (macOS/Linux)

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/Govcraft/agent-skills/releases/download/v0.5.0/agent-skills-cli-installer.sh | sh
```

### PowerShell (Windows)

```powershell
irm https://github.com/Govcraft/agent-skills/releases/download/v0.5.0/agent-skills-cli-installer.ps1 | iex
```

### npm

```bash
npm install -g @govcraft/agent-skills
```

### Cargo

```bash
cargo install agent-skills-cli
```

## Commands

### validate

Check that a skill conforms to the specification:

```bash
agent-skills validate ./my-skill
```
```
✓ my-skill (./my-skill)
```

Accepts a skill directory, a path to `SKILL.md`, or `-` to read paths from stdin.

**Note:** The `name` field in SKILL.md must match the parent directory name. A skill in `./my-skill/SKILL.md` must have `name: my-skill`.

#### Runtime-specific fields (`--lenient`)

Strict validation accepts only the six top-level fields in the specification: `name`, `description`, `license`, `compatibility`, `metadata`, and `allowed-tools`. Misspellings get a suggestion:

```
✗ Error: failed to load skill at './my-skill': unknown frontmatter field 'descripton' (did you mean 'description'?); the specification allows only name, description, license, compatibility, metadata, allowed-tools
```

Agent runtimes read their own top-level fields, such as Claude Code's `disable-model-invocation`. Moving those into `metadata` would hide them from the runtime, so validate such skills with `--lenient` instead:

```bash
agent-skills validate --lenient ./my-skill
```
```
⚠ Warning: unknown frontmatter field 'disable-model-invocation' is not defined by the Agent Skills specification and was ignored (./my-skill)
✓ my-skill (./my-skill)
```

`--lenient` reports unknown top-level fields, overlong names, and directory-name mismatches as warnings and exits 0. Malformed YAML, missing or invalid required fields, and invalid optional fields still fail. Warnings go to stderr, as JSON objects when `--json` is set, and are shown even with `-q`.

### list

Discover skills in a directory:

```bash
agent-skills list ./skills
```
```
data-analysis    Analyze datasets and generate reports...
pdf-processing   Extract text from PDFs, fill forms...
```

Options: `--recursive` to search subdirectories, `--check` to validate each skill, `--long` for full details, `--lenient` to include skills with runtime-specific fields (marked `⚠` under `--check`, with warnings shown by `--long` and `--json`).

### read-properties

Extract skill metadata as JSON, YAML, or TOML:

```bash
agent-skills read-properties ./my-skill --format json
```
```json
{
  "name": "my-skill",
  "description": "Does something useful."
}
```

### to-prompt

Generate XML for embedding skill metadata in agent prompts:

```bash
agent-skills to-prompt ./skill-one ./skill-two
```

## Scripting and CI

- **Exit codes:** 0 on success, non-zero on failure
- **JSON errors:** `--json` for machine-readable error output
- **Stdin support:** Pass `-` to read paths from stdin
- **Quiet mode:** `-q` suppresses informational output

```bash
agent-skills validate ./my-skill || exit 1
```

## Specification

Skills are validated against the [Agent Skills specification](https://agentskills.io).

## License

MIT
