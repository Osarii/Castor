# Patrón de color · Encargo 74

**Cada color tiene un solo significado en toda la app.** Si algo no pertenece a esa familia, no usa ese color.

| Familia | Uso único | Tokens |
| --- | --- | --- |
| Acento | Acción principal, selección actual y foco | `--acento`, `--acento-texto`, alias `--pri*`, `--boton-pri`, `--focus-line` |
| Éxito | Terminado bien: Verificada, Integrada, pruebas pasadas | `--ok`, `--okf` |
| Activo | Trabajando ahora; siempre con punto del motor | `--traza-en-curso` |
| Atención | Necesita a la persona: Detenida, aprobación | `--atencion` (alias `--atn`), `--atnf` |
| Error | Falló o se perdió algo | `--rojo`, `--rojof` |
| Información | Avisos neutrales, versión y consejos | `--informacion`, `--informacion-fondo` |
| Neutro | Categorías, stack, agentes, metadatos, pendiente, descartada, caché | `--txt2`, `--txt3`, `--linea2` |

Las categorías son pastillas neutras con borde y fondo transparente. Las pastillas de estado comparten alto de 24 px, radio y peso 600. «En vivo» lleva texto neutro y punto activo; no texto azul. Los estados mantienen sus nombres para no depender solo del color. La marca usa #8C0E03 para botones y una variante legible para texto; nunca para error o categorías. Se conservan exactamente los tokens y valores de superficies, bordes y textos base del commit 73; los colores de sombras y velos que estaban en componentes se trasladan sin alterar sus valores.

## Base y alcance

Base: `86212280` (encargo 73), árbol limpio, `bun test`: **1189 pass, 0 fail, 259 archivos**. Sin cambios de formatos guardados, servicios ni Rust. Sin dependencias, commit o push.

## Inventario previo y destino

Inventario de todas las referencias a tokens, `color-mix` y colores literales en `src/` antes de aplicar el patrón. Los alias de superficies y texto se conservan. Las referencias semánticas se resuelven en el mapa compartido; un literal nunca se convierte en un nuevo significado decorativo.

| Componente / archivo | Colores encontrados (incluye mezclas por sus tokens) | Destino |
| --- | --- | --- |
| `src/App.svelte` | `--borde`, `--boton-pri`, `--escritorio`, `--focus-line`, `--mono`, `--r-panel`, `--sobre-boton-pri`, `--sombra-panel`, `--superficie`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/app.css` | `#0000000d`, `#00000012`, `#00000018`, `#00000024`, `#00000040`, `#0004`, `#0008`, `#090909`, `#0e0e10a0`, `#100b09`, `#111110`, `#141516`, `#151412`, `#171614`, `#191a1b`, `#1c1a1854`, `#1e1f20`, `#202122`, `#222521`, `#232426`, `#27282a`, `#275b7a`, `#282623`, `#283c49`, `#292124`, `#2a2b2e`, `#2c2c2f`, `#2d2d30`, `#302919`, `#315b3c`, `#333336`, `#34312d`, `#345859`, `#352622`, `#363638`, `#383638`, `#38393c`, `#45423c`, `#4e4b45`, `#615b53`, `#665382`, `#706b62`, `#777168`, `#777274`, `#795d1d`, `#81786d`, `#83bfdc`, `#872b30`, `#933a2b`, `#9c2444`, `#a19b90`, `#a3bcbc`, `#a72420`, `#a9a19b`, `#aaa398`, `#ad4521`, `#b51e19`, `#beb7b0`, `#bf4f27`, `#c0a8db`, `#c8c3b8`, `#c9bfb9`, `#cacbd0`, `#d0cbc1`, `#d92822`, `#dad4ca`, `#dcd7ce`, `#dedbd2`, `#e1edf5`, `#e2dfd9`, `#e3e4e8`, `#e52e28`, `#e56b3f`, `#e5cc91`, `#e5e0d7`, `#e5e1da`, `#e6ddd7`, `#e9e6de`, `#e9e6df`, `#eae7e1`, `#ececee0f`, `#ececee14`, `#ececee1f`, `#ececee24`, `#eeebe6`, `#f0dcd5`, `#f0e5c6`, `#f1a28c`, `#f1eeea`, `#f3f0e8`, `#f4f2ee`, `#faf8f2`, `#faf9f7`, `#ff5148`, `#ff786e`, `#ffacb7`, `#fff`, `#fff2df`, `#ffffff`, `#ffffff0a`, `#ffffffa0`, `--atn`, `--atnf`, `--azul-texto`, `--bg`, `--boton-pri`, `--boton-pri-hover`, `--campo`, `--focus-line`, `--fondo-degradado`, `--h-control-g`, `--hover`, `--lado`, `--linea`, `--linea2`, `--mono`, `--ok`, `--panel`, `--panel-2`, `--pri`, `--pri-t`, `--r-boton`, `--r-control`, `--r-md`, `--resalte`, `--riel`, `--rojo`, `--rojof`, `--sans`, `--secundario`, `--secundario-hover`, `--sel`, `--shadow-raised`, `--sobre-boton-pri`, `--sobre-pri`, `--sobre-secundario`, `--tarjeta-vidrio`, `--titulo`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/correoConfirmado.css` | `--panel`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/layout/NuevaTarea.svelte` | `--campo`, `--f-base`, `--f-dialogo`, `--f-etiqueta`, `--f-sec`, `--focus-line`, `--h-control`, `--linea`, `--linea2`, `--mono`, `--ok`, `--okf`, `--panel`, `--pri`, `--r-capsula`, `--r-control`, `--r-dialogo`, `--r-tarjeta`, `--rojo`, `--s2`, `--s3`, `--s4`, `--shadow-raised`, `--sobre-pri`, `--txt`, `--txt2`, `--txt3`, `--velo-escritorio` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/Accesibilidad.svelte` | `--atn`, `--campo`, `--linea`, `--linea2`, `--ok`, `--pri`, `--rojo`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/AgentePersonalizado.svelte` | `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/Ajustes.svelte` | `--campo`, `--focus-line`, `--linea`, `--linea2`, `--pri`, `--r-control`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/ApiKeys.svelte` | `--linea`, `--rojo`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/AvisoCorreo.svelte` | `--f-sec`, `--linea2`, `--panel`, `--r-panel`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/Correo.svelte` | `--campo`, `--f-sec`, `--linea`, `--linea2`, `--panel-2`, `--r-control`, `--r-panel`, `--rojo`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/CostosApi.svelte` | `--linea`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/CuentasIA.svelte` | `--linea` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/CuotaAgente.svelte` | `--atn`, `--f-sec`, `--linea`, `--panel`, `--traza-en-curso`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/FilaAjuste.svelte` | `--f-sec`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/HojaAgente.svelte` | `--f-base`, `--linea2`, `--panel`, `--r-sm`, `--rojo` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/InspectorAgente.svelte` | `--atn`, `--f-sec`, `--linea`, `--linea2`, `--ok`, `--rojo`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/PanelConsumo.svelte` | `--campo`, `--linea`, `--panel-2`, `--r-control`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/RegistroAgentes.svelte` | `--borde-superior-tarjeta`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--focus-line`, `--linea`, `--panel`, `--r-control`, `--rojo`, `--traza-en-curso`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/ajustes/Voz.svelte` | `--f-sec`, `--rojo`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/apps/DatosNuevaApp.svelte` | `--campo`, `--f-base`, `--f-sec`, `--focus-line`, `--hover`, `--linea2`, `--mono`, `--pri-t`, `--r-control`, `--r-sm`, `--sidebar-activo`, `--sidebar-activo-texto`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/apps/HerramientasApps.svelte` | `--fondo`, `--linea`, `--mono`, `--pri-t`, `--r-sm`, `--rojo`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/apps/InspectorApp.svelte` | `--linea`, `--mono`, `--panel`, `--rojo`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/apps/ListaApps.svelte` | `--atn`, `--hover`, `--linea`, `--ok`, `--pri-t`, `--rojo`, `--sans`, `--sel`, `--txt`, `--txt2`, `--txt3` | Estado → PastillaEstado; tipo / stack → PastillaCategoria. |
| `src/lib/modulos/apps/Panel.svelte` | `--linea` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/apps/PermitirDependencias.svelte` | `--mono`, `--rojo`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/apps/ProbarApp.svelte` | `--fondo`, `--linea`, `--mono`, `--r-sm`, `--rojo`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/Asistente.svelte` | `--campo`, `--f-base`, `--f-sec`, `--focus-line`, `--hover`, `--linea`, `--ok`, `--r-sm`, `--salvia-estado`, `--sel`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/Panda.svelte` | `--panda-claro`, `--panda-oscuro`, `--panda-pliegue`, `--pri`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/TextoRespuesta.svelte` | `--campo`, `--linea`, `--mono`, `--pri-t`, `--r-control` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/compositor/CompositorConversar.svelte` | `--campo`, `--focus-line`, `--linea`, `--linea2`, `--r-md`, `--r-sm`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/compositor/SelectorProveedor.svelte` | `--f-sec`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/compositor/SugerenciasPortada.svelte` | `--f-etiqueta`, `--f-sec`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/compositor/VacioConversar.svelte` | `--f-vista`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/coordinador/Coordinador.svelte` | `--atn`, `--borde-estado`, `--campo`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--focus-line`, `--hover`, `--linea2`, `--ok`, `--r-control`, `--rojo`, `--salvia-estado`, `--sans`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/coordinador/EditorDecisiones.svelte` | `--campo`, `--f-base`, `--f-etiqueta`, `--linea`, `--linea2`, `--r-control`, `--rojo`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/coordinador/EditorPlan.svelte` | `--campo`, `--f-base`, `--f-sec`, `--focus-line`, `--linea2`, `--r-control`, `--rojo`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/coordinador/SeguimientoCoordinador.svelte` | `--color-estado`, `--f-base`, `--f-sec`, `--linea`, `--rojo`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/hilo/AccionesMensaje.svelte` | `--f-etiqueta`, `--ok`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/hilo/BajarAlFinal.svelte` | `--f-sec`, `--hover-vista`, `--linea2`, `--panel`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/hilo/ErrorMensaje.svelte` | `--f-base`, `--linea`, `--rojo`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/hilo/IndicadorPensando.svelte` | `--f-sec`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/hilo/LlamadaHerramienta.svelte` | `--atn`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--hover-vista`, `--linea`, `--mono`, `--ok`, `--pri-t`, `--r-sm`, `--traza-en-curso`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/hilo/MensajeHilo.svelte` | `--f-etiqueta`, `--hover-vista`, `--r-capsula`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/asistente/hilo/PartesMensaje.svelte` | `--linea`, `--panel`, `--r-md` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/automatizaciones/Automatizaciones.svelte` | `--linea`, `--panel` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/automatizaciones/AvisoAutomatizaciones.svelte` | `--f-sec`, `--linea2`, `--r-panel`, `--superficie`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/automatizaciones/CorridasAutomatizacion.svelte` | `--linea` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/automatizaciones/EditorAutomatizacion.svelte` | `--boton-pri`, `--linea` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/automatizaciones/ListaAutomatizaciones.svelte` | `--linea`, `--linea2`, `--ok`, `--rojo`, `--traza-en-curso`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/automatizaciones/RecordatoriosAnteriores.svelte` | `--linea`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/automatizaciones/ResumenMarkdown.svelte` | `--linea`, `--linea2`, `--panel-2`, `--pri-t`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/automatizaciones/automatizaciones.css` | `--campo`, `--linea`, `--linea2`, `--r-control`, `--rojo`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cerebro/ColeccionesCerebro.svelte` | `--campo`, `--linea2`, `--mono`, `--r-sm`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cerebro/Cupos.svelte` | `--h-control`, `--linea`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cerebro/Directorio.svelte` | `--hover`, `--r-control`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cerebro/Gasto.svelte` | `--h-control`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cerebro/Impacto.svelte` | `--atn`, `--f-sec`, `--linea`, `--rojo` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cerebro/Panel.svelte` | `--campo`, `--linea2`, `--r-control`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cerebro/Seguridad.svelte` | `--atn`, `--f-sec`, `--linea`, `--ok`, `--rojo`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cerebro/Veredicto.svelte` | `--atn`, `--f-base`, `--f-sec`, `--focus-line`, `--h-control`, `--linea`, `--mono`, `--pri`, `--pri-t`, `--rojo`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cerebro/cerebro.css` | `--campo`, `--f-base`, `--f-sec`, `--focus-line`, `--h-control`, `--hover`, `--linea2`, `--marca-vista`, `--mono`, `--pri`, `--pri-t`, `--r-sm`, `--rojo`, `--sobre-pri`, `--txt`, `--txt2`, `--vidrio-pri-hover` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/chat/CompositorChat.svelte` | `--campo`, `--focus-line`, `--linea2`, `--r-md`, `--r-sm`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/chat/ContextoChat.svelte` | `--atn`, `--linea2`, `--mono`, `--panel`, `--pri-t`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/chat/ListaMensajes.svelte` | `--f-etiqueta`, `--hover-vista`, `--lateral-vista`, `--linea2`, `--panel`, `--pri-t`, `--r-boton`, `--r-md`, `--rojo`, `--rojof`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/chat/MensajesEnCola.svelte` | `--borde-vista`, `--campo`, `--linea2`, `--r-boton`, `--r-control`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/chat/TarjetaPlan.svelte` | `--atn`, `--atnf`, `--campo`, `--linea`, `--linea2`, `--ok`, `--okf`, `--panel`, `--r-md`, `--rojo`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cuotas/CuotaCuenta.svelte` | `--atn`, `--f-sec`, `--ok`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/cuotas/PanelCuotas.svelte` | `--campo`, `--ok`, `--panel`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/BrowserHub.svelte` | `--campo`, `--hover`, `--linea`, `--linea2`, `--marco-linea`, `--mono`, `--panel`, `--pri`, `--pri-t`, `--rojo`, `--sel`, `--sobre-pri`, `--sombra-menu`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/BrowserStart.svelte` | `--bg`, `--campo`, `--escala-texto`, `--focus-line`, `--linea`, `--linea2`, `--ok`, `--panel`, `--pri-t`, `--r-boton`, `--sans`, `--sel`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/CaptureGallery.svelte` | `--linea`, `--panel` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/CaptureView.svelte` | `#fff` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/DynamicPreview.svelte` | `--bg`, `--centro`, `--inspeccion`, `--sobre-inspeccion` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/HistoryPanel.svelte` | `--linea`, `--panel` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/LodgePreview.svelte` | `--focus-line`, `--panel-2`, `--prif` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/ScreenshotEditor.svelte` | `#0009`, `#ef4444`, `--bg`, `--focus-line`, `--linea`, `--panel`, `--panel-2`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/EditorElemento.svelte` | `#fff`, `--bg`, `--f-etiqueta`, `--focus-line`, `--linea`, `--okf`, `--panel`, `--panel-2`, `--pri-t`, `--rojof`, `--sel`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/design-mode.css` | `--atn`, `--atnf`, `--bg`, `--campo`, `--control-suave`, `--f-sec`, `--focus-line`, `--linea`, `--linea2`, `--marco-linea`, `--mono`, `--ok`, `--panel`, `--pri`, `--pri-t`, `--r-boton`, `--r-control`, `--r-panel`, `--rojo`, `--rojof`, `--segmento-fondo`, `--sel`, `--sobre-pri`, `--sombra-tarjeta`, `--txt`, `--txt2`, `--workspace` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/design/visualStyles.ts` | `#000000` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/escucha/BandejaReportes.svelte` | `--f-sec`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/escucha/escucha.css` | `--acento-fondo`, `--acento-texto`, `--atencion`, `--atencion-fondo`, `--atn`, `--campo`, `--error`, `--error-fondo`, `--f-base`, `--f-sec`, `--focus-line`, `--informacion`, `--informacion-fondo`, `--linea`, `--linea2`, `--mono`, `--ok`, `--panel`, `--pri-t`, `--r-lg`, `--r-md`, `--rojo`, `--rojof`, `--sel`, `--sombra-panel`, `--txt`, `--txt2`, `--txt3`, `rgba(0, 0, 0, .12)`, `rgba(0, 0, 0, 0.45)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/escucha-publico/escucha-publico.css` | `--atn`, `--atnf`, `--focus-line`, `--hover`, `--linea`, `--linea2`, `--ok`, `--panel`, `--pri`, `--pri-t`, `--r-lg`, `--r-md`, `--r-sm`, `--rojo`, `--s1`, `--s2`, `--s3`, `--s4`, `--s5`, `--s6`, `--s7`, `--sans`, `--sel`, `--sobre-pri`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/hoy/AvanceHoy.svelte` | `--fraccion`, `--huecos`, `--linea2`, `--panel`, `--panel-2`, `--r-capsula`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/hoy/Hoy.svelte` | `--atn`, `--atnf`, `--campo`, `--linea`, `--ok`, `--panel`, `--r-panel`, `--sel`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/hoy/ProyectosHoy.svelte` | `--campo`, `--linea`, `--ok`, `--r-panel`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/hoy/RecursosHoy.svelte` | `--acento`, `--ancla`, `--base`, `--linea`, `--linea2`, `--margen`, `--ok`, `--panel`, `--r-control`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/importacion/BarraClonado.svelte` | `--campo`, `--linea2`, `--ok`, `--panel` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/importacion/DatosClaveInforme.svelte` | `--linea`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/importacion/HojaImportacion.svelte` | `--atn`, `--linea`, `--panel`, `--txt`, `--txt2`, `--velo-escritorio` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/importacion/InformeImportacion.svelte` | `--atencion`, `--atencion-fondo`, `--atn`, `--error`, `--error-fondo`, `--f-sec`, `--hover`, `--linea`, `--linea2`, `--panel`, `--panel-2`, `--r-capsula`, `--sel`, `--superficie`, `--traza-en-curso`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/importacion/SeccionesInforme.svelte` | `--linea`, `--linea2`, `--panel` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/importacion/ValorCopiableInforme.svelte` | `--hover`, `--linea2`, `--panel`, `--sel`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/inspector/Carpeta.svelte` | `--f-sec`, `--focus-line`, `--hover`, `--linea`, `--pri-t`, `--r-control`, `--sel`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/inspector/Inspector.svelte` | `--campo`, `--f-base`, `--f-sec`, `--linea`, `--mono`, `--r-control`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/inspector/VistaArchivoBinario.svelte` | `--linea`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/integraciones/HerramientasDesarrollo.svelte` | `#b42318`, `#e35b2c`, `#f26b3a`, `--error`, `--f-sec`, `--font-mono`, `--linea`, `--ok`, `--panel`, `--panel-2`, `--pri-t`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/integraciones/IntegracionesPanel.svelte` | `--f-sec`, `--rojo` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/integraciones/ServiciosIngenieria.svelte` | `#b42318`, `--campo`, `--error`, `--f-sec`, `--focus-line`, `--linea`, `--linea2`, `--ok`, `--panel`, `--panel-2`, `--pri`, `--pri-t`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/integraciones/gmail/GmailPanel.svelte` | `--campo`, `--f-sec`, `--focus-line`, `--linea`, `--linea2`, `--panel-2`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/integraciones/spotify/SpotifyPanel.svelte` | `--campo`, `--f-sec`, `--linea`, `--linea2`, `--panel`, `--panel-2`, `--pri-t`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/integraciones/trello/TrelloPanel.svelte` | `--campo`, `--f-sec`, `--linea`, `--linea2`, `--panel-2`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/internet/Navegador.svelte` | `--campo`, `--centro`, `--f-sec`, `--f-vista`, `--focus-line`, `--linea2`, `--r-control`, `--rojo`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/internet/Pestanas.svelte` | `--atn`, `--escala-texto`, `--linea`, `--panel-2`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/internet/ProyectoNavegador.svelte` | `--borde-superior-tarjeta`, `--campo`, `--f-base`, `--f-sec`, `--linea`, `--r-md`, `--rojo`, `--traza-en-curso`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/lienzo/Lienzo.svelte` | `#99ad75`, `--atn`, `--bg`, `--f-base`, `--f-sec`, `--focus-line`, `--hover`, `--linea`, `--ok`, `--panel`, `--progreso-tinta`, `--punto-lienzo`, `--r-tarjeta`, `--rojo`, `--sombra-tarjeta`, `--tarjeta-vidrio`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/lienzo/TrazaAgente.svelte` | `--atn`, `--linea2`, `--mono`, `--ok`, `--panel`, `--pri`, `--sans`, `--sombra-panel`, `--traza-en-curso`, `--txt`, `--txt2`, `--txt3` | Trabajo / tiempo real → Activo con punto; disponibilidad → neutro; fallos → Error; intervención → Atención. |
| `src/lib/modulos/notas/Notas.svelte` | `--campo`, `--f-vista`, `--linea`, `--linea2`, `--panel`, `--r-control`, `--r-md`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/notas/VersionesLocales.svelte` | `--campo`, `--linea`, `--r-control`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/permisos/AjustePermisos.svelte` | `--rojo`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/permisos/PermisosTarea.svelte` | `--campo`, `--focus-line`, `--linea2`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/permisos/SelectorPermisos.svelte` | `--campo`, `--focus-line`, `--linea2`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/AccionesFase.svelte` | `--campo`, `--focus-line`, `--h-control-g`, `--linea2`, `--mono`, `--ok`, `--okf`, `--r-control`, `--rojo`, `--rojof`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/ActividadEnVivo.svelte` | `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/CorridaDetenida.svelte` | `--atnf`, `--f-base`, `--linea2`, `--r-panel`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/CrearObjetivo.svelte` | `--bg`, `--linea`, `--linea2`, `--mono`, `--ok`, `--panel`, `--pri`, `--pri-t`, `--r-md`, `--r-sm`, `--sans`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/CuentasCodex.svelte` | `--campo`, `--focus-line`, `--linea`, `--linea2`, `--mono`, `--ok`, `--panel`, `--rojo`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/DetalleObjetivo.svelte` | `--atn`, `--atnf`, `--bg`, `--estado`, `--f-base`, `--linea`, `--linea2`, `--mono`, `--ok`, `--panel`, `--r-sm`, `--rojo`, `--s2`, `--txt`, `--txt2` | Estado → PastillaEstado; tipo / stack → PastillaCategoria. |
| `src/lib/modulos/persistente/DetalleTecnico.svelte` | `--f-sec`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/DiagnosticoProveedores.svelte` | `--atn`, `--atnf`, `--bg`, `--linea`, `--linea2`, `--mono`, `--ok`, `--panel`, `--r-md`, `--sans`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/EvidenciaPortadaFase.svelte` | `--linea`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/EvidenciaVisibleFase.svelte` | `--campo`, `--linea`, `--r-sm` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/FasesPrevistas.svelte` | `--campo`, `--linea`, `--linea2`, `--panel`, `--r-md`, `--r-sm`, `--rojo`, `--rojof`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/FasesResumen.svelte` | `--atn`, `--atnf`, `--borde-vista`, `--campo`, `--estado`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--focus-line`, `--fondo-estado`, `--h-control`, `--hover-vista`, `--linea2`, `--panel`, `--pri-t`, `--r-control`, `--r-md`, `--r-sm`, `--r-tarjeta`, `--tarjeta-vidrio`, `--txt`, `--txt2` | Estado → PastillaEstado; tipo / stack → PastillaCategoria. |
| `src/lib/modulos/persistente/FiltrosObjetivos.svelte` | `--r-sm` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/InstalacionStack.svelte` | `--linea`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/LineaTiempoTraza.svelte` | `--alto-fila`, `--campo`, `--centro`, `--focus-line`, `--hover`, `--linea`, `--linea2`, `--metadatos`, `--nombre`, `--ok`, `--panel`, `--pri`, `--r-capsula`, `--rojo`, `--sans`, `--sel`, `--traza-cache`, `--traza-color`, `--traza-en-curso`, `--txt`, `--txt2` | Trabajo / tiempo real → Activo con punto; disponibilidad → neutro; fallos → Error; intervención → Atención. |
| `src/lib/modulos/persistente/ListaObjetivos.svelte` | `--atn`, `--borde-vista`, `--f-etiqueta`, `--f-sec`, `--r-sm`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/MemoriaSemantica.svelte` | `--atn`, `--atnf`, `--boton-pri`, `--linea`, `--linea2`, `--mono`, `--panel`, `--pri`, `--r-lg`, `--r-md`, `--r-sm`, `--sans`, `--sobre-boton-pri`, `--sombra-panel`, `--txt`, `--txt2`, `rgba(0, 0, 0, 0.45)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/ModalDivision.svelte` | `--atn`, `--atnf`, `--boton-pri`, `--linea`, `--linea2`, `--mono`, `--panel`, `--pri`, `--pri-t`, `--r-lg`, `--r-md`, `--r-sm`, `--sobre-boton-pri`, `--sombra-panel`, `--txt`, `--txt2`, `rgba(0, 0, 0, 0.45)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/ModalEventos.svelte` | `--atn`, `--atnf`, `--linea`, `--linea2`, `--panel`, `--r-md`, `--r-sm`, `--txt`, `--txt2`, `rgba(0, 0, 0, 0.35)`, `rgba(0, 0, 0, 0.65)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/PastillaAreaFase.svelte` | `#2f9e64`, `#3984da`, `#9560d5`, `--hover`, `--panel`, `--pri-t`, `--prif`, `--txt` | Categoría / agente → neutro, borde sin tinte. |
| `src/lib/modulos/persistente/ReauditarFase.svelte` | `--atn`, `--f-etiqueta`, `--f-sec`, `--rojo`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/RecomendacionesProyecto.svelte` | `--ambar`, `--campo`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--linea`, `--linea2`, `--mono`, `--ok`, `--panel`, `--r-capsula`, `--r-sm`, `--rojo`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/RegistroActividad.svelte` | `--f-sec`, `--linea`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/ReglaTraza.svelte` | `--focus-line`, `--linea2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/ReintentarFase.svelte` | `--f-sec`, `--rojo`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/SelectorCuentaAgente.svelte` | `--campo`, `--focus-line`, `--linea2`, `--rojo`, `--sans`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/SelectorCuentaFase.svelte` | `--campo`, `--linea2`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/SelectorRoles.svelte` | `--bg`, `--campo`, `--focus-line`, `--linea`, `--linea2`, `--mono`, `--panel`, `--pri-t`, `--rojo`, `--sans`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/SelectorStack.svelte` | `--campo`, `--f-etiqueta`, `--f-sec`, `--linea`, `--r-sm`, `--sel`, `--sombra-flotante`, `--tarjeta-elevada`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/StackProyecto.svelte` | `--ambar`, `--f-etiqueta`, `--f-sec`, `--linea`, `--panel`, `--r-sm`, `--rojo`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/TarjetaSecretos.svelte` | `--campo`, `--linea`, `--linea2`, `--r-control`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/persistente/TrabajoPersistente.svelte` | `--atn`, `--atnf`, `--linea`, `--r-md`, `--s1`, `--s2`, `--s3`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/propuesta/Propuesta.svelte` | `--atn`, `--f-base`, `--f-sec`, `--ok`, `--pri-t`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/ActividadFila.svelte` | `--f-sec`, `--mono`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/ArchivoDiff.svelte` | `--borde-vista`, `--campo`, `--f-sec`, `--focus-line`, `--linea`, `--linea2`, `--mono`, `--ok`, `--okf`, `--panel`, `--pri-t`, `--r-control`, `--r-md`, `--r-panel`, `--rojo`, `--rojof`, `--sans`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/DiffTarea.svelte` | `--borde-vista`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--lateral-vista`, `--ok`, `--r-sm`, `--rojo`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/EntregaPR.svelte` | `--campo`, `--f-sec`, `--linea`, `--linea2`, `--panel`, `--r-control`, `--r-panel`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/FasesPortada.svelte` | `--f-sec`, `--fase`, `--focus-line`, `--fondo`, `--linea`, `--ok`, `--txt`, `--txt2`, `--txt3` | Estado → PastillaEstado; tipo / stack → PastillaCategoria. |
| `src/lib/modulos/proyecto/Lista.svelte` | `--atn`, `--borde-superior-tarjeta`, `--f-base`, `--f-sec`, `--linea`, `--panel`, `--r-md`, `--segmento-fondo`, `--traza-en-curso`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/PreparacionProyecto.svelte` | `--linea`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/Proyecto.svelte` | `--borde-vista`, `--espacio-vista`, `--f-etiqueta`, `--r-dialogo`, `--sombra-menu`, `--txt2`, `rgb(0 0 0 / .35)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/TableroProyecto.svelte` | `--campo`, `--espacio-vista`, `--estado`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--fondo`, `--h-control`, `--hover`, `--hover-vista`, `--linea`, `--linea2`, `--mono`, `--r-control`, `--r-panel`, `--r-tarjeta`, `--sans`, `--tarjeta-vidrio`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/TiraFasesProyecto.svelte` | `--f-sec`, `--fase`, `--hover`, `--r-sm`, `--sel`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/cierre/AccionAbrirWeb.svelte` | `--rojo` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/cierre/ResumenCierre.svelte` | `--linea`, `--panel` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/proyecto/cierre/VisorRecorrido.svelte` | `--linea`, `--panel`, `--txt`, `--velo` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/quimera/Biblioteca.svelte` | `--campo`, `--f-base`, `--linea`, `--linea2`, `--r-control`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/reuniones/Reuniones.svelte` | `--f-sec`, `--linea`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/AccionInstalacionDetalle.svelte` | `--campo`, `--f-base`, `--f-sec`, `--linea`, `--ok`, `--okf`, `--pri-t`, `--r-sm`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/AccionReforzadaDetalle.svelte` | `--atn`, `--campo`, `--f-base`, `--f-sec`, `--linea`, `--ok`, `--okf`, `--pri-t`, `--r-sm`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/AvisoCopiaBiblioteca.svelte` | `--f-sec` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/BannerFuenteRankings.svelte` | `--f-etiqueta`, `--f-sec`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/CabeceraBiblioteca.svelte` | `--campo`, `--f-sec`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/CatalogoBiblioteca.svelte` | `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/DetalleElemento.svelte` | `--atn`, `--atnf`, `--campo`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--linea`, `--mono`, `--pri-t`, `--r-boton`, `--r-sm`, `--rojo`, `--rojof`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/DetalleEmpresa.svelte` | `--campo`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--linea`, `--mono`, `--ok`, `--okf`, `--r-sm`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/DetalleInstalado.svelte` | `--campo`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--linea`, `--mono`, `--ok`, `--r-sm`, `--rojo`, `--rojof`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/DetalleReforzado.svelte` | `--campo`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--linea`, `--mono`, `--ok`, `--r-sm`, `--rojo`, `--rojof`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/EmpresasBiblioteca.svelte` | `--f-vista`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/ExploradorGithub.svelte` | `--f-base`, `--f-etiqueta`, `--f-sec`, `--linea`, `--linea2`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/InstaladosBiblioteca.svelte` | `--f-base`, `--f-sec`, `--r-sm`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/ModalActivarReforzado.svelte` | `--campo`, `--f-base`, `--f-dialogo`, `--f-etiqueta`, `--f-sec`, `--linea`, `--linea2`, `--ok`, `--okf`, `--pri`, `--pri-t`, `--prif`, `--r-boton`, `--r-sm`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/ModalAprobacionInstalacion.svelte` | `--campo`, `--f-base`, `--f-dialogo`, `--f-etiqueta`, `--f-sec`, `--linea`, `--mono`, `--r-sm`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/ModalAprobacionReforzada.svelte` | `--campo`, `--f-base`, `--f-dialogo`, `--f-etiqueta`, `--f-sec`, `--linea`, `--linea2`, `--mono`, `--pri`, `--prif`, `--r-sm`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/MostrarBloqueadas.svelte` | `--f-sec` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/RankingsBiblioteca.svelte` | `--hover`, `--linea`, `--linea2`, `--panel`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/ReforzadosBiblioteca.svelte` | `--campo`, `--f-base`, `--f-sec`, `--linea`, `--pri-t`, `--r-sm`, `--rojo`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/ResumenAnalisisReforzado.svelte` | `--atn`, `--campo`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--linea`, `--mono`, `--panel`, `--r-sm`, `--rojo`, `--rojof`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/SkillsLocalesBiblioteca.svelte` | `--f-sec`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/TarjetaCatalogo.svelte` | `--atn`, `--atnf`, `--campo`, `--f-etiqueta`, `--f-sec`, `--linea`, `--linea2`, `--ok`, `--pri`, `--pri-t`, `--prif`, `--r-sm`, `--rojo`, `--sel`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/TarjetaEmpresa.svelte` | `--campo`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--linea`, `--mono`, `--ok`, `--okf`, `--r-boton`, `--r-sm`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/UsoAgentesBiblioteca.svelte` | `--atn`, `--campo`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--linea`, `--pri`, `--pri-t`, `--r-boton`, `--r-sm`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/skills/biblioteca.css` | `--atn`, `--atnf`, `--bg`, `--campo`, `--f-etiqueta`, `--f-sec`, `--focus-line`, `--hover`, `--linea`, `--linea2`, `--ok`, `--okf`, `--panel`, `--pri`, `--pri-t`, `--prif`, `--r-boton`, `--r-control`, `--r-dialogo`, `--r-md`, `--r-sm`, `--rojo`, `--rojof`, `--sombra-panel`, `--titulo`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/tablero/Tablero.svelte` | `--atn`, `--atnf`, `--campo`, `--f-base`, `--f-sec`, `--fases`, `--focus-line`, `--hover`, `--linea`, `--linea2`, `--ok`, `--okf`, `--panel`, `--pri-t`, `--prif`, `--r-control`, `--r-panel`, `--rojo`, `--rojof`, `--sel`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/terminal/TerminalPanel.svelte` | `--borde-superior-tarjeta`, `--campo`, `--f-sec`, `--f-vista`, `--linea`, `--linea2`, `--r-md`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/terminal/TerminalSesion.svelte` | `--f-base`, `--focus-line`, `--linea`, `--ok`, `--panel`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/BandejaAvisos.svelte` | `--atn`, `--atnf`, `--linea`, `--panel`, `--pri-t`, `--sel`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/BannerAviso.svelte` | `--boton-pri`, `--campo`, `--hover`, `--linea2`, `--mono`, `--panel`, `--pri-t`, `--sobre-boton-pri`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/CajaInstruccion.svelte` | `--atn`, `--atnf`, `--boton-pri`, `--linea`, `--linea2`, `--panel`, `--pri-t`, `--sel`, `--sobre-boton-pri`, `--sobre-error`, `--t-peligro`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/DetalleTrabajo.svelte` | `--atn`, `--boton-pri`, `--estado`, `--hover`, `--linea`, `--linea2`, `--mono`, `--panel`, `--pri`, `--pri-t`, `--sel`, `--sobre-boton-pri`, `--t-punt`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/HojaNuevoTrabajo.svelte` | `--atn`, `--atnf`, `--linea`, `--linea2`, `--panel`, `--pri-t`, `--sel`, `--sombra-panel`, `--txt`, `--txt2`, `--txt3`, `rgba(0, 0, 0, 0.45)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/InicioFde.svelte` | `--error`, `--f-sec`, `--hover`, `--linea`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/LoginFdeEscritorio.svelte` | `--boton-pri`, `--linea`, `--rojo`, `--sobre-boton-pri`, `--sobre-pri`, `--superficie`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/PerfilFde.svelte` | `--linea`, `--panel` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/PrivacidadFde.svelte` | `--pri-t`, `--sel`, `--t-peligro`, `--t-peligro-bg` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/SelectorPlantilla.svelte` | `--atn`, `--atnf`, `--linea`, `--linea2`, `--mono`, `--panel`, `--pri-t`, `--r-sm`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/TableroTrabajos.svelte` | `--campo`, `--estado`, `--f-sec`, `--linea`, `--linea2`, `--panel`, `--r-control`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/Trabajos.svelte` | `#99ad75`, `--linea`, `--ok`, `--r-control`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/VincularQr.svelte` | `#121315`, `#ffffff`, `--atn`, `--atnf`, `--h-accion-tarjeta`, `--h-control`, `--linea`, `--linea2`, `--ok`, `--panel`, `--pri-t`, `--r-tarjeta`, `--t-peligro`, `--t-peligro-bg`, `--t-punt`, `--tarjeta-vidrio`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/trabajos/trabajos.css` | `--atn`, `--atnf`, `--h-accion-tarjeta`, `--hover`, `--linea`, `--linea2`, `--ok`, `--panel`, `--pri`, `--pri-t`, `--sel`, `--sobre-pri`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/modulos/transcripciones/Conversacion.svelte` | `--atn`, `--campo`, `--f-sec`, `--linea`, `--okf`, `--panel`, `--pri-t`, `--r-panel`, `--sel`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/servicios/tauri/mapeo.ts` | `--pri` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/Actividad.svelte` | `--f-sec`, `--linea`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/AjustesIntegrados.svelte` | `--centro`, `--lado`, `--lado-translucido`, `--linea`, `--pri-t`, `--rojo`, `--sel`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/Concentracion.svelte` | `--f-sec`, `--linea`, `--mono`, `--ok`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/IconoEstado.svelte` | `--atn`, `--ok`, `--rojo`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/InspectorComun.svelte` | `--linea`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/ListaFuentes.svelte` | `--atn`, `--campo`, `--hover`, `--lado`, `--lado-translucido`, `--linea`, `--pri-t`, `--r-control`, `--sans`, `--sel`, `--txt2`, `--txt3` | Trabajo / tiempo real → Activo con punto; disponibilidad → neutro; fallos → Error; intervención → Atención. |
| `src/lib/shell/MenuTarea.svelte` | `--f-sec`, `--hover`, `--linea`, `--linea2`, `--panel`, `--r-control`, `--r-panel`, `--rojo`, `--sombra-flotante`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/Paleta.svelte` | `--f-sec`, `--linea`, `--linea2`, `--panel`, `--pri`, `--pri-t`, `--sans`, `--sel`, `--shadow-raised`, `--txt`, `--txt2`, `--txt3`, `--velo-escritorio` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/PanelRapido.svelte` | `--hover`, `--linea`, `--panel`, `--sel`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/Principal.svelte` | `--ancho-inspector`, `--atn`, `--centro`, `--f-sec`, `--hover`, `--lado`, `--lado-translucido`, `--linea`, `--ok`, `--panel`, `--r-control`, `--rojo`, `--sel`, `--sombra-flotante`, `--txt`, `--txt2`, `--txt3` | Trabajo / tiempo real → Activo con punto; disponibilidad → neutro; fallos → Error; intervención → Atención. |
| `src/lib/shell/Recorrido.svelte` | `--f-base`, `--linea2`, `--panel`, `--pri`, `--resalte`, `--txt`, `--txt2`, `--txt3`, `rgba(0, 0, 0, .58)`, `rgba(0, 0, 0, .6)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/shell/TarjetaAprobacion.svelte` | `--borde-vista`, `--f-sec`, `--lateral-vista`, `--rojo`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/AcordeonLateral.svelte` | `--linea`, `--panel`, `--shadow-raised`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/Actualizacion.svelte` | `--atn`, `--boton-pri`, `--linea2`, `--mono`, `--ok`, `--panel-2`, `--pri`, `--pri-t`, `--rojo`, `--rojof`, `--sobre-boton-pri`, `--txt2`, `rgba(0, 0, 0, 0.04)`, `rgba(0, 0, 0, 0.08)`, `rgba(0, 0, 0, 0.15)` | Aviso de versión → Información; acción → Acento; fallo → Error. |
| `src/lib/ui/AnilloPuntuacion.svelte` | `--linea2`, `--pri`, `--pri-t`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/ArchivosCambiados.svelte` | `--atn`, `--atnf`, `--bg`, `--f-base`, `--f-sec`, `--hover`, `--linea`, `--linea2`, `--mono`, `--ok`, `--okf`, `--pri`, `--pri-t`, `--prif`, `--r-panel`, `--rojo`, `--rojof`, `--sel`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/BarraAcciones.svelte` | `--s2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/BarraHerramientas.svelte` | `--f-sec`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/BarraLateral.svelte` | `#0006`, `--atn`, `--escala-texto`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--hover`, `--inicio-fila-lateral`, `--lado`, `--linea`, `--sel`, `--shadow-raised`, `--sidebar-activo`, `--sidebar-activo-texto`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/BarraPestanas.svelte` | `--atn`, `--escala-texto`, `--linea`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/BarraUso.svelte` | `--linea2`, `--ok`, `--r-capsula` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/CampoSugerencia.svelte` | `--campo`, `--focus-line`, `--linea2`, `--max-alto`, `--mono`, `--panel`, `--r-control`, `--sans`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/CargaEscritorio.svelte` | `--carga-brillo`, `--panel-2`, `--r-control` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/Confirmacion.svelte` | `--ok` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/DiagramaAgentes.svelte` | `--borde-centro`, `--boton-pri`, `--linea2`, `--nodo-fondo`, `--pri`, `--sans`, `--sobre-boton-pri`, `--sobre-pri`, `--trazo` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/DiffPrompt.svelte` | `--bg`, `--campo`, `--f-base`, `--f-sec`, `--linea`, `--linea2`, `--ok`, `--okf`, `--panel-2`, `--rojo`, `--rojof`, `--txt`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/EstadoVacio.svelte` | `--f-base`, `--linea`, `--panel`, `--r-md`, `--rojo`, `--s1`, `--s2`, `--s3`, `--s5`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/EtiquetaAgenteTraza.svelte` | `--f-etiqueta`, `--r-capsula`, `--sans`, `--txt2` | Categoría / agente → neutro, borde sin tinte. |
| `src/lib/ui/Grabador.svelte` | `--boton-pri`, `--mono`, `--pri`, `--pri-t`, `--sobre-boton-pri`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/GrupoFilas.svelte` | `--f-etiqueta`, `--hover`, `--r-sm`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/HazBorde.svelte` | `#000`, `#ffad98`, `--arco`, `--atn`, `--color`, `--grosor`, `--haz-coral`, `--haz-luz`, `--luz` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/IconoIa.svelte` | `#4285f4`, `#d97757` | Categoría / agente → neutro, borde sin tinte. |
| `src/lib/ui/NombreMarca.svelte` | `#b83228`, `--sans`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/Ondas.svelte` | `--pri` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/PortadaApp.svelte` | `--atn`, `--atnf`, `--espacio-vista`, `--f-etiqueta`, `--f-sec`, `--f-vista`, `--h-accion-tarjeta`, `--hover`, `--linea`, `--mono`, `--progreso-tinta`, `--r-tarjeta`, `--rojo`, `--rojof`, `--senal`, `--sombra-tarjeta`, `--tarjeta-vidrio`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/ProgresoProyecto.svelte` | `--avance`, `--panel-2`, `--progreso-tinta`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/PuntoAgente.svelte` | `--atn`, `--ok`, `--txt3` | Trabajo / tiempo real → Activo con punto; disponibilidad → neutro; fallos → Error; intervención → Atención. |
| `src/lib/ui/TrazaAgente.svelte` | `--boton-pri`, `--cursor`, `--f-micro`, `--f-sec`, `--fila`, `--focus-line`, `--hover`, `--linea`, `--linea2`, `--mono`, `--nivel`, `--nombre`, `--panel`, `--pri`, `--pri-t`, `--r-capsula`, `--r-control`, `--resultado`, `--rojo`, `--sobre-boton-pri`, `--txt`, `--txt2`, `--txt3` | Trabajo / tiempo real → Activo con punto; disponibilidad → neutro; fallos → Error; intervención → Atención. |
| `src/lib/ui/accesibilidad.css` | `#005aa8`, `#136439`, `#663399`, `#75e0b0`, `#7d3e8e`, `#8a3c00`, `#8ac7ff`, `#b42345`, `#d9b5ff`, `#efb5e9`, `#ff9fb3`, `#ffc18a`, `--escala-texto`, `--hover`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/base.css` | `--atn`, `--atnf`, `--boton-pri`, `--boton-pri-hover`, `--campo`, `--control-suave`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--focus-line`, `--h-control`, `--h-control-g`, `--h-fila`, `--hover`, `--linea`, `--linea2`, `--mono`, `--ok`, `--okf`, `--panel`, `--panel-2`, `--pri-t`, `--r-boton`, `--r-control`, `--r-lg`, `--r-sm`, `--rojo`, `--rojof`, `--sans`, `--secundario-hover`, `--sel`, `--sobre-boton-pri`, `--sobre-pri`, `--sobre-secundario`, `--sombra-panel`, `--sombra-tarjeta`, `--txt`, `--txt2`, `--txt3`, `--vidrio-pri-borde`, `--vidrio-pri-borde-hover`, `--vidrio-pri-fondo`, `--vidrio-pri-hover`, `--vidrio-pri-icono`, `--vidrio-pri-sombra`, `--vidrio-pri-texto`, `rgba(0, 0, 0, 0.5)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/botones/BotonNuevo.svelte` | `--campo`, `--f-sec`, `--focus-line`, `--hover`, `--linea2`, `--r-control`, `--rojo`, `--sans`, `--txt`, `--vidrio-pri-borde`, `--vidrio-pri-borde-hover`, `--vidrio-pri-fondo`, `--vidrio-pri-hover`, `--vidrio-pri-icono`, `--vidrio-pri-sombra`, `--vidrio-pri-texto` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/glass.css` | `--centro` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/movimiento/medidorCuadros.ts` | `--linea`, `--mono`, `--panel`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/movimiento/segmentado.ts` | `--linea`, `--linea2`, `--segmento-activo`, `--sel`, `--sidebar-activo` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/movimiento/vista.svelte.ts` | `--centro` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/notificaciones/CentroNotificaciones.svelte` | `--atn`, `--f-sec`, `--focus-line`, `--hover`, `--linea2`, `--ok`, `--panel`, `--rojo`, `--sombra-flotante`, `--traza-en-curso`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/orbe/Orbe.svelte` | `--tamano-orbe` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/pagina/ComoFunciona.svelte` | `--f-sec`, `--linea`, `--panel`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/pagina/Tarjeta.svelte` | `--borde-superior-tarjeta`, `--f-base`, `--linea`, `--panel` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/pagina/TarjetaEstado.svelte` | `--campo`, `--f-base`, `--f-sec`, `--linea2`, `--ok`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/pagina/TarjetaMetrica.svelte` | `--f-etiqueta`, `--f-sec`, `--linea`, `--panel`, `--titulo`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/paginaPanel.css` | `--focus-line`, `--panel`, `--pri`, `--pri-t`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/panelEscritorio.css` | `--centro`, `--espacio-inspector`, `--espacio-vista`, `--f-base`, `--f-etiqueta`, `--f-sec`, `--f-vista`, `--focus-line`, `--h-cabecera`, `--hover`, `--lateral-vidrio`, `--linea`, `--mono`, `--r-control`, `--r-tarjeta`, `--rojo`, `--sidebar-activo`, `--sidebar-activo-texto`, `--sombra-tarjeta`, `--tarjeta-vidrio`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/vistaEscritorio.css` | `--borde-superior-tarjeta`, `--borde-vista`, `--centro`, `--f-etiqueta`, `--f-sec`, `--f-vista`, `--focus-line`, `--hover`, `--hover-vista`, `--lateral-vidrio`, `--linea`, `--linea2`, `--panel`, `--pri`, `--pri-t`, `--r-boton`, `--r-panel`, `--r-sm`, `--segmento-activo`, `--segmento-fondo`, `--sel`, `--sidebar-activo`, `--sidebar-activo-texto`, `--sombra-flotante`, `--superficie-vista`, `--tarjeta-elevada`, `--txt`, `--txt2`, `--vidrio-pri-borde`, `--vidrio-pri-borde-hover`, `--vidrio-pri-fondo`, `--vidrio-pri-hover`, `--vidrio-pri-icono`, `--vidrio-pri-sombra`, `--vidrio-pri-texto` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/voz/CajaDictado.svelte` | `--f-etiqueta`, `--f-sec`, `--hover`, `--linea`, `--linea2`, `--panel`, `--panel-2`, `--pri`, `--rojo`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/lib/ui/voz/ControlDictado.svelte` | `--atn`, `--f-sec`, `--hover`, `--linea2`, `--mono`, `--panel`, `--pri`, `--rojo`, `--txt`, `--txt2`, `rgb(0 0 0 / .2)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/AppMovil.svelte` | `#fff`, `--atn`, `--atnf`, `--bg`, `--panel`, `--panel-2`, `--pri`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/componentes/BannerAvisoReal.svelte` | `--mono`, `--pri`, `--secundario`, `--sobre-pri`, `--sobre-secundario`, `--sombra-panel` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/componentes/BarraInferior.svelte` | `#fff`, `--bg`, `--hover`, `--linea`, `--mono`, `--panel-2`, `--pri`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/empresario/AppEmpresario.svelte` | `--atn`, `--atnf` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/empresario/ContarProblema.svelte` | `--atn`, `--atnf`, `--linea`, `--linea2`, `--panel-2`, `--pri`, `--pri-t`, `--prif`, `--rojo`, `--rojof`, `--sobre-error`, `--sobre-pri`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/empresario/InicioEmpresario.svelte` | `--atn`, `--mono`, `--pri-t`, `--prif`, `--sobre-aviso` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/empresario/MiTrabajoEmpresario.svelte` | `--atn`, `--atnf`, `--linea`, `--linea2`, `--panel`, `--panel-2`, `--pri`, `--pri-t`, `--prif`, `--sobre-pri`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/empresario/YoEmpresario.svelte` | `--pri-t`, `--prif`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/fde/AppFdeMovil.svelte` | `--atn`, `--atnf`, `--linea`, `--panel`, `--panel-2`, `--pri`, `--sobre-pri`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/fde/AvisosFdeMovil.svelte` | `--atn`, `--atnf`, `--linea`, `--panel-2`, `--pri`, `--pri-t`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/fde/DetalleFdeMovil.svelte` | `--atn`, `--atnf`, `--linea`, `--linea2`, `--panel`, `--panel-2`, `--pri`, `--pri-t`, `--prif`, `--rojo`, `--sobre-error`, `--sobre-pri`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/fde/HojaNuevoFde.svelte` | `--atn`, `--linea2`, `--movil-alto-visible`, `--movil-teclado-inset`, `--panel`, `--panel-2`, `--sombra-panel`, `--txt`, `--txt2`, `--txt3`, `rgba(0, 0, 0, 0.45)` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/fde/InicioFdeMovil.svelte` | `#fff`, `--atn`, `--atnf`, `--bg`, `--linea`, `--linea2`, `--mono`, `--panel-2`, `--pri`, `--pri-t`, `--prif`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/fde/TrabajosFdeMovil.svelte` | `#080808`, `--atn`, `--bg`, `--linea`, `--linea2`, `--panel`, `--panel-2`, `--pri`, `--pri-t`, `--prif`, `--sel`, `--sobre-pri`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/fde/YoFdeMovil.svelte` | `--linea`, `--panel-2`, `--pri`, `--rojo`, `--rojof`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/movil.css` | `#080808`, `#090909`, `#090A0B`, `#101010`, `#17191B`, `#181818`, `#202529`, `#242424`, `#262A2E`, `#321412`, `#363C42`, `#454545`, `#515A62`, `#596168`, `#9BA3AA`, `#C4CBD2`, `#C51E17`, `#CBD2D8`, `#D9231B`, `#DDE1E4`, `#E2E5E8`, `#F12D24`, `#F1F1EF`, `#F5F1E8`, `#FFE2DF`, `#FFFFFF`, `--bg`, `--focus-line`, `--hover`, `--linea2`, `--ok`, `--panel`, `--panel-2`, `--pri`, `--pri-t`, `--rojof`, `--sobre-pri`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/vistas/EscanearQrMovil.svelte` | `--atn`, `--atnf`, `--linea2`, `--mono`, `--panel`, `--pri`, `--pri-t`, `--txt` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/vistas/FaltaSupabase.svelte` | `--linea2`, `--mono`, `--panel-2`, `--txt`, `--txt2` | Superficies y texto base: conservar; estados: familia correspondiente. |
| `src/movil/vistas/IngresoMovil.svelte` | `--atn`, `--atnf`, `--linea2`, `--panel`, `--pri-t`, `--prif`, `--txt`, `--txt2`, `--txt3` | Superficies y texto base: conservar; estados: familia correspondiente. |

## Excepciones de contenido

El color de un trazo del editor de capturas es contenido exportado (entrada de tipo color), no estado de la app. Su valor inicial vive en los tokens. QR, máscara y damero conservan blanco y negro técnicos mediante tokens, independientemente del tema. No hay excepciones para colores literales en componentes.

## Implementación y decisiones

Se amplía `src/lib/ui/estadoColorModelo.ts` (encargo 73), sin crear un segundo mapa. `familiaDeEstado` normaliza claves, camelCase y etiquetas humanas, incluidas las etiquetas del contrato con aclaraciones entre paréntesis. Los estados desconocidos son neutros. Cada familia tiene un token exclusivo; también se comprueban valores efectivos diferentes en ambos temas.

`PastillaEstado` y `PastillaCategoria` comparten una única geometría de 24 px y peso 600. Las categorías heredadas `.pil` conservan esa misma geometría sin tinte. Los estados neutros usan `--txt2` para alcanzar AA incluso sobre `--panel-2`; se conserva `--txt3` para los metadatos base. Los estados que necesitan revisión (bloqueada, parcial, cuota y aprobación) son atención; un fallo registrado es error.

Los blancos y negros técnicos de QR, máscaras, velos y sombras se trasladaron literalmente a tokens de `app.css`. `tokensContenido.ts` contiene únicamente valores iniciales de contenido editable/exportado, con la justificación indicada arriba. No hay excepciones de hex/rgb en los `.svelte`. Los cambios de un diff se indican con signos y texto neutro: una eliminación no es un error, ni una adición una prueba pasada. Caché, proveedores, rankings, disponibilidad y cantidades son neutros.

El punto compartido usa el motor existente y está documentado en el catálogo. Permanece visible sin animar con movimiento reducido; no se añaden fondos glass ni filtros. El inventario de declaraciones de superficies y textos base del commit 73 se fija en `superficies73.fixture.json` y se compara exactamente. Las pruebas existentes se conservan: se actualizan las expectativas de descartada (neutro legible) y bloqueo sin fallo (atención).

## Verificación final

| Comprobación | Base 73 | Resultado 74 |
| --- | --- | --- |
| `bun test` | 1189 pass, 0 fail; 259 archivos | **1196 pass, 0 fail; 260 archivos** |
| `bun run check` | Sin cambios preexistentes | **0 errores, 0 avisos** |
| `bun scripts/lineas.ts` | Límite 950 | **1298 archivos; máximo 939; ninguno excedido** |
| `bun run build` | — | **Correcto**, advertencias de importación dinámica preexistentes |
| Contraste real de tokens | — | **AA en ambos temas**, siete familias con valores distintos |
| Literales hex/rgb en Svelte | — | **0**, sin excepciones |
| Superficies, bordes y textos base | Commit 73 | **Declaraciones idénticas**, fixture de regresión |

Las siete pruebas nuevas comprueban contratos y etiquetas, alias, exclusividad de tokens, literales, contraste de los dos temas, integración de componentes y conservación de superficies. No se eliminó ninguna prueba. El detector de diseño solo señala la fuente Inter existente (`app.css:41`), conservada por estar fuera de este encargo.

Se agregaron dos pruebas Playwright (tema claro y oscuro) de geometría, categorías sin tinte y movimiento reducido. **La comprobación visual renderizada queda pendiente**: los intentos de Vite devolvieron puerto ocupado en 5198, 5199 y 53174; el Chromium esperado por Playwright no está instalado y Chrome local abortó con `SIGABRT` / `EPERM` al intentar el ensayo compilado. El harness sí compila. No se descargaron navegadores ni se cerró la aplicación. Para repetir en un entorno con navegador habilitado: `bun --bun node_modules/@playwright/test/cli.js test --config playwright.design.config.ts tests/design/color.pw.ts tests/design/portada.pw.ts`.

- [x] Regla e inventario escritos antes de aplicar cambios.
- [x] Activo, éxito, atención y error usan familias diferentes.
- [x] Categorías neutras y «En vivo» con texto neutro y punto.
- [x] Componentes sin colores literales.
- [x] Conteos no bajan, comprobación estática y límite de líneas correctos.
- [ ] Revisión visual renderizada en escritorio (limitación del entorno detallada arriba).

## Archivos modificados

Lista exacta de archivos del encargo (incluye documentación, fixtures y pruebas); sin commit ni push.

- `docs/catalogo-movimiento.md`
- `docs/paleta-rediseno.md`
- `docs/patron-color.md`
- `src/app.css`
- `src/lib/modulos/ajustes/Accesibilidad.svelte`
- `src/lib/modulos/ajustes/CuotaAgente.svelte`
- `src/lib/modulos/ajustes/RegistroAgentes.svelte`
- `src/lib/modulos/apps/InspectorApp.svelte`
- `src/lib/modulos/apps/ListaApps.svelte`
- `src/lib/modulos/asistente/Panda.svelte`
- `src/lib/modulos/automatizaciones/ListaAutomatizaciones.svelte`
- `src/lib/modulos/cuotas/CuotaCuenta.svelte`
- `src/lib/modulos/cuotas/PanelCuotas.svelte`
- `src/lib/modulos/design/BrowserStart.svelte`
- `src/lib/modulos/design/CaptureView.svelte`
- `src/lib/modulos/design/LodgePreview.svelte`
- `src/lib/modulos/design/ScreenshotEditor.svelte`
- `src/lib/modulos/design/EditorElemento.svelte`
- `src/lib/modulos/design/visualStyles.ts`
- `src/lib/modulos/escucha/escucha.css`
- `src/lib/modulos/hoy/Hoy.svelte`
- `src/lib/modulos/hoy/RecursosHoy.svelte`
- `src/lib/modulos/importacion/BarraClonado.svelte`
- `src/lib/modulos/importacion/InformeImportacion.svelte`
- `src/lib/modulos/integraciones/HerramientasDesarrollo.svelte`
- `src/lib/modulos/integraciones/ServiciosIngenieria.svelte`
- `src/lib/modulos/internet/ProyectoNavegador.svelte`
- `src/lib/modulos/lienzo/Lienzo.svelte`
- `src/lib/modulos/lienzo/TrazaAgente.svelte`
- `src/lib/modulos/persistente/CuentasCodex.svelte`
- `src/lib/modulos/persistente/DetalleObjetivo.svelte`
- `src/lib/modulos/persistente/DiagnosticoProveedores.svelte`
- `src/lib/modulos/persistente/FasesResumen.svelte`
- `src/lib/modulos/persistente/LineaTiempoTraza.svelte`
- `src/lib/modulos/persistente/MemoriaSemantica.svelte`
- `src/lib/modulos/persistente/ModalDivision.svelte`
- `src/lib/modulos/persistente/ModalEventos.svelte`
- `src/lib/modulos/persistente/PastillaAreaFase.svelte`
- `src/lib/modulos/persistente/RecomendacionesProyecto.svelte`
- `src/lib/modulos/persistente/StackProyecto.svelte`
- `src/lib/modulos/propuesta/Propuesta.svelte`
- `src/lib/modulos/proyecto/ArchivoDiff.svelte`
- `src/lib/modulos/proyecto/DiffTarea.svelte`
- `src/lib/modulos/proyecto/FasesPortada.svelte`
- `src/lib/modulos/proyecto/Lista.svelte`
- `src/lib/modulos/proyecto/Proyecto.svelte`
- `src/lib/modulos/proyecto/TableroProyecto.svelte`
- `src/lib/modulos/skills/DetalleElemento.svelte`
- `src/lib/modulos/skills/DetalleEmpresa.svelte`
- `src/lib/modulos/skills/DetalleInstalado.svelte`
- `src/lib/modulos/skills/DetalleReforzado.svelte`
- `src/lib/modulos/skills/EmpresasBiblioteca.svelte`
- `src/lib/modulos/skills/InstaladosBiblioteca.svelte`
- `src/lib/modulos/skills/ModalActivarReforzado.svelte`
- `src/lib/modulos/skills/ModalAprobacionInstalacion.svelte`
- `src/lib/modulos/skills/ModalAprobacionReforzada.svelte`
- `src/lib/modulos/skills/ReforzadosBiblioteca.svelte`
- `src/lib/modulos/skills/TarjetaCatalogo.svelte`
- `src/lib/modulos/skills/TarjetaEmpresa.svelte`
- `src/lib/modulos/skills/UsoAgentesBiblioteca.svelte`
- `src/lib/modulos/tablero/Tablero.svelte`
- `src/lib/modulos/terminal/TerminalSesion.svelte`
- `src/lib/modulos/trabajos/BandejaAvisos.svelte`
- `src/lib/modulos/trabajos/BannerAviso.svelte`
- `src/lib/modulos/trabajos/DetalleTrabajo.svelte`
- `src/lib/modulos/trabajos/HojaNuevoTrabajo.svelte`
- `src/lib/modulos/trabajos/Trabajos.svelte`
- `src/lib/modulos/trabajos/VincularQr.svelte`
- `src/lib/shell/Concentracion.svelte`
- `src/lib/shell/IconoEstado.svelte`
- `src/lib/shell/ListaFuentes.svelte`
- `src/lib/shell/Principal.svelte`
- `src/lib/shell/Recorrido.svelte`
- `src/lib/ui/Actualizacion.svelte`
- `src/lib/ui/AnilloPuntuacion.svelte`
- `src/lib/ui/ArchivosCambiados.svelte`
- `src/lib/ui/BarraLateral.svelte`
- `src/lib/ui/BarraUso.svelte`
- `src/lib/ui/DiagramaAgentes.svelte`
- `src/lib/ui/DiffPrompt.svelte`
- `src/lib/ui/HazBorde.svelte`
- `src/lib/ui/IconoIa.svelte`
- `src/lib/ui/NombreMarca.svelte`
- `src/lib/ui/Ondas.svelte`
- `src/lib/ui/PastillaCategoria.svelte`
- `src/lib/ui/PastillaEstado.svelte`
- `src/lib/ui/PuntoAgente.svelte`
- `src/lib/ui/TrazaAgente.svelte`
- `src/lib/ui/base.css`
- `src/lib/ui/estadoColorModelo.test.ts`
- `src/lib/ui/estadoColorModelo.ts`
- `src/lib/ui/hazBordeModelo.test.ts`
- `src/lib/ui/hazBordeModelo.ts`
- `src/lib/ui/notificaciones/CentroNotificaciones.svelte`
- `src/lib/ui/pagina/TarjetaEstado.svelte`
- `src/lib/ui/patronColor.test.ts`
- `src/lib/ui/superficies73.fixture.json`
- `src/lib/ui/tokensContenido.ts`
- `src/lib/ui/voz/ControlDictado.svelte`
- `src/movil/AppMovil.svelte`
- `src/movil/componentes/BarraInferior.svelte`
- `src/movil/fde/HojaNuevoFde.svelte`
- `src/movil/fde/InicioFdeMovil.svelte`
- `src/movil/fde/TrabajosFdeMovil.svelte`
- `src/movil/movil.css`
- `tests/design/ColorHarness.svelte`
- `tests/design/color.html`
- `tests/design/color.pw.ts`
