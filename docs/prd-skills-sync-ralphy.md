# PRD: Skills + Sync (.agents) + Ralphy Loop en Vibe Kanban

## Resumen
Queremos que Vibe Kanban sincronice skills, commands, hooks y reglas (AGENTS/CLAUDE) con las CLIs ya soportadas (Claude, Codex, Factory, Cursor, OpenCode) y que permita ejecutar el loop de Ralphy desde la UI. La idea central es que las CLIs usen directamente esas personalizaciones sin que el usuario tenga que mantener configuraciones duplicadas.

Fuentes: Agent Skills (agentskills.io) y dotagents (repo local en C:\Users\fjcam\Desktop\AgentSquad\VibeKanban\dotagents), Ralphy (C:\Users\fjcam\Desktop\AgentSquad\VibeKanban\ralphy).

## Decisiones tomadas (input del usuario)
- Alcance de configuracion: ambos (global y workspace).
- No auto-sync por cambios (sin watcher); sync manual con opcion de ejecutar antes de run.
- Ralphy: soportar ambos modos (task unico y PRD).
- Nombre del executor: `RALPHY`.
- Windows: symlink por defecto, fallback copy mode opcional (OFF por defecto).
- PRD para Ralphy: usar `description`; si esta vacio, usar `title`.

## Objetivos
- Unificar configuracion de skills/commands/hooks/AGENTS/CLAUDE con un origen canonico (.agents).
- Hacer que las CLIs usen esa configuracion sin pasos manuales repetitivos.
- Permitir ejecutar Ralphy Loop como executor dentro de Vibe Kanban.

## No objetivos
- Marketplace publico de skills.
- Refactor de todos los ejecutores o de MCP.
- Auto-sync continuo en background (no watcher).

## Alcance funcional
### 1) Sync Manager (.agents)
- Crear y mantener un origen canonico `.agents` en:
  - Global: `~/.agents`
  - Project/workspace: `<workspace>/.agents`
- Permitir al usuario elegir scope o usar ambos.
- Mostrar estado de links (linked/missing/conflict) y ejecutar:
  - Apply/Repair
  - Undo last change
- Guardar backups en `.agents/backup/<timestamp>`.
- Regla de precedencia:
  - `CLAUDE.md` en `.agents` tiene prioridad sobre `AGENTS.md` para Claude.
  - Para Codex/Factory/OpenCode se usa `AGENTS.md`.
- Si hay `skills/` y `commands/` en ambos scopes:
  - union de contenido con prioridad al scope de workspace si hay colision de nombre.

### 2) Agent Skills (formato Agent Skills)
- Validar `SKILL.md`:
  - `name` y `description` requeridos.
  - Reglas de nombre segun spec (lowercase + hyphen, max 64).
- UI muestra validaciones y warnings.
- Soporta carpetas opcionales `scripts/`, `references/`, `assets/`.

### 3) Commands / Hooks
- `.agents/commands` y `.agents/hooks` como fuente canonica.
- Vincularlos a carpetas nativas de las CLIs (ver tabla de mapeo).

### 4) Ralphy Loop Executor
- Nuevo executor llamado `RALPHY`.
- Config:
  - `command` (por defecto `ralphy`, con opcion `ralphy.sh`).
  - `args` (flags de Ralphy).
  - `working_dir` (worktree actual).
- Modos:
  - Task unico: `ralphy "<task title>"`
  - PRD: generar PRD.md desde `description` (fallback `title`) y ejecutar `ralphy --prd <file>`
- Permitir seleccionar motor subyacente: `--codex`, `--cursor`, `--opencode`, `--qwen`, `--droid`.

## Mapeo de enlaces (basado en dotagents)
Scope global:
- `.agents/CLAUDE.md` -> `~/.claude/CLAUDE.md` (si existe)
- `.agents/AGENTS.md` -> `~/.claude/CLAUDE.md` (fallback si no hay CLAUDE.md)
- `.agents/commands` -> `~/.claude/commands`
- `.agents/commands` -> `~/.factory/commands`
- `.agents/commands` -> `~/.codex/prompts`
- `.agents/commands` -> `~/.cursor/commands`
- `.agents/hooks`    -> `~/.claude/hooks`
- `.agents/hooks`    -> `~/.factory/hooks`
- `.agents/AGENTS.md` -> `~/.factory/AGENTS.md`
- `.agents/AGENTS.md` -> `~/.codex/AGENTS.md`
- `.agents/AGENTS.md` -> `~/.config/opencode/AGENTS.md`
- `.agents/commands` -> `~/.opencode/commands`
- `.agents/skills`   -> `~/.claude/skills`
- `.agents/skills`   -> `~/.factory/skills`
- `.agents/skills`   -> `~/.codex/skills`
- `.agents/skills`   -> `~/.cursor/skills`
- `.agents/skills`   -> `~/.opencode/skills`

Scope project:
- Solo commands/hooks/skills (sin AGENTS/CLAUDE).

## UX / Settings
- Nueva seccion: Settings -> Skills & Sync
  - Scope: Global / Project / Both
  - Status: linked/missing/conflict por CLI
  - Botones: Apply/Repair, Undo
  - Lista de skills validas + warnings
- En crear attempt:
  - Toggle: Sync before run (default OFF)
- En executor selector:
  - Opcion Ralphy

## Requisitos no funcionales
- Sin watcher de cambios. Sync manual + opcion previa a run.
- Resiliente en Windows (symlink/permissions):
  - Si falla symlink, mostrar instruccion de permisos.
  - Opcion fallback: copy mode (OFF por defecto).
- Log claro en UI para cambios y conflictos.

## Seguridad
- Warnings si scripts/hooks existen.
- Log de ejecuciones.
- `allowed-tools` de Agent Skills como referencia, pero no enforce hard en MVP.

## Criterios de aceptacion
- El usuario puede activar sync global y/o project.
- Las CLIs usan skills/commands/hooks via links creados por VK.
- Skills invalidas se detectan y se reportan.
- Ralphy ejecuta tareas en worktree con logs visibles.
- Undo revierte cambios.

## Riesgos
- Conflictos con archivos preexistentes en CLIs.
- Symlinks en Windows requieren permisos.
- Ralphy depende de CLIs instaladas.

## Hitos
- M1: Sync Manager + UI basica
- M2: Validacion Agent Skills
- M3: Ralphy executor
- M4: UX completa + logs

## Preguntas abiertas
- Ninguna por ahora.
