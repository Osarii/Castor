# Navegación por Internet en Quimera

«Buscar en navegador», el panel Navegador y «Buscar o ejecutar» abren la
misma aplicación interna, registrada en `shell/escritorio.svelte.ts`.
La barra admite búsquedas, direcciones HTTP/HTTPS y dominios sin protocolo.

## Recorrido actual

`NavegadorInternet.svelte` monta `modulos/internet/Navegador.svelte`.
`servicio.ts` serializa el comando `internet_browser` con una sesión propia;
`geometria.ts` sigue el rectángulo visible del panel. `src-tauri/src/internet.rs`
administra vistas hijas de Tauri: WKWebView en macOS y WebView2 del sistema
en Windows. No inicia Chromium, CDP ni procesos externos para Internet.
Solo se activa la función `unstable` de la dependencia Tauri existente,
necesaria para `Window::add_child`; no hay dependencias nuevas.

Cada pestaña mantiene su vista nativa y su historial. Clic, escritura,
composición de texto, selección y desplazamiento los procesa el sistema.
Atrás/adelante actúan sobre el historial de la página; recargar usa la API
nativa. Los enlaces que solicitan otra ventana se abren en la vista actual.
La barra consulta direcciones cada 1,5 segundos únicamente si el panel está
activo; no extrae DOM, no captura imágenes ni espera `document.readyState`.
Las pestañas muestran su dirección. Se admiten hasta 12; cerrar libera la vista.

La geometría utiliza píxeles lógicos, ResizeObserver y eventos de cambios
visuales. Se oculta durante movimientos, cambios de tamaño y animaciones,
al minimizar, perder el primer plano interno o abrir menús/diálogos.
Esto evita que una vista nativa tape ventanas HTML: no hay composición parcial
entre ambas capas. La página conserva su estado mientras está oculta.
La minimización de la ventana del sistema incluye sus vistas hijas.

## Aislamiento

`internet_policy.rs` valida navegación y redirecciones: HTTP/HTTPS sin
credenciales, nunca `file:`, `javascript:`, `data:`, `tauri:` ni los hosts de
protocolos internos. La vista es privada (`incognito`), separada del almacén
persistente de Quimera, sin repositorio ni agentes. Se deniegan permisos
nativos, incluidas cámara/micrófono, descargas y nuevas ventanas independientes;
se desactiva el manejador de arrastrar archivos de Tauri. El protocolo de
recursos de la app responde 403 para estas vistas.

Las capabilities pertenecen exclusivamente a la webview `main`, nunca a toda
la ventana. No se autoriza ningún origen remoto. El manejador de comandos de
la app rechaza cualquier webview distinta de `main`, incluso si navega al
servidor local de desarrollo. Esto también impide usar comandos de archivos,
secretos o agentes. Véase la [referencia de capabilities de Tauri](https://v2.tauri.app/reference/acl/capability/).

No existe acceso arbitrario al disco desde una página remota. El selector de
archivos del motor web puede compartir archivos que la persona elija de forma
explícita, como en un navegador normal; Tauri no ofrece aquí un bloqueo de ese
selector. No se añaden permisos del sistema para cámara/micrófono.

## Diferencias y límites

La antigua presentación por capturas ocultaba todos los campos de texto por
privacidad. Esa máscara no se conserva: la persona necesita ver lo que escribe
y el motor web aplica el comportamiento habitual de contraseñas. Internet ya
no produce capturas ni las almacena. No hay indicador fiable del fin de carga
ni título extraído; el estado ocupado indica solo el envío del comando nativo.
Los fallos de red/certificados dependen de la presentación del motor del sistema.
No se ha desactivado la validación TLS.

El navegador de proyectos conserva su motor y aislamiento. Solo su parámetro
inyectado cambia de `WebviewWindow` a `Webview`: una ventana con varias vistas
ya no satisface el primer tipo en Tauri. El asistente consulta la `Window`
principal por la misma razón. No se modifican los proyectos ni la app Android.

Pruebas, limitaciones del entorno y recorrido manual: `docs/noche/navegador.md`.
