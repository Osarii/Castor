# Quimera · resumen de la noche

Fecha: 27 de noviembre de 2026. Trabajo integrado en `final`; los informes de cada ronda en `docs/noche/` contienen el detalle y sus límites. No se conectaron servicios reales, ejecutaron migraciones, descargaron paquetes ni probaron navegadores externos.

## Qué se hizo

- **Marca y apariencia:** los textos visibles, iconos y artefactos nuevos usan Quimera. Se conservaron identificadores `castor` que dan continuidad a instalaciones, datos, firma y API. Se pulieron jerarquía, contraste, foco y estados claro/oscuro con la paleta y tokens existentes.
- **Escritorio:** se corrigieron foco y estado al minimizar/cerrar ventanas; tamaño y acceso por teclado de controles, pestañas, paleta y diálogos. Se añadieron Actividad, acceso a Consumo, notas locales y distribución persistente de ventanas usando servicios y estados existentes. La URL local del navegador ahora admite HTTP por defecto para `localhost` y `127.0.0.1`.
- **Móvil:** se avanzó la experiencia de empresario y FDE con trabajos, avisos, dispositivos y QR. La revisión corrigió respuestas fuera de orden, datos de sesiones anteriores y un falso fallo tras crear un trabajo. Las funciones que requieren contrato nuevo de backend quedaron documentadas en `movil.md`.
- **Seguridad:** se restringieron lecturas del sandbox macOS y el entorno heredado por procesos aislados en Windows; se escribió una mitigación SQL de RLS **sin aplicarla**. La revisión del navegador documentó la brecha de acceso a LAN/loopback y la falta de un filtro completo; no se sustituyó el motor sin poder cumplir esa condición.
- **Optimización:** O1 quitó fuentes sin uso; O2 cargó vistas de escritorio, roles móviles y lector QR al necesitarlos, pausó trabajo de paneles minimizados y evitó consultas simultáneas de tareas. O3 eliminó los archivos WOFF duplicados de JetBrains Mono, conservando los tres pesos WOFF2. No se añadieron dependencias ni efectos gráficos.
- **QA:** se revisaron código, pruebas y builds. El puente UI agotó el tiempo de espera y no hubo ventana de Quimera visible para recorrerla; no se atribuyó un fallo de interfaz sin observación.

## Números comparables

Las cifras de tamaño son `du -sk` de los directorios web; los tiempos Vite son **una muestra de compilación**, no tiempo de arranque. Los valores de entrada son archivos individuales y no representan todos los módulos iniciales.

| Medida | Inicio O1 | Tras O2 | Final O3 |
| --- | ---: | ---: | ---: |
| `dist/` escritorio | 3240 KiB | 2820 KiB | **2768 KiB** (−14,6 % frente al inicio) |
| `dist-movil/` | 2448 KiB | 1928 KiB | **1852 KiB** (−24,3 %) |
| JS de entrada escritorio, sin comprimir / gzip | 499,79 / 156,87 kB | 153,28 / 49,63 kB | **156,58 / 50,43 kB** |
| JS de entrada móvil, sin comprimir / gzip | 509,53 / 155,22 kB | 19,22 / 7,62 kB | **21,31 / 8,32 kB** |
| Tests frontend | 267 aprobadas | 268 aprobadas | **289 aprobadas, 0 fallidas** |

O3 ahorró 84 KiB en cada build respecto del árbol integrado anterior a O3 (2852/1936 KiB). El escritorio final aún ocupa 72 KiB más que el resultado O1 (2696 KiB), aunque la carga de entrada es mucho menor por la separación de vistas. El móvil final ocupa 52 KiB menos que O1. No se midió tamaño de instalador ni APK. `bun run check`: 0 errores, 0 avisos; 305 archivos revisados, máximo 950 líneas. Ambos builds completaron. O3 no tocó Rust; en S2, la suite offline de `fiber-rs` registró 250 aprobadas, 11 fallidas por restricciones del entorno para `sandbox-exec` o sockets, y 2 ignoradas. La suite offline de `browser-core` quedó detenida por `accesskit v0.22.0` ausente de la caché.

## Falta y decisiones para el día

1. **Medir en equipos reales:** cinco arranques fríos y calientes; primera pintura; RSS/heap con una y cinco ventanas, visibles y minimizadas; cuadros al mover ventanas con glass activo y sólido; latencia de primera apertura de vistas diferidas y restablecimiento de sondeos al restaurar. En Android, repetir carga, QR y memoria en un dispositivo. Medir instalador release y APK por ABI antes de aceptar o revertir la diferencia de tamaño de escritorio.
2. **Validar seguridad y publicación:** comprobar el perfil Seatbelt con CLI reales y la ruta Windows, aislamiento de IPC, navegación/redirecciones/subrecursos del navegador y política de bloqueo de LAN/loopback. Probar `cambios-13.sql` y RLS en una base desechable antes de cualquier despliegue; verificar firmas y actualizaciones sin tocar producción.
3. **Acordar contratos de backend móvil:** presencia por dispositivo, eventos `UPDATE` autorizados de avisos, acciones de aprobación y resumen de ejecuciones. Definir qué avisos requieren respuesta y qué ocurre si se desvincula el dispositivo actual.
4. **Decidir funciones adicionales:** una pestaña realmente vacía necesita otro contrato del motor; notas sincronizadas, solicitudes de permisos de todos los CLI y cuotas por proveedor requieren backend. El PNG de marca de 582,23 kB es el siguiente candidato de tamaño, sujeto a una comparación visual de calidad y del paquete final.

## Revisar a mano

- Abrir Quimera Tauri con el webview visible y repetir `ui_snapshot`; recorrer entrada, shell, ventanas, paleta, tareas, reportes, navegador y restauración de paneles. Confirmar que la dirección `localhost` navega al servicio HTTP previsto.
- Revisar ambos temas y texto al 150 %: contrastes sobre glass, foco, diálogos con teclado, controles táctiles, nombres largos y anchuras extremas.
- En Android, probar sesión y cambio directo de usuario, creación de trabajo ante fallo posterior de eventos, avisos, desvinculación, cámara/QR y vuelta desde segundo plano. Confirmar que al cerrar sesión no reaparecen datos antiguos.
- Contar procesos descendientes y conexiones después de cerrar Diseño y navegador; comprobar que las suscripciones y sondeos se detienen al minimizar y se recuperan al restaurar.

**Duda abierta:** el puente UI no respondió durante QA y la ventana no era visible; falta distinguir indisponibilidad de la app, del webview o del puente antes de corregirlo. También falta decidir una estrategia de filtrado de red compatible con macOS 13 y Windows sin aumentar arranque, memoria ni tamaño.
