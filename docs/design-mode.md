# Design Mode conectado a Lodge

Rama de implementación: `feat/design-mode-lodge`, basada en `experimentos/servo-lodge` (`7c7b332`). Esta entrega es una primera integración funcional del motor estático; no completa todavía la especificación de Design Mode.

## Arquitectura implementada

- `navegador/design-mode`: biblioteca Rust independiente de Tauri. Inspecciona el `Document`, los estilos y las cajas reales de `browser-core`. Serializa contratos tipados, almacena anotaciones en SQLite y localiza coincidencias candidatas en archivos fuente.
- `prototipo/src-tauri/src/design.rs`: comando `design_mode`, con sesiones por proyecto, navegación cancelable, rechazo de respuestas obsoletas y eventos `browser:navigated`. Usa directamente `load_static_page` de Lodge; no crea un navegador paralelo ni utiliza iframes.
- `prototipo/src/lib/modulos/design`: pantalla Svelte accesible desde DEVSEC → Design Mode. Representa las instrucciones de pintura de Lodge mediante SVG, permite seleccionar elementos, consultar HTML saneado y estilos computados, seleccionar el padre, localizar candidatos y crear/editar/eliminar anotaciones persistentes. Permite volver a un elemento por selector tras navegar.
- El texto inline de Lodge conserva ahora la identidad de su nodo y su estilo en cada fragmento pintado. Fragmentos contiguos permanecen en la misma línea; esto permite seleccionar elementos inline sin atribuir toda la línea al contenedor.
- `Enviar al agente` utiliza `servicioChatCastor`, conserva la relación anotación/elemento/instrucción en JSON y añade la respuesta y el plan al chat existente. Requiere configurar en ese chat el commit, los archivos de código/pruebas y el comando de pruebas. No ejecuta automáticamente misiones ni borra anotaciones al fallar.

## Uso

1. Instalar con `bun install --frozen-lockfile` en `prototipo` y arrancar Castor con `bun run tauri dev` en una plataforma con requisitos Tauri.
2. Abrir DEVSEC → Design Mode. Seleccionar un proyecto de Castor e indicar su repositorio Git local.
3. Abrir el proyecto y cargar la URL de su servidor local. El servidor debe estar iniciado por el desarrollador.
4. Activar Design Mode, seleccionar con el ratón o con la lista de elementos y escribir una instrucción.
5. Crear anotaciones. Se conservan en `app_data_dir/design-mode/annotations.sqlite`.
6. Configurar el contexto de código/pruebas en el chat del proyecto. Enviar las anotaciones al agente para preparar el plan y revisarlo desde el chat.

La captura exportable es un SVG de la vista estática de Lodge, sin el resaltado. No es una captura de Servo ni de Chromium.

## Seguridad y límites

Las páginas no se ejecutan en un WebView con permisos de Castor. El puente solo acepta la ventana principal. La política de red permite únicamente localhost/loopback y se aplica a documentos, redirecciones y subrecursos a través del cliente existente. No se acepta autenticación dentro de la URL. No se recopilan valores de input, textarea, contenteditable, script o style; el HTML se reconstruye con una lista acotada de atributos. La búsqueda no sigue symlinks ni lee `.env`, binarios, dependencias o compilados. Las coincidencias son candidatos explícitos, no ubicaciones garantizadas.

Cada anotación se vincula al proyecto y a la generación de navegación. Rust recupera el elemento de su sesión, sin confiar en HTML enviado desde Svelte. Los comentarios vacíos o mayores de 8 KB son rechazados. La cancelación invalida respuestas tardías. Las anotaciones de otro proyecto no pueden modificarse mediante su identificador.

## Validación local

- Bun: 171 pruebas pasan (incluye hit testing y contrato de contexto).
- Svelte: 0 errores y 0 advertencias.
- Compilación Vite: pasa.
- Rust `cargo test -p castor-browser-core -p castor-design-mode`: pasa; las pruebas nuevas incluyen navegación HTTP real a un servidor local y cubren inspección real, eliminación de campos privados, serialización, reinicio SQLite, aislamiento entre proyectos y symlinks fuera del repositorio. Las pruebas preexistentes ignoradas siguen ignoradas.
- Fiber: 137 pruebas pasan tras corregir el import `std::fs` usado exclusivamente en Linux.
- `cargo check --tests` de Tauri: bloqueado en esta máquina por ausencia de `gio-2.0`/GTK/WebKit y falta de permisos para instalar paquetes del sistema. El nuevo workflow comprueba el puente en Windows. Su resultado remoto debe revisarse antes de afirmar compilación de escritorio verificada.

No se ejecutaron misiones con proveedores reales ni se validó visualmente la aplicación Tauri en esta máquina.

## Trabajo pendiente de la especificación

- Integrar inspección y captura con el prototipo Servo real, que actualmente abre una ventana separada y no expone CDP. El motor estático de Lodge no ejecuta las aplicaciones Svelte/React/Vue completas; no se debe confundir el SVG con un motor web completo.
- Modo de interacción normal con formularios/enlaces, pestañas completas y gestor de servidores de desarrollo.
- Inspector CSS completo, procedencia de reglas, source maps, estilos inline/heredados y localización específica por framework.
- Editor gráfico sobre capturas, capturas de elementos y almacenamiento de originales y trazos por separado.
- Seguimiento persistente del envío y progreso de agentes, edición real verificada de archivos, HMR observado, pruebas y verificación visual automática tras editar.
- Comparación antes/después con dimensiones y navegación equivalentes; historial dedicado de operaciones y reversión protegida frente a cambios independientes.
- Pruebas de interfaz con Tauri y prueba integral con el navegador/los proveedores reales en una plataforma compatible.

El flujo actual prepara contexto real y planes en la infraestructura existente. No afirma que un clic en «Enviar al agente» haya modificado ni verificado los archivos del proyecto.
