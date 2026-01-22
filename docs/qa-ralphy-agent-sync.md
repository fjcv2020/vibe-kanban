# QA Checklist: Ralphy + Agent Sync

## Contexto
- Objetivo: validar la integracion de Ralphy como executor y el flujo de Agent Sync (skills/commands/hooks/AGENTS).
- Puertos esperados en dev: frontend `http://127.0.0.1:3000/`, backend `http://127.0.0.1:3001/`.

## Prerrequisitos
- Ralphy CLI instalado y disponible en PATH (`ralphy`).
- Backend y frontend levantados.
- Proyecto/Repo local para pruebas (por ejemplo el repo `ralphy` en `C:\Users\fjcam\Desktop\AgentSquad\VibeKanban\ralphy`).
- Carpeta canonical `.agents/` creada en el scope elegido (global o project).

## Smoke tests
- La app carga sin pantalla blanca.
- `Settings > Agents` abre sin errores.
- `Settings > Skills Sync` abre sin errores.
- `GET /api/info` responde 200 (desde el frontend).

## Ralphy executor
1) Disponibilidad
   - En `Settings > Agents`, seleccionar RALPHY y comprobar disponibilidad (instalado/no instalado).
2) Schema/UI
   - En el panel de configuracion de RALPHY deben aparecer:
     - `append_prompt`
     - `mode` (TASK / PRD)
     - `engine` (opcional: CLAUDE/CODEX/CURSOR/OPENCODE/QWEN/DROID)
     - overrides de comando (CmdOverrides)
3) Ejecucion (modo TASK)
   - Crear un proyecto + repo.
   - Crear task con executor RALPHY y `mode=TASK`.
   - Ver logs: salida del CLI en tiempo real.
4) Ejecucion (modo PRD)
   - Crear task con `mode=PRD`.
   - Verificar que genera el archivo PRD temporal y ejecuta `ralphy --prd`.
5) Motor (engine)
   - Probar al menos 1 engine (ej. `--codex` o `--claude`).
   - Confirmar en logs que usa el flag correcto.
6) Errores esperados
   - Si `ralphy` no existe en PATH, mostrar estado `NotFound` y el run debe fallar con error claro.

## Agent Sync (Skills/Commands/Hooks/AGENTS)
### Configuracion
1) Abrir `Settings > Skills Sync`.
2) Elegir scope:
   - Global: `C:\Users\fjcam\.agents\`
   - Project: `<repo>\.agents\`
   - Both: aplicar ambos
3) Elegir clientes:
   - Claude, Codex, Cursor, Opencode, Factory (segun necesidad)
4) Elegir modo:
   - `copy_mode=false` (symlink)
   - `copy_mode=true` (copia)

### Status
- Click en "Check status":
  - `Linked`: target apunta a source
  - `Missing`: target no existe
  - `Conflict`: target existe pero no es link correcto

### Apply
1) Con `copy_mode=false`, aplicar:
   - Verifica que se crean symlinks en:
     - `.claude/skills`
     - `.codex/skills`
     - `.cursor/skills`
     - `.opencode/skills`
     - `.factory/skills`
2) Con `copy_mode=true`, aplicar:
   - Verifica copias reales en los targets.
3) Verificar backups:
   - `.agents/backup/<timestamp>/manifest.json`

### Undo
- Ejecutar undo:
  - Restaura backups
  - Elimina targets creados

### AGENTS/CLAUDE override
- Si existe `.agents/CLAUDE.md`, debe usarse como source para `CLAUDE.md`.
- Caso contrario, se usa `.agents/AGENTS.md`.

## Skills en repo ralphy
- En el repo `ralphy`, revisar:
  - `.agents/skills/` contiene los skills creados.
  - En `Settings > Skills Sync`, status muestra `Linked` o `Missing` segun el modo.
  - `Apply` deberia propagar a los clientes seleccionados.

## Regresion basica
- Ejecutores existentes siguen funcionando (Claude/Codex/Cursor).
- Logs en tiempo real funcionan (no "Connection failed").
- Crear proyecto/repo/task sin errores.

## Evidencias a recolectar
- Captura de `Settings > Agents` con schema RALPHY visible.
- Logs de un run RALPHY (TASK y PRD).
- Screenshot de `Skills Sync` con status y resultados de Apply/Undo.
