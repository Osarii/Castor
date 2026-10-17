# MVP supervisado de JCVH

Estado de seguridad: ORCHESTOR solo almacena Plan v2, handoffs y evidencia declarada por el operador. No inicia Claude, Codex, Git, npm ni un servidor de vista previa. `EXTERNAL_RUN_REPORTED` no es un recibo autenticado de proveedor ni una ejecución B2.

## Preparación manual

1. Registre únicamente un repositorio desechable en `orchestor/.data/projects.json`. El registro puede incluir `preview_port` (por ejemplo, `5173`); ORCHESTOR solo expondrá `http://127.0.0.1:<preview_port>`.
2. En Mission Control, seleccione ese proyecto, cargue el `PROJECT.md` aprobado como especificación o importe un Plan v2 revisado, y pulse **Preparar flujo supervisado**.
3. Descargue un handoff por tarea. Confirme personalmente el SHA base antes de cualquier edición:

```sh
git rev-parse HEAD
git status --short
```

4. Abra una terminal independiente en el worktree desechable de la tarea. Los comandos disponibles se comprobaron con `codex --help` y `claude --help`; inicie una sesión interactiva de forma manual, revise permisos y no use opciones de bypass. Elija el modelo solamente tras verificar que está disponible en esa CLI.

```sh
codex --sandbox workspace-write --ask-for-approval on-request
claude --permission-mode manual
```

5. Tras cada ejecución humana, revise personalmente:

```sh
git status --short
git diff --check
git diff --name-only
git rev-parse HEAD
```

Ejecute los comandos de prueba que ya declara la tarea, únicamente desde esa terminal y con su aprobación. Pegue el manifiesto de archivos, salida de pruebas, notas, SHA y modelo declarado en Mission Control. Marque `VERIFIED_BY_OPERATOR` solo después de revisar el diff. Marque `INTEGRATED_LOCAL` solo tras comprobar el HEAD local; sigue siendo una declaración del operador, no una verificación de ORCHESTOR.

Para la vista previa, inicie Vite manualmente en el puerto registrado y use **Abrir en otra pestaña**. Si el servidor no está activo, la interfaz no afirma que el sitio exista.

## Handoff visual para Claude Code

`visual_design_owner=claude_code`; `technical_logic_owner=codex_cli`; `shared_entrypoint_owner=human_operator`.

Claude es el único responsable de dirección artística, composición, responsive, tipografía, color, animación, estados de foco, contraste y QA visual de JCVH. Construye componentes React/CSS reales dentro de los paths permitidos por el Plan; no cambia `src/App.*`, configuración, servicios, datos ni políticas. Respeta `PROJECT.md`, evita datos personales/sensibles, no inventa impacto, relaciones institucionales ni personas identificables, y prepara móvil (~390 px), tableta (~834 px), escritorio y reduced motion. La integración de entrypoints es humana; después de integrar, Claude hace la revisión visual.

Antes de trabajar, inspecciona las skills/plugins disponibles en el worktree. Si existen, prioriza `frontend-design`, `ui-ux-pro-max`, `vercel-react-best-practices`, `web-design-guidelines`, Playwright/browser para capturas de 390/834/escritorio y Context7. No instales nada sin autorización y documenta cualquier cobertura ausente.

Referencias informativas, no permiso de copia ni autorización de red: https://21st.dev/ · https://uiverse.io/ · https://github.com/Osarii/test_1 · https://github.com/Osarii/test_1/blob/main/PROJECT.md · https://www.facebook.com/people/Jovenes-contra-la-violencia-Honduras/100064690088664/?ref=1 · https://www.facebook.com/permalink.php?story_fbid=pfbid02dWmtC6MwN6q9eSkZkVySsx5GHrjtff3J1bNJUGKH8o5dW4cqqZogzkTy5UmEaDNVl&id=100064690088664&rdid=CpJ36dcvXaFpgBQn · https://news.un.org/es/story/2022/12/1517632 · https://coolors.co/f08700-f49f0a-efca08-00a6a6-bbdef0.

Antes de reutilizar un componente de 21st.dev/Uiverse, inspecciona su página, fuente, dependencias y licencia; conserva avisos/procedencia. No descargues ni despliegues assets de Facebook/UN sin licencia. El criterio de salida visual exige capturas revisadas por Claude de la aplicación fusionada; pruebas de lógica de Codex no prueban finalización visual.

## Primer uso propuesto

Con autorización separada, cree un repositorio JCVH desechable desde una fuente aprobada, confirme que no es `main` ni otro worktree fuente, registre el puerto de Vite, importe el plan de ejemplo ajustado al `PROJECT.md` real, y realice primero una tarea Claude visual y una tarea Codex de datos de scopes disjuntos. El operador integra y abre la vista previa local. Ninguna parte de este runbook autoriza clonar, ejecutar modelos o modificar repositorios oficiales.
