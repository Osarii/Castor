---
name: project-estado-2026-11-13-opencode-logo
description: Estado al 2026-11-13 tarde: OpenCode, Codex revisor, tokens de caché y BASELINE comiteados en claude/castor-estilos; logo de Castor en sesión aparte; prueba de Castor preparada para el lunes 16
metadata:
  type: project
---

Rama `claude/castor-estilos` (sin push), commits locales: 8d77bb7 (OpenCode implementador), f93cf4a (tokens OpenCode desde step_finish, probado 1 vez con opencode/glm-5.3-flash-free), 14d62b8 (caché de Claude en recibos), 7a20956 (Codex supervisor/auditor elegible con `ORCHESTOR_SUPERVISOR_PROVIDER`/`ORCHESTOR_AUDITOR_PROVIDER`, regla AUDITOR_NOT_INDEPENDENT), f871006 (BASELINE.md; sin uso: el usuario NO usará Weir en el hackathon), d945366 (selectores Supervisor/Auditor en la pantalla Inicio, comando `configurar_revision`; global, no por proyecto; sin probar visualmente ni con Run real).
Preparado sin ejecutar: `orchestor/docs/castor-prueba/` (8 errores sembrados, `corrida.sh --ejecutar`), para el lunes 16 nov tras la 1:00 p. m., con permiso y PC con GPU.
El usuario dijo «olvidemos el logo»: el logo de Castor (sesión logo-castor, sin commit, carpeta `orchestor/docs/castor-logo/` sin seguimiento) queda en pausa. Antes: logo de Castor (mascota con smoking, lentes oscuros, palillo puntiagudo, paleta marrón): sesión aparte logo-castor (Opus 5.5), archivos en `orchestor/docs/castor-logo/mascota/`, sin commit; espera que el usuario elija A (contorno), B (plano) o C (insignia).
**Why:** el usuario quiere ahorrar cuota (Claude Pro al 82%).
**How to apply:** pendientes: Run real con Codex como revisor, elección por proyecto (hoy solo global), aislamiento real de OpenCode (escritura en Seatbelt), reglas por rol de tokens tras un Run nuevo. Ver [[project_hackathons_2026_11]] y [[project_multiusuario_nodos]].
