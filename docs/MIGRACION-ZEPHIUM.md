# Sustitución del navegador por Zephium

Objetivo solicitado: sustituir interfaz y motor, manteniendo las integraciones de
Quimera, para Windows y macOS. La migración del motor **no está implementada**.
La interfaz inicial y la navegación lateral se han rediseñado; siguen utilizando
el transporte y motor existentes. No se presenta Chromium como Zephium.

Se añadió un parche reproducible para eliminar el bloqueo de `Engine::capture`
en las plataformas nativas, junto con comprobaciones de imágenes y un workflow
de compilación Windows/macOS. Está en `scripts/zephium/`; no está conectado aún
al navegador activo de Quimera. Las pruebas de imágenes ejecutadas en Linux no
acreditan capturas nativas ni la sustitución completa del motor.

## Referencia inspeccionada

- Repositorio: https://github.com/zephium-browser/Zephium
- Revisión: `a99a6411a258d574bde874deec45cf1555661541`.
- Licencia del proyecto de referencia: MPL-2.0. No se ha copiado ni incorporado
  su código fuente o recursos en esta entrega.
- `crates/zephium-engine/src/lib.rs`: `install`, `WebviewEngine`,
  `MainThreadDispatch`, `page_read`, `page_act`, `page_pick`.
- `frame/src/features/newtab/components/NewTab.svelte` y
  `frame/src/features/sidebar/components/Sidebar.svelte`: referencia de experiencia.
- El escritorio fija Tauri `2.11.3` y Wry `0.55.1`, con modificaciones locales en
  `vendor/` y `[patch.crates-io]`. Quimera declara Tauri `2.12.6`.
  Los parches de un workspace externo no se incorporan automáticamente al añadir
  una dependencia Git: requieren integración explícita en el workspace consumidor.

## Contratos que deben conservarse

| Superficie actual | Adaptación nativa requerida |
| --- | --- |
| `design_mode` en `prototipo/src-tauri/src/design.rs` | Mantener validación de ventana principal y asociación con proyecto. Separar sesión de proyecto de sesión del motor. |
| `open`, `navigate`, `tabs`, `tab_*`, `history_*`, `cancel` | Crear y retirar vistas nativas por proyecto, gestionar identificadores y generaciones, emitir eventos de navegación. |
| `Snapshot`, inspección y selección | Traducir selección/lectura nativa al contrato de `service.ts`, incluyendo coordenadas, estilos y capacidades reales. No asumir soporte CDP en WebKit. |
| `input`, `poll`, `viewport` | Encajar vistas hijas en la ventana, reenviar entrada por el mecanismo nativo y sincronizar DPI, foco y tamaño. |
| Capturas, dibujos, exportaciones | Obtener imágenes reales de la misma vista nativa y conservar dimensiones, sesión y trazos. |
| `protection_*` | Adaptar contadores y filtros al motor nativo sin eliminar la política de destinos locales del proyecto. |
| Archivos, servidor de desarrollo, anotaciones y operaciones | Conservar `Store`, `DevServer`, validación de rutas y formatos persistidos. |
| Chat, contexto de página y agentes | Conservar `publicarSesionDiseno`, `design_agent`, confirmaciones y cancelación; no iniciar misiones por cambiar de motor. |

`Session.browser` contiene hoy un `Browser` Chromium protegido por un mutex.
Zephium instala el host en el hilo principal y recibe un identificador de ventana
nativa en Windows/macOS. No puede sustituirse ese campo mecánicamente ni lanzarse
su instalación con `spawn_blocking` como se hace con Chromium.

## Integración pendiente

1. Fijar y distribuir las dependencias nativas de Zephium y sus parches con sus
   licencias. Resolver la versión compartida de Tauri/Wry antes de sustituir el host.
2. Crear el adaptador del ciclo de vida en el hilo principal de Tauri y conservar
   aislamiento entre el contenido web y el IPC privilegiado de Quimera.
3. Implementar la tabla de contratos anterior para ambos backends nativos:
   WebView2 en Windows y WebKit en macOS.
4. Conectar las vistas nativas con el layout Svelte; sustituir el visor basado en
   capturas sin tapar controles, diálogos o el inspector de Quimera.
5. Validar en Windows y macOS navegación, pestañas, teclado/IME, selección,
   capturas, estilos, cancelación, servidor local y traspaso de contexto a chat.
   Las pruebas web con transporte de prueba no validan esos backends.
6. Solo retirar Chromium/CDP y Servo después de verificar las integraciones que
   los utilizan. No migrar perfiles, cookies o credenciales sin una estrategia
   explícita de compatibilidad y respaldo.

El entorno disponible es Linux. No permite ejecutar WebView2 ni el WebKit de
macOS. Para cerrar la sustitución y verificarla hacen falta entornos de desarrollo
Windows y macOS con sus SDK y runtime; el cambio visual no acredita esa sustitución.
