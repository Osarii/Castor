# Corrección del funcionamiento de Castor `.sp`

## Hecho

- El validador resuelve `var(--token)` contra los tokens del pack antes de comprobar colores, radios, anchos y fuentes; informa los tokens inexistentes.
- El compilador valida el pack antes de procesar los componentes. Separé escape HTML, parámetros, generación de `tokens.css` y sugerencias en cuatro módulos pequeños sin cambiar la API ni la salida.
- Añadí pruebas de los dos ejemplos con los tres packs, de tokens y literales inválidos y de la prioridad del error de pack.
- Aclaré la medición en la documentación, el script y la vista; añadí `orchestor/logs/` a `.gitignore`.

## Verificación

- `bun test`: 76 pruebas aprobadas, 0 fallidas.
- `bun run build`: correcto; entrada `index` 50,08 KB gzip, vista Estilos 23,52 KB gzip.
- `bun run sp:medir`: 570 caracteres `.sp`, 2.945 HTML/CSS de referencia, 3.033 JSON; estimación `caracteres/4`.
- `bun run sp:compilar src/lib/estilos/sp/ejemplos/ejemplo-1.sp --out /tmp/castor-sp-codex`: correcto con `castor-minimal`; HTML 6.645 caracteres y `tokens.css` 752.
- `bun run dev --host 127.0.0.1`: abrí Estilos en Playwright, cargué el ejemplo válido y pulsé Compilar mediante activación DOM porque el clic físico fue interceptado por el contenedor. La vista mostró «Cumple tokens (27 colores)».

## Límites

- La consola del navegador registró errores 404 de `/api/estado_servicios`, `/api/listar_proyectos` y `/api/listar_misiones` del lienzo sin backend. Por ello no se verificó la condición de consola sin errores.
- No ejecuté la prueba real del prompt separado ni medí tokens o costo con un modelo.
- No comprobé visualmente la vista de escritorio Tauri; la comprobación fue en Vite local.

SP-CODEX: TERMINADO
