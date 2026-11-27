# Parche de capturas nativas de Zephium para Quimera

Estado: parche de integración preparado. **El navegador activo de Quimera aún
usa CDP; estos archivos no activan ni acreditan la sustitución del motor.**

Referencia: [Zephium](https://github.com/zephium-browser/Zephium), revisión
`a99a6411a258d574bde874deec45cf1555661541`. El parche modifica sus archivos
MPL-2.0; se conserva la licencia en `MPL-2.0.txt`. Los autores originales
conservan sus derechos. Las modificaciones de Quimera cubren captura PNG a
resolución completa, límites de recursos, validación y entrega del evento.
No se modifica código en el repositorio remoto de Zephium.

## Solución propuesta al bloqueo de las capturas

La API `Engine::capture` deja de responder siempre `Unsupported` en macOS y en
Windows con `agentic-browser`: programa la captura en el hilo nativo y entrega
`EngineEvent::Captured` con PNG. `Scheduled` indica admisión, no una captura
completada. Un consumidor debe esperar el evento y aplicar un timeout; no debe
presentar una operación admitida como exitosa.

- Windows: `ICoreWebView2::CapturePreview` con formato PNG y flujo acotado;
  decodificación bajo límites y verificación de dimensiones. Sin reducción a 480 px.
- macOS: `WKWebView::takeSnapshot` a escala nativa, codificado como PNG con
  ImageIO y consumidor con límite de bytes.
- Se conservan las miniaturas JPEG existentes y su límite de 80 KiB.
- Máximo de cuatro capturas completas simultáneas, 16 MiB codificados por captura,
  4096 px por lado y 3840 × 2400 píxeles totales. Windows limita la decodificación
  a 48 MiB por captura. No se deshabilitan comprobaciones del runtime.
- Solo se captura una vista existente, activa y con documento confirmado. Se
  descarta la imagen si cambia la generación de navegación o se retira la vista.
  Una captura rechazada/fallida no emite una imagen vacía como resultado exitoso.

## Preparación y pruebas reproducibles

Desde la raíz de Quimera, con Python 3, Git y Cargo:

```sh
python scripts/zephium/prepare.py
python scripts/zephium/prepare.py
python scripts/zephium/check_capture.py
```

`prepare.py` descarga únicamente la revisión fijada en `work/zephium` (ignorado
por Git), conserva los forks de Tauri/Wry originales y aplica el parche.
Se niega a sobrescribir revisiones diferentes, archivos sin seguimiento o cambios
ajenos. Repetirlo sobre el mismo parche no cambia archivos.

`check_capture.py` compila el módulo real de validación de imágenes del checkout
parcheado en un paquete temporal. Comprueba conservación de resolución, rechazo
de corrupción/dimensiones/límites y preservación de las miniaturas. **No inicia
una WebView ni comprueba el puente de Quimera.**

El workflow `.github/workflows/zephium-native.yml` configura compilación, formato,
pruebas de imagen y Clippy del motor parcheado en Windows y macOS. Puede iniciarse
manualmente; también se solicita al subir cambios de estos archivos a la rama
`feat/navegador-interfaz-zephium`. Su presencia no demuestra que haya ejecutado
ni pasado. Tampoco sustituye pruebas de una ventana real.

## Trabajo que sigue pendiente

Conectar `WebviewEngine` al ciclo de vida de la ventana de Quimera; adaptar
identificadores, eventos, selección, entrada, capturas y política local al
contrato `design_mode`; después comprobar el flujo completo en ambas plataformas.
Ver `docs/MIGRACION-ZEPHIUM.md`. No se elimina CDP mientras esas integraciones no
estén implementadas y verificadas.

## Evidencia local de esta entrega

- Descarga limpia de la revisión fijada, aplicación y segunda preparación: OK.
- Rechazo de archivos ajenos sin sobrescribirlos: comprobado con un archivo
  temporal de prueba y repetición de la preparación tras retirarlo.
- Pruebas del módulo real de imágenes en Linux: 3 pasadas, 0 fallidas.
- `cargo +1.95.0 fmt --all -- --check` en el checkout parcheado: OK.
- Comprobación cruzada Windows GNU: bloqueada antes de comprobar el motor porque
  `ring` necesita `x86_64-w64-mingw32-gcc`, ausente en este entorno. No acredita
  compilación de Windows. El job Windows usa el toolchain MSVC del runner nativo.
- Ejecución de WebView2/WKWebView, capturas de una ventana real y pruebas del
  puente Quimera con Zephium: no realizadas.
