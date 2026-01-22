# Future Tasks: Ralph TUI Exploration

## Context
- Source: https://ralph-tui.com/ and https://github.com/subsy/ralph-tui
- Focus: identify overlaps with VibeKanban (loop orchestration, skills, trackers, PRD flow).

## Tasks
1. Review docs sections:
   - Configuration overview (`.ralph-tui/config.toml`, global vs project scope).
   - CLI reference (run, resume, status, logs, create-prd, convert, plugins).
   - Trackers (prd.json vs Beads) and data model.
   - Skills and `skills_dir` layout and requirements (`SKILL.md`).
   - Remote listener and `remote push-config` workflows.
2. Map Ralph concepts to VibeKanban:
   - Loop engine (task selection, completion detection) vs current executor flow.
   - PRD creation / conversion flow vs VibeKanban task creation.
   - Tracker plugins vs VibeKanban project/repo/task model.
3. Assess integration options:
   - Add a "Ralph loop" mode as a separate orchestrator.
   - Import/export PRD (`prd.json`) from/to VibeKanban tasks.
   - Optional Beads integration (Git-backed deps).
4. Skills alignment:
   - Compare `skills_dir` and install paths with current agent sync plan.
   - Decide if VibeKanban should emit Ralph-compatible skills.
5. Remote control parity:
   - Compare Ralph remote tabs/listener with VibeKanban remote workflows.
   - Identify any config sync patterns worth adopting.
6. Risks / constraints:
   - License compatibility (MIT).
   - Dependencies (Bun, OpenTUI) if any reuse is desired.
7. Output:
   - Update PRD with a "Ralph TUI alignment" section and decision points.
   - Propose scope and timeline for any integration.

## Related: Ralphy CLI (michaelshimeles/ralphy)
Notes from `C:\Users\fjcam\Desktop\AgentSquad\VibeKanban\ralphy\README.md`:
- Provides an autonomous loop CLI with PRD/task sources, parallel agents, and branch/PR workflows.
- Supports multiple engines (Claude, Codex, Cursor, OpenCode, Qwen, Droid) with model overrides.
- Includes per-project config (`.ralphy/config.yaml`) with commands, rules, and boundaries.
- Can source tasks from Markdown/YAML/GitHub issues and supports parallel groups.

Follow-up tasks:
1. Compare Ralphy's config schema to VibeKanban agent sync settings (rules/commands/skills).
2. Identify any reusable conventions (PRD parsing, parallel group handling, branch naming).
3. Decide whether to interop by importing `.ralphy/config.yaml` or exporting from VibeKanban.
