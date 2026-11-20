# Castor · Escucha: Informe de Formulario Público y Seguimiento

Fecha: 2026-11-20  
Rama: `gravity/escucha-publico`

---

## 1. Qué se construyó

Se diseñó e implementó la solución completa para el registro público y anónimo de reportes de errores, ideas y experiencias, así como su consulta privada de seguimiento mediante clave única:

1. **Función de borde de Supabase (Edge Function Deno/TypeScript)**:
   - Ubicación: `prototipo/supabase/functions/recibir-reporte/index.ts` y su guía en `README.md`.
   - **Validación rigurosa de entradas**: Aplica límites idénticos al esquema de base de datos (`cambios-08.sql`) y al módulo de seguridad en Rust (`escucha.rs`):
     - Tipos válidos: `bug`, `recomendacion`, `experiencia`.
     - Tamaños: título (1..160 caracteres), descripción (1..5000), pasos (hasta 5000), resultado esperado (hasta 3000), versión (hasta 80), plataforma (hasta 80), nombre (hasta 80), correo (hasta 120), consentimiento explícito (booleano).
     - Filtro contra caracteres de control prohibidos (ASCII 0..31 y 127, excepto saltos de línea y tabuladores).
   - **Validación binaria de adjuntos**:
     - Máximo 3 archivos y límite agregado estricto de 3 MiB (3,145,728 bytes).
     - Formatos admitidos: `image/png`, `image/jpeg`, `image/webp` y `text/plain`.
     - Decodificación Base64 con inspección de cabeceras en memoria sin dependencias pesadas:
       - **PNG**: Verificación de firma IHDR, dimensiones máximas de 4096 × 4096 y memoria máxima de 64 MiB.
       - **JPEG**: Parseo de marcadores SOF (SOF0..SOF15), validación de fin de imagen `0xff 0xd9`, dimensiones y memoria.
       - **WebP**: Verificación de contenedores RIFF/WEBP (chunks VP8, VP8L y VP8X), dimensiones y memoria.
       - **Texto**: Validación estricta de codificación UTF-8 sin bytes nulos (`\0`).
     - Rechazo de nombres de archivo con separadores de ruta (`/`, `\`).
   - **Control de ritmo (Rate Limiting)**:
     - Ventana deslizante por IP de origen (`x-forwarded-for` / `x-real-ip`): máximo 10 peticiones cada 10 minutos (600 s).
     - Mecanismo dual: filtro inmediato en memoria del worker Deno y registro persistente en base de datos.
   - **Criptografía y privacidad**:
     - Generación aleatoria de un token de 64 caracteres hexadecimales (32 bytes criptográficamente seguros con WebCrypto).
     - Cálculo de su hash SHA-256 en hexadecimal.
     - Almacenamiento **exclusivo** del hash en la columna `tracking_hash` de la tabla `escucha_reportes`. La clave en texto claro **nunca se almacena en disco ni en base de datos**.
     - Respuesta `201 Created` entregando `id` y `tracking_token` **una sola vez**.
   - **Asignación del FDE destinatario**:
     - Precedencia 1: Variable de entorno opcional `CASTOR_RECEPTOR_FDE_ID` (o `FDE_RECEPTOR_ID`).
     - Precedencia 2: Parámetro `fde_receptor_predeterminado` en la tabla `public.escucha_configuracion`.
     - Precedencia 3: Primer consultor con `rol = 'fde'` registrado en `public.perfiles`.
     - Precedencia 4: `fde_id = null` en caso de no haber ningún FDE registrado, permitiendo triaje posterior.
   - **Auditoría**: Inserción automática de evento `create_report` en `public.escucha_auditoria`.

2. **Nueva migración SQL (`prototipo/supabase/cambios-09.sql`)**:
   - Tabla `public.escucha_limites_origen`: Registro persistente de intentos por IP para mitigar abusos a través de diferentes instancias de la función de borde.
   - Procedimiento almacenado `public.verificar_y_registrar_limite_escucha(p_origen, p_max_intentos, p_ventana_seg)`: Función atómica `security definer` para validar y actualizar el cupo de peticiones en una ventana de tiempo.
   - Tabla `public.escucha_configuracion`: Par clave/valor para configuración de ajustes del portal (p. ej. receptor FDE predeterminado).
   - Políticas RLS y permisos para roles `fde`, `service_role` y funciones públicas.

3. **Capa de servicio cliente (`prototipo/src/lib/servicios/escuchaPublico.ts`)**:
   - `enviarReporte`: Cliente tipado que pre-valida datos y adjuntos antes de despachar hacia la Edge Function `recibir-reporte`.
   - `consultarSeguimiento`: Invoca la función RPC existente de Supabase `consultar_seguimiento_escucha(p_reporte_id, p_clave)` calculando el hash en el motor PostgreSQL y retornando el estado público y la cronología.
   - `validarDatosReportePublico` y `validarAdjuntosPublicos`: Validaciones en cliente para retroalimentación visual inmediata.
   - `parsearComprobante` y `descargarComprobante`: Utilidades para manejar comprobantes JSON con formato normalizado.
   - Inyección de dependencias para pruebas (`configurarClienteEscuchaPublico`).

4. **Interfaz pública en Svelte 5 (`prototipo/src/lib/modulos/escucha-publico/EscuchaPublico.svelte`)**:
   - Alineación total con los tokens de diseño de Castor («Taller», `app.css`).
   - **Pestaña «Enviar reporte»**:
     - Selector de tipo (`Error de software`, `Idea o mejora`, `Experiencia de uso`).
     - Contadores de longitud en tiempo real.
     - Pasos para reproducir y resultado esperado.
     - Sección de adjuntos interactiva con barra visual de consumo de cuota (sobre 3 MiB) y eliminación de archivos seleccionados.
     - Campos opcionales de contacto y consentimiento.
     - **Pantalla de comprobante exitoso**: Despliega el identificador y la clave privada en tipografía monoespaciada, botón de copia al portapapeles, botón para descargar el comprobante en JSON (`castor-comprobante-<id>.json`) y botón de acceso directo al seguimiento.
   - **Pestaña «Consultar seguimiento»**:
     - Carga automática de comprobante mediante archivo JSON o ingreso manual de identificador y clave.
     - Vista del estado actual con distintivos coloreados (`Nuevo`, `En revisión`, `Planificado`, `Resuelto`, `Cerrado`).
     - Línea de tiempo cronológica de transiciones de estado.
     - Interruptor de monitoreo en vivo con sondeo automático cada 15 segundos y marca temporal de última consulta.
     - Banner de garantía de confidencialidad (notas y adjuntos no expuestos públicamente).

5. **Entrada y cableado en la aplicación**:
   - **Sin romper la app de escritorio**:
     - En `prototipo/src/App.svelte`, se añadió detección de ruta pública (`?escucha=publico`, `?reportar`, `#reportar`, `#seguimiento`) y un botón discreto en la tarjeta de inicio de sesión («Portal público de reportes y seguimiento →») que permite a cualquier usuario o evaluador acceder y retornar mediante «Volver a la aplicación».
   - **Entrada web autónoma**:
     - Archivos `prototipo/publico.html` y `prototipo/src/publico.ts` para despliegues independientes en la web o prueba directa en Vite (`/publico.html`) sin cargar dependencias de escritorio ni sesiones de FDE.

6. **Batería de pruebas unitarias (`prototipo/src/lib/servicios/escuchaPublico.test.ts`)**:
   - 17 pruebas unitarias nuevas en Bun cubriendo validaciones de campos, adjuntos, comprobantes JSON, etiquetas en español y llamadas a la Edge Function y función RPC.

---

## 2. Decisiones tomadas y justificación

- **Validación simétrica en Edge Function y en Rust**:
  Para garantizar que ningún archivo malicioso o excesivo ingrese al almacenamiento relacional, la Edge Function reproduce exactamente las mismas reglas binarias implementadas en `src-tauri/src/escucha.rs` (análisis de firmas IHDR en PNG, SOF en JPEG, VP8 en WebP y ausencia de bytes nulos en texto UTF-8), impidiendo desbordamientos de memoria o tipos MIME falsificados.
- **Entrega única de clave privada**:
  Siguiendo el principio de seguridad del CRM original (`amigo/feat-crm`), la clave privada se genera en el momento del envío y se devuelve al remitente una única vez. En la base de datos solo se guarda su hash SHA-256 (`tracking_hash`). La verificación posterior en `consultar_seguimiento_escucha` calcula el hash en Postgres al momento de la consulta, por lo que una fuga de base de datos no expone claves públicas de seguimiento.
- **Doble punto de entrada sin alterar la configuración de Vite**:
  Para acatar la regla estricta de no editar `vite.config.ts`, la pantalla pública se integró en `App.svelte` mediante estado condicional y detección de URL, y paralelamente se creó `publico.html` + `src/publico.ts` como entrada desacoplada que Vite atiende automáticamente en desarrollo y que puede integrarse en compilaciones web estáticas.

---

## 3. Qué se reutilizó del código del compañero

De la rama `amigo/feat-crm` (`crm/`):
- **Estructura y límites del reporte**: Tipos `bug`, `recomendacion`, `experiencia`; límite de 3 adjuntos y 3 MiB en total.
- **Contrato de comprobante**: Formato JSON con `id` y `tracking_token`, rechazo de archivos mayores a 4096 bytes y token de 64 caracteres.
- **Flujo de seguimiento por sondeo**: Actualización periódica cada 15 segundos en el cliente e importación directa del archivo JSON de comprobante.
- **Principio de privacidad en la consulta**: Exposición única de estado, fechas e historial; aislamiento de datos de contacto y notas del consultor.

---

## 4. Qué NO se pudo verificar

- **Despliegue real de la Edge Function en Supabase**: No se ejecutaron comandos de red ni despliegues con `supabase functions deploy` para respetar la regla de no interactuar con servicios remotos ni utilizar secretos.
- **Ejecución de la migración `cambios-09.sql` en base de datos viva**: No se ejecutó SQL contra ninguna instancia remota ni local.
- **Interacción nativa de ventana gráfica en Tauri**: Las pruebas se ejecutaron mediante el motor headless de pruebas de Bun y verificación estática de tipos de Svelte/TypeScript.

---

## 5. Qué queda pendiente

- Aplicar el archivo de migración `prototipo/supabase/cambios-09.sql` en el SQL Editor del panel Supabase del proyecto compartido (`gtfgzdrdlaviiflsxanb`).
- Desplegar la función de borde ejecutando:
  ```bash
  supabase functions deploy recibir-reporte --no-verify-jwt --project-ref gtfgzdrdlaviiflsxanb
  ```
- Opcionalmente configurar en Supabase la variable de entorno `CASTOR_RECEPTOR_FDE_ID` con el UUID del FDE asignado por defecto para la recepción de reportes públicos.

---

## 6. Estado de verificación técnica

Todas las comprobaciones requeridas finalizaron en verde:
- `bun test`: **129 pruebas pasadas** (25 archivos, 0 fallos).
- `bunx --bun svelte-check --tsconfig ./tsconfig.json`: **0 errores, 0 advertencias** (973 archivos verificados).
- `cargo test --lib --offline` en `prototipo/src-tauri`: **13 pruebas pasadas** (0 fallos).
- `cargo clippy --offline --all-targets -- -D warnings` en `prototipo/src-tauri`: **Limpio (0 advertencias, 0 errores)**.
