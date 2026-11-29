Sí: implementa la tarea descrita abajo, escribiendo los cambios en tu carpeta de trabajo.

# Encargo 4 · Versiones manuales de notas locales

**Puede ir en paralelo con los encargos 1, 2 y 3.** No depende de sus cambios.
Objetivo: añadir revisiones consultables de Notas rápidas, como primer paso local
hacia resultados con versiones. No construir una galería general de artefactos.

## Contexto y alcance de escritura

`prototipo/src/lib/shell/Notas.svelte` ya guarda al escribir en
`quimera:notas-rapidas:v1`, con aviso si falla. `notasModelo.ts` contiene
lectura/guardado, copia por Clipboard API y exportación Markdown con limpieza
de URL/DOM. `notasModelo.test.ts` cubre contenido actual sin guardar, Unicode,
saltos de línea y fallos. Mantén esas funciones y firmas.

La biblioteca `src/lib/modulos/quimera/Quimera.svelte` es de casos, no artefactos.
`modulos/design/HistoryPanel.svelte` revierte operaciones de archivos; no es el
almacén adecuado para versiones de notas. No toques ninguno.

Solo puedes escribir:

- `prototipo/src/lib/shell/Notas.svelte`.
- `prototipo/src/lib/shell/notasModelo.ts` y `notasModelo.test.ts`, solo si hace
  falta parametrizar exportación para una revisión sin romper firmas actuales.
- Nuevos `prototipo/src/lib/shell/notasVersiones.ts` y
  `notasVersiones.test.ts`.

No cambies escritorio, navegación, paneles, biblioteca, servicios ni Rust.

## Resultado requerido

1. Acción explícita «Guardar versión» del contenido actual del editor, incluso
   si falló el autoguardado. No versionar cada pulsación, al montar o al cerrar.
   Contenido vacío no guarda una versión. Si coincide exactamente con la última,
   informa que ya existe y no duplica.
2. Guarda revisiones locales separadas del apunte actual, bajo una clave nueva
   versionada `quimera:notas-versiones:v1`. Registros con identificador estable,
   fecha ISO y texto exacto. Nunca sobrescribas ni migres destructivamente
   `quimera:notas-rapidas:v1`; las notas previas siguen abriendo sin historial.
   No necesitas importar nada de otros encargos.
3. Lista compacta de revisiones con fecha y número; seleccionar solo muestra el
   texto de esa revisión, sin modificar el editor. Vista como texto escapado,
   sin HTML activo ni renderizadores nuevos. Permite copiar y exportar la versión
   seleccionada mediante el patrón existente; cada acción debe usar ese texto,
   no el borrador. El archivo puede llamarse `quimera-notas-version-N.md`.
   Mantén Copiar/Exportar actuales sobre el editor y sus avisos de error.
4. Acota a 10 revisiones y 256 KiB de texto UTF-8 total, máximo 64 KiB por
   revisión. Calcula bytes solo al guardar, no al escribir. Si excede el límite,
   rechaza con explicación y conserva el borrador y todas las versiones: no
   elimines la más antigua automáticamente.
5. Para liberar espacio permite eliminar una versión con confirmación explícita,
   sin afectar las demás o al editor. Persiste primero y actualiza la lista
   solo al éxito; ante fallo conserva la lista. No añadas vaciado global.
6. Lee y valida el almacenamiento solo al montar el panel. Si JSON/esquema/IDs/
   fechas/textos son inválidos o supera límites, muestra error y no sobrescribas
   esa clave ni simules que está vacía y se puede guardar encima. El apunte actual,
   su copia y exportación deben seguir disponibles. No añadas recuperación que
   borre datos corruptos; déjala pendiente en el informe.
7. Captura fallos de cuota/almacenamiento/portapapeles/descarga. No anuncies
   «guardado» antes de persistir ni «archivo guardado» al solicitar descarga.
   Libera recursos temporales igual que la exportación actual. No mantengas
   copias extra de todas las revisiones en varios estados ni snapshots en timers.

No hace falta restaurar sobre el editor: consulta/copiar/exportar una revisión
cierra este alcance sin riesgo de pisar el borrador. Restauración, comparación,
versionado de archivos generados por agentes, galería y comentarios quedan
expresamente posteriores. No añadas controles deshabilitados que los prometan.

## Aceptación y pruebas

Pruebas Bun aisladas, sin almacenamiento real del usuario: instalación con
apunte v1 y sin historial; guardado manual del borrador; texto idéntico que no
duplica; dos textos diferentes que conservan bytes exactos; Unicode y CRLF/LF;
límite de 10 y tamaños UTF-8 en el borde; fallo de escritura que conserva datos;
JSON/esquema inválido que no se sobrescribe; IDs repetidos; selección/copia/
exportación que usan la revisión exacta; eliminar cancelado y persistencia
rechazada que no quitan una revisión. Conserva los tests actuales de notas.

No leas todos los casos o archivos del proyecto para poblar la lista, ni uses
servicios, IA, observadores de disco o nuevas dependencias. No prometas
persistencia compartida con Android ni sincronización entre dispositivos.

## Reglas de ejecución

Proyecto Quimera (antes Castor), Svelte 5 + Tauri 2 + Rust en `prototipo/`.
Trabaja únicamente en tu carpeta de trabajo. Revisa primero cambios parciales y
continúalos sin sobrescribir trabajo ajeno. Lee `/Users/osariii/.codex/RTK.md`;
antepone `rtk` a los comandos de shell. No hagas git add/commit/push/merge/stash
ni cambies de rama. No instales ni descargues nada. Solo Bun y Cargo, sin Node,
Playwright, Electron, Chromium ni dependencias nuevas. No SQL, migraciones,
despliegues, Supabase, GitHub ni envío de datos a servicios reales. No toques
llaveros ni escribas en ~/.codex o ~/.claude.

La optimización tiene prioridad: conserva imports y montaje diferidos, sin nuevos
procesos, sondeos, índices ni tareas al arrancar. No aumentes trabajo continuo;
documenta límites de rendimiento sin afirmar mejoras que no mediste.
Cada archivo de código debe quedar en ≤950 líneas. Textos de interfaz en español,
estados reales y controles funcionales. Usa los tokens de `prototipo/src/app.css`
y la paleta vigente «Grafito y rojo» de `docs/noche/paleta-c.md`.
Respeta `docs/diseno/APARIENCIA-DESKA.md`, `ESCRITORIO-QUIMERA.md` y
`ACCESIBILIDAD.md`: se pule el diseño del compañero, no se reemplaza.
Teclado, foco visible, texto ampliado y estados distinguibles sin depender del color.

No toques asistente, mascota, voz ni sus contratos: los trabaja otro agente.
No lances agentes ni consultes cuotas reales durante la implementación o pruebas.
Cualquier acción de producto que pueda lanzar agentes o gastar cuota exige
confirmación explícita previa; cancelar debe producir cero invocaciones.
Usa dobles aislados para probar estas rutas, nunca credenciales o cuentas reales.
No añadas botones de prueba que lancen trabajo.

Antes de entregar, desde `prototipo/`: `rtk bun test src` y
`rtk bun run check`. Si excepcionalmente el alcance autorizado incluyera Rust,
`rtk cargo test --offline` en cada crate tocado; no cambies
`CARGO_TARGET_DIR`. En este encargo Rust está fuera del conjunto de escritura.
No ejecutes scripts de navegador ni de instalación. Si algo falla, explica la
causa y separa fallos previos de los tuyos. No amplíes el alcance para arreglar
fallos ajenos. Termina con un informe corto en español: cambios, pruebas,
pendientes y lo no verificado. No necesitas editar documentación compartida.
