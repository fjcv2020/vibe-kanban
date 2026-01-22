# Tareas: Skills + Sync (.agents) + Ralphy Loop

## M1 - Configuracion y modelos
- [x] T1: Definir el modelo de configuracion de Sync (scopes, clients, sync-before-run, copy-mode)
  - [x] T1.1: Actualizar `Config` en `crates/services/src/services/config/versions/v8.rs`
  - [x] T1.2: Anadir enums/structs TS con `ts-rs` (si aplica)
  - [x] T1.3: Ajustar defaults y migracion (si aplica)
- [x] T2: Anadir API de Sync (backend)
  - [x] T2.1: Crear servicio `agent_sync` (paths, status, apply, undo)
  - [x] T2.2: Anadir rutas `/api/agent-sync/status`, `/apply`, `/undo`
  - [x] T2.3: Respuestas y errores estandarizados

## M2 - Sync Manager (.agents)
- [x] T3: Resolver paths y mapping de links
  - [x] T3.1: Implementar mapping global y project (segun dotagents)
  - [x] T3.2: Merge de scopes (project tiene prioridad)
- [x] T4: Apply/Repair + Backups
  - [x] T4.1: Crear backup con timestamp en `.agents/backup`
  - [x] T4.2: Crear symlinks (o copy mode opcional)
  - [x] T4.3: Detectar y reportar conflictos
- [x] T5: Undo
  - [x] T5.1: Restaurar ultimo backup
  - [x] T5.2: Limpiar links creados

## M3 - Frontend Settings
- [x] T6: UI Settings -> Skills & Sync
  - [x] T6.1: Nuevo item en navigation
  - [x] T6.2: Selector scope + clients
  - [x] T6.3: Estado (linked/missing/conflict)
  - [x] T6.4: Botones Apply/Undo
- [x] T7: Configuracion persistente
  - [x] T7.1: Integrar con `ConfigProvider` + `configApi.saveConfig`

## M4 - Agent Skills
- [ ] T8: Validacion de skills
  - [ ] T8.1: Parser `SKILL.md` (frontmatter)
  - [ ] T8.2: Validaciones segun spec
  - [ ] T8.3: Reportar warnings en UI

## M5 - Ralphy Executor
- [x] T9: Anadir executor `RALPHY`
  - [x] T9.1: Nuevo executor en `crates/executors`
  - [x] T9.2: Command builder para `ralphy`/`ralphy.sh`
  - [x] T9.3: Disponibilidad (detectar binario)
- [x] T10: Integracion UI
  - [x] T10.1: Icono/label
  - [x] T10.2: Seleccionable en AgentSelector
- [ ] T11: PRD mode
  - [ ] T11.1: Generar PRD desde description/title
  - [x] T11.2: Ejecutar `ralphy --prd <file>`

## M6 - Sync before run
- [x] T12: Ejecutar sync opcional antes de iniciar attempt
  - [x] T12.1: Toggle en create attempt
  - [x] T12.2: Llamar `/agent-sync/apply` antes de run
