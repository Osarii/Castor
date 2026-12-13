---
name: app-movil-castor
description: "Decisión 2026-11-26 sobre la app móvil de Castor (APK/iOS, interfaz nueva estilo Deska) y limitaciones de compilación"
metadata:
  node_type: memory
  type: project
  originSessionId: 395c1169-30d1-46c9-9a66-2af5d0820717
  modified: 2026-11-26T17:11:44.984Z
---

El 2026-11-26 el usuario pidió una app móvil instalable de Castor (no acceso directo web): interfaz nueva desde cero, con la lógica y funciones de Castor y la dirección visual de Deska (deska.dev/mobile), que les gusta.

**Why:** quieren las funciones de control remoto tipo Orca, Deska y T3 Code.

**How to apply:** GitHub Actions está en el límite de uso, no depender de él. APK se puede compilar en la MacBookPro16,1 (16 GB, ~69 GB libres, sin Java ni SDK de Android al 2026-11-26) o en [[user_pc_gpu]]; iOS necesitaría Codemagic o actualizar macOS (14.3.1) y $99/año para TestFlight. Respeta [[feedback_sin_node]]: Svelte + Tauri, no Expo/React Native. Propuesta pendiente de aprobación: maqueta de las pantallas del FDE antes de programar.

Estado 2026-11-26: rama `mobile/app-android` (worktree Castor_PF_mcp), sin commit. Primer APK de prueba generado (`castor-movil-prueba.apk`, firma de depuración); herramientas en ~/Library/Android/sdk (NDK 28.2) y ~/Library/Java/JavaVirtualMachines/jdk-17.0.21.1+2; pasos en docs/diseno/movil/ANDROID.md. Pendiente: probar en teléfono, cambios-12.sql en Supabase, FCM para alertas con app cerrada, clave de firma propia, choque con la rama apariencia-deska de José Armando.

Actualización 2026-11-26 (tarde): la interfaz nueva de Castor es la de José Armando López (carbón + coral, `app.css`); el móvil ya la usa. `integrado` local incluye app móvil + su commit 8a710d6; subido a origin/integrado (b363edf) con su OK. APK reconstruido en Castor_PF_mcp/castor-movil-prueba.apk. Detalle pendiente de su lado: botón «Acciones» del tablero mide 30×26 px y queda fuera del listbox.

Corrección 2026-11-26 13:16: el usuario quiere TODO el diseño de José Armando, también la distribución móvil. Las pantallas móviles volvieron a las suyas (8a710d6) más una tarjeta de avisos en Yo; la maqueta estilo Deska con barra flotante quedó descartada. Commit 5f31d63 subido a origin/integrado con su OK.

2026-11-26 13:50: aviso de actualización dentro de la app hecho (bucket público Supabase 'actualizaciones'; docs/diseno/movil/ACTUALIZACIONES.md), sin commit. Falta crear bucket, clave propia y probar en teléfono. Lobos de primera ronda en logo-lobo/ (no convencen).

2026-11-26 14:15: unida identidad Quimera (fc86edb) en integrado local (5d415a6), SIN push; Android ya usa nombre/ícono Quimera, APK sin recompilar. Correr escritorio con 'bun --bun x tauri dev' (sin --bun usa node); revisar scripts android:*:movil que llaman 'bun tauri' sin --bun.

2026-11-26 14:30: integrado (con Quimera y aviso de actualización) subido; APK en Castor_PF_mcp/quimera-movil-prueba.apk. Otra sesión ASCII añadió y quitó FondoAscii (9ea4683, cced8ea); net cero, subido en historial.

2026-11-26 14:35: integrado subido (cced8ea). Revisado 4ab906e (escritorio con ventanas flotantes): sin choques, 265 pruebas y check OK; sin unir, pendiente OK del usuario.
2026-11-26: ventanas de escritorio (4ab906e) unidas y subidas a integrado con OK del usuario.
2026-11-26: unido f6298bf (navegador de Internet) en integrado local con arreglo de mayúsculas (estadoInternet.svelte.ts); SIN push. Pendiente revisar: navegador permite acceder a red local.
2026-11-26: unido 1a7b513 y subido integrado a GitHub (navegador de Internet incluido).
2026-11-26 14:50: app de escritorio abierta con b9ddba9 (pestaña 'Quimera dev'). Nada pendiente de unir.
