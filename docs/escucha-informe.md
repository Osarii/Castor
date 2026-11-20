# Castor · Escucha: Informe de Integración

Fecha: 2026-11-20  
Rama: `gravity/crm`

---

## 1. Qué se construyó

Se recreó e integró el portal y gestor «Castor · Escucha» como un módulo nativo de primer nivel dentro de la aplicación de escritorio Castor (Svelte 5 + Tauri 2 + Rust + Supabase), eliminando la dependencia del servidor Axum autónomo y el almacenamiento JSON en disco:

1. **Módulo de interfaz «Escucha» en Svelte 5** (`prototipo/src/lib/modulos/escucha/Escucha.svelte`):
   - Integrado en la barra DEVSEC y en el sistema de navegación global (`navegacion.svelte.ts`, `registro.ts`).
   - Respeto total de la estética «Taller» (dirección C) y tokens de diseño en `app.css` (`--bg`, `--bloque`, `--bloque-2`, `--line`, `--lima`, `--sans`, `--mono`).
   - Bandeja del consultor FDE con búsqueda en texto libre (referencia, título, descripción, pasos, resultado, contacto) y filtros combinables por estado (`nuevo`, `en_revision`, `planificado`, `resuelto`, `cerrado`), tipo (`bug`, `recomendacion`, `experiencia`) y prioridad (`baja`, `media`, `alta`).
   - Panel maestro-detalle con vista completa del reporte: metadatos, datos de contacto (si hubo consentimiento), pasos para reproducir, resultado esperado, lista y descarga de adjuntos.
   - Formulario de seguimiento: actualización de estado con registro cronológico en historial, prioridad y notas internas privadas del FDE.
   - Modal para registro manual de reportes con validación de adjuntos en tiempo real.
   - Modal para consulta de seguimiento público mediante comprobante/clave (emulando la vista restringida del usuario final).

2. **Esquema de datos y seguridad en Supabase** (`prototipo/supabase/cambios-08.sql`):
   - Tabla `public.escucha_reportes`: almacenamiento completo de reportes, historial cronológico en `jsonb`, propuesta de misión Fiber y enlace con `trabajos`.
   - Tabla `public.escucha_adjuntos`: almacenamiento relacional de archivos adjuntos validados en Base64 con integridad referencial (`on delete cascade`).
   - Tabla `public.escucha_auditoria`: registro de acciones del FDE (creación, triaje, rotación de claves, preparación y transferencia de misiones).
   - Políticas RLS estrictas: cada FDE únicamente puede consultar, insertar, actualizar o eliminar sus propios reportes y adjuntos (`fde_id = auth.uid()`).
   - Función RPC `public.consultar_seguimiento_escucha`: procedimiento `security definer` que valida el identificador y el hash SHA-256 de la clave privada, devolviendo exclusivamente campos públicos (id, título, tipo, estado, historial, fechas) y bloqueando el acceso a notas internas, adjuntos y datos de contacto.

3. **Lógica de servidor y seguridad en Rust** (`prototipo/src-tauri/src/escucha.rs`):
   - Comandos expuestos a Tauri y registrados en `lib.rs`:
     - `generar_clave_seguimiento`: genera un token de 64 caracteres hexadecimales aleatorios y calcula su hash SHA-256.
     - `hashear_clave_seguimiento`: calcula el hash SHA-256 de un token suministrado.
     - `validar_adjuntos_escucha`: valida límites estrictos (máximo 3 archivos, 3 MiB sumados, formatos PNG/JPEG/WebP y texto UTF-8 sin bytes nulos, dimensiones máximas de 4096 × 4096 píxeles y memoria estimada máxima de 64 MiB).
     - `preparar_propuesta_mision`: valida y construye el objeto de propuesta formal para Fiber con esquema `castor.crm.mission.v1`.

4. **Integración «Reporte → Fiber» con Castor**:
   - En la sección «Reporte → Fiber» del detalle, el operador FDE sintetiza el objetivo y los criterios de aceptación.
   - El botón «Crear trabajo en Supabase» inserta un registro real en la tabla `trabajos` asignado al FDE (`fde_id = auth.uid()`), con el objetivo y criterios colocados en el campo `resumen`, y registra el evento correspondiente en `eventos_trabajo`.
   - Enlaza `trabajo_id` al reporte de Escucha y habilita el botón «Abrir en Trabajos y Lanzar», el cual conduce directamente al detalle del trabajo en el módulo de Trabajos para ejecutar la misión mediante el flujo «Lanzar» ya existente.

5. **Capa de servicios TypeScript y Pruebas**:
   - `prototipo/src/lib/servicios/escucha.ts`: cliente tipado para invocar comandos de Tauri y operaciones contra Supabase.
   - `prototipo/src/lib/servicios/escucha.test.ts`: pruebas unitarias en Bun para validación de claves, comprobantes JSON, adjuntos y propuestas de misión.

---

## 2. Decisiones tomadas y justificación

- **Validación binaria de imágenes en Rust sin dependencias externas pesadas**:
  Para respetar la directriz de minimizar dependencias y asegurar que la compilación offline continúe funcionando (`cargo test --lib --offline`), se implementaron analizadores de cabeceras binarias para PNG (IHDR), JPEG (marcadores SOF) y WebP (VP8/VP8L/VP8X). Esto permite determinar dimensiones y memoria requerida en microsegundos sin decodificar texturas completas en RAM ni requerir librerías C/C++ pesadas.
- **Unificación de autenticación en Supabase**:
  El CRM de referencia manejaba su propia base de usuarios con contraseñas en Argon2id y sesiones en memoria. En Castor, la autenticación ya está resuelta mediante Supabase Auth y la tabla `perfiles` (`rol = 'fde'`). Se integró Escucha directamente a esta identidad, garantizando coherencia en la sesión y aplicando RLS estricta por usuario FDE.
- **Seguimiento anónimo mediante RPC de base de datos**:
  Para permitir que los clientes externos consulten su avance sin tener una cuenta en la aplicación, se diseñó la función Postgres `consultar_seguimiento_escucha(p_reporte_id, p_hash)`. De este modo, la tabla `escucha_reportes` permanece completamente cerrada para lectura anónima directa, impidiendo raspado o fugas de datos privados.
- **Enlace directo con el flujo «Lanzar»**:
  En lugar de requerir que el consultor exporte un archivo JSON a mano y lo reimporte en otra herramienta, se implementó el puente que inserta el trabajo en `trabajos`. Dado que el diálogo de «Lanzar» de Castor utiliza el `resumen` del trabajo como objetivo inicial (`DetalleTrabajo.svelte`), los criterios sintetizados en Escucha se transfieren de forma inmediata al orquestador.

---

## 3. Qué se reutilizó del código del compañero

De la rama `amigo/feat-crm` (`crm/`):
- **Estructura y tipos de reportes**: tipos `bug`, `recomendacion`, `experiencia`; estados `nuevo`, `en_revision`, `planificado`, `resuelto`, `cerrado`; prioridades `baja`, `media`, `alta`.
- **Límites de seguridad**: máximo 3 adjuntos, máximo 3 MiB en total, tipos MIME permitidos, dimensiones máximas de 4096 × 4096 y límite de 64 MiB de descompresión.
- **Mecanismo criptográfico de seguimiento**: generación de clave privada mostrada y descargada una sola vez en el comprobante JSON, almacenamiento único del hash SHA-256 en el servidor y revocación/reemplazo de clave.
- **Esquema de propuesta Fiber**: formato formal `castor.crm.mission.v1` (`report_id`, `title`, `objective`, `criteria`, `requires_review: true`).
- **Concepto de auditoría**: registro cronológico de acciones de triaje, rotación de claves y preparación de misiones.

---

## 4. Qué NO se pudo verificar

- **Interfaz gráfica dentro de la ventana nativa de escritorio**: requiere una sesión interactiva con display gráfico en macOS y credenciales activas de FDE.
- **Ejecución contra una instancia real de Supabase**: se acató la regla estricta de no ejecutar sentencias SQL reales ni introducir llaves de acceso en el código.
- **Ejecución de una misión real de agentes en Fiber**: se acató la regla estricta de no lanzar misiones que consuman cuota de modelos.

---

## 5. Qué queda pendiente

- Aplicar el archivo de migración `prototipo/supabase/cambios-08.sql` en el SQL Editor del proyecto Supabase de producción/desarrollo.
- Verificar la experiencia de usuario dentro de la app Tauri una vez aplicada la migración y con la sesión de FDE iniciada.
- (Opcional a futuro) Exponer un formulario web público o Edge Function de recepción de reportes si se desea recibir envíos directamente desde clientes web externos.

---

## 6. Estado de verificación técnica

Todas las pruebas se ejecutaron y pasaron exitosamente:
- `bun test`: **112 pruebas pasadas** (24 archivos, 0 fallos).
- `bunx --bun svelte-check --tsconfig ./tsconfig.json`: **0 errores, 0 advertencias** (969 archivos verificados).
- `cargo test --lib --offline` en `prototipo/src-tauri`: **13 pruebas pasadas** (0 fallos).
