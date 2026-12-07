# Refactorización de las cuatro funciones más complejas de Quimera

Descomposición estrictamente equivalente en comportamiento de las cuatro funciones señaladas por el diagnóstico de Archify (7 dic 2026), conservando firmas públicas, nombres de comandos, textos de error, formato JSON y orden de comprobaciones/efectos.

---

## 1. `autonomia::comando`

- **Archivo principal:** `prototipo/fiber-rs/src/autonomia.rs` (79 líneas)
  - `comando`: despachador corto que atiende `"comprobar_proveedores"` sin abrir el almacén, delega las acciones de fase a `fases_integracion::comando_de_fase`, despacha las acciones de solo lectura (`estado_carpeta`, `preparar_carpeta`, `listar`, `listar_si_cambio`, `listar_plantillas`, `eventos`, `reporte`, `volver_a_auditar`) y delega el resto a `comando_con_escritura`.
  - `comando_con_escritura`: abre `JsonObjetivosStore::abrir_escritura(data)?` y despacha a `creacion`, `consultas` o `mutaciones::ejecutar`.
- **Módulo nuevo:** `prototipo/fiber-rs/src/autonomia/consultas.rs` (273 líneas)
  - `comprobar_proveedores`: diagnóstico de proveedores, Git del host y aislamiento.
  - `carpeta`: acciones `"estado_carpeta"` y `"preparar_carpeta"`.
  - `listar`, `serializar_objetivo`, `serializar_tarea`: acciones `"listar"` y `"listar_si_cambio"`.
  - `eventos`: acción `"eventos"`.
  - `reporte`: acción `"reporte"`.
  - `memoria`, `caso_memoria`: acción `"memoria"`.
  - `comprobar_plan_host`, `proveedores_requeridos`, `sesiones_de_proveedores`, `evaluar_observaciones_host`, `hay_espera_de_turno`, `sesiones_compatibles`: acción `"comprobar_plan_host"`.
- **Módulo nuevo:** `prototipo/fiber-rs/src/autonomia/creacion.rs` (218 líneas)
  - `guardar_plantilla`: acción `"guardar_plantilla"`.
  - `crear_o_previsualizar`, `validar_contratos`, `respuesta_previsualizacion`, `resolver_cuentas`, `resolver_cuenta_proveedor`: acciones `"crear"` y `"previsualizar"`.
  - `proponer_division`, `validar_tarea_divisible`, `extraer_manifiesto_divisible`, `validar_presupuesto_division`: acción `"proponer_division"`.

---

## 2. `cerebro::impacto::simbolos::analizar`

- **Archivo:** `prototipo/fiber-rs/src/cerebro/impacto/simbolos.rs` (268 líneas)
- **Piezas resultantes:**
  - `ClaseDeclaracion` (`desde`, `es_estructura`): clasificación tipada de declaraciones (`Funcion`, `Estructura`, `Tipo`, `Variable`, `Clase`).
  - `analizar`: orquestador que tokeniza el código, cuenta nombres y extrae símbolos.
  - `contar_nombres`: recuento de identificadores en los tokens del script/archivo.
  - `contar_nombres_marcado_svelte`: recuento de identificadores dentro de expresiones `{...}` del marcado `.svelte` excluyendo `<script>`, `<style>` y comentarios HTML.
  - `extraer_simbolos`: recorrido por líneas y llaves de nivel superior con tope de 1024 símbolos.
  - `detectar_declaracion`: identifica una declaración válida en la posición actual y descarta combinaciones excluidas (`const/let/static` seguidos de `fn`, `function` o `mut`).
  - `modificadores_previos`: recoge modificadores de visibilidad/exportación en la misma línea.
  - `extraer_firma`: extrae los tokens de la firma con control de delimitadores y tope de 2048 pasos.
  - `termina_en_nivel_cero`: condiciones de parada en profundidad 0 (`;`, `:` en Python, `{` fuera de estructuras o tipos de retorno de función, salto de línea en variables).
  - `completar_asignacion_variable`, `buscar_flecha`, `tipo_literal_basico`: manejo de funciones flecha y literales básicos inferidos tras `=` en variables.

---

## 3. `objetivos::entrada::NuevoObjetivo::validar`

- **Archivo:** `prototipo/fiber-rs/src/objetivos/entrada.rs` (282 líneas)
- **Piezas resultantes:**
  - `NuevoObjetivo::validar`: secuencia de seis pasos en el orden original exacto.
  - `NuevoObjetivo::validar_cuentas_objetivo`: valida `cuenta_codex`, `cuenta_claude` y `cuenta_agy`.
  - `NuevoObjetivo::validar_identidad_y_titulo`: valida `solicitud_id` (UUID) y longitud de `titulo` (1..=200).
  - `validar_politica`: valida `intentos_totales`, `intentos_por_agente`, `estancamiento`, `max_fases_por_corrida` y `concurrencia_maxima_fases`.
  - `NuevoObjetivo::validar_tareas`: valida cantidad de tareas (1..=50) y coordina las comprobaciones por tarea.
  - `validar_cabecera_tarea`: valida cuenta de tarea, longitud y caracteres de `id`, duplicados, `criterio` y existencia de variantes.
  - `validar_variantes_tarea`: valida implementador soportado, deserialización y validación S0 del manifiesto y tope `max_repairs` contra los permisos.
  - `validar_archivos_aceptacion`: comprueba que ningún archivo de aceptación quede dentro del alcance de escritura.
  - `validar_coherencia_variantes`: verifica que todas las variantes compartan `project`, `objective` y `authorized_files`.
  - `validar_dependencias_y_ciclos`, `construir_grafo_dependencias`: comprueba existencia de dependencias, ausencia de autodependencias y aciclicidad (algoritmo de Kahn).
  - `validar_orden_dependencias`: exige que toda dependencia aparezca antes en la lista de tareas.

---

## 4. `leerEventos`

- **Archivo:** `prototipo/src/lib/modulos/persistente/trazaEventos.ts` (358 líneas)
- **Piezas resultantes (funciones puras privadas en el mismo archivo):**
  - `leerEventos`: analiza el JSON y despacha por proveedor/tipo de evento.
  - **Antigravity:** `leerPasoAgy`, `estadoPasoAgy`, `duracionPasoAgy`, `resumenPasoAgy`.
  - **Codex:** `leerItemCodex`, `estadoItemCodex`.
  - **Invocación (Codex/Claude):** `leerErrorInvocacion`, `leerResultadoInvocacion`.
  - **Claude:** `leerBloquesClaudeAssistant`, `leerBloquesClaudeUser`.

---

## Dudas y verificación de equivalencia

- **Compilación y pruebas:** no se ejecutaron `cargo test` ni `bun test` (sin acceso a terminal en esta sesión); queda pendiente compilar y correr la batería completa para confirmar ausencia de advertencias o errores.
- **`autonomia::comando` — apertura del almacén y orden de despacho:** se preservó el orden exacto de la implementación original: `"comprobar_proveedores"` no abre almacén ni pasa por `fases_integracion::comando_de_fase`; las acciones de solo lectura se resuelven antes de `JsonObjetivosStore::abrir_escritura`; y `"previsualizar"`, `"memoria"` y `"comprobar_plan_host"` continúan ejecutándose tras `abrir_escritura` exactamente como antes.
- **`comprobar_plan_host` cuando `id` no existe en el almacén:** se mantuvo el comportamiento exacto original: si se pasa `"id"` como cadena y `store.obtener(id)` devuelve `Err`, `proveedores` queda vacío (`[]`) en lugar de caer al listado por defecto `["claude", "codex", "antigravity"]`.
- **`NuevoObjetivo::validar` — `max_reparaciones`:** el límite `self.politica.permisos.map(|p| p.limites().0).unwrap_or(0)` se calcula una vez antes del bucle de tareas en lugar de en cada variante; `ModoPermisos::limites` es pura, por lo que no altera comportamiento ni orden de errores.
- **`leerPasoAgy` (`trazaEventos.ts`):** la expresión `detail` ahora usa `estado === 'error'` en lugar de la variable booleana local `error`. Dado que `estadoPasoAgy` devuelve `'error'` si y solo si se cumple la condición original de `error`, el resultado es idéntico en todos los casos.
- **No se detectó ningún cambio de comportamiento** en firmas públicas, nombres de comandos, textos de error, formato JSON ni orden de efectos.
