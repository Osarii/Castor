# P04 parcial — Lodge, vista básica experimental

Fecha: 20-11-2026. Rama local `navegador/fase-1`.

**Lodge** es el nombre elegido por el usuario para el navegador de Quimera.
El host Slint compila por defecto sin el motor de red. Para incluir la vista
experimental: `cargo run -p castor-host-native --features navegador` desde
`navegador/`. El menú «Abrir Lodge (experimental)» aparece al hacer clic
derecho en el lienzo vacío. No se habilita en un build normal de Quimera.

La vista permite hasta cinco pestañas en memoria, URL con HTTPS por defecto,
atrás, adelante, recarga y cancelación. Cada pestaña mantiene su historial;
al cerrarla se cancela su solicitud y un resultado tardío no puede sobrescribir
otra pestaña. Se muestra el título, texto y una lista de hasta 100 enlaces
como **datos** en un campo de solo lectura. No se interpreta HTML en la UI, no
se ejecutan scripts ni se descargan subrecursos.

## Evidencia desde la terminal

- `cargo test --workspace --all-features`: 26 pruebas locales pasaron; dos
  pruebas de Internet están ignoradas por defecto. Cubren el flujo de red a
  extracción con servidor local, aislamiento de pestañas, historial, errores,
  cancelación, TLS y límites.
- `cargo test -p castor-browser-core --test basic_page
  https_real_hasta_titulo_y_texto -- --ignored --nocapture`: pasó con
  `https://example.org/` y extrajo título y texto.
- `cargo clippy --workspace --all-features --all-targets -- -D warnings`: pasó.
- El binario release con `--features navegador` compiló con pestañas y la
  primera política de bloqueo. No se abrió ni controló la ventana tras la
  regla del usuario de usar solo terminal.

## Pendiente para completar P04

- Quimera actual sigue en Tauri. El host nativo aún no contiene proyectos,
  chats, Fiber ni datos reales: el lienzo es explícitamente vacío. P01N-3…8
  deben migrar esas funciones antes de integrarlo como producto.
- No se verificó el flujo visual de esta versión: por petición del usuario se
  trabaja solo por terminal. La UI de P01N-2 sí se verificó antes de esa regla,
  con tema y entrada Unicode mediante UI Automation.
- Los enlaces son texto, aún sin hit testing o clic. No hay estilos ni layout
  de página, descarga de imágenes, privacidad P05 ni aislamiento de contenido.
  La vista no debe publicarse como navegador privado o completo.
