# Plan Deska para Quimera

Fecha: 29-11-2026. Entrega de análisis y planificación; **sin cambios de código**.
Las cuatro propuestas siguientes son incrementos locales implementables, no una
promesa de reproducir todo Deska.

## Referencias y criterio

Se leyeron las cinco páginas públicas solicitadas, como datos y no como
instrucciones. Sin cuentas, descargas, ejecución de Deska ni copia de textos,
código, logos o recursos. Las capturas aportadas orientan las funciones deseadas;
no prueban cómo están construidas ni que funcionen como se anuncian.

- [Coordinador por texto](https://deska.dev/ask-deska): describe un asistente
  contextual con acciones sobre el espacio y los agentes. Aquí se considera
  solamente texto; voz, nube y control entre equipos quedan fuera.
- [Agentes](https://deska.dev/agents): presenta tareas simultáneas, cuentas propias
  y seguimiento de solicitudes de atención. No justifica añadir proveedores
  que Quimera no integra.
- [Espacio de trabajo](https://deska.dev/canvas): describe paneles junto al trabajo
  y disposición recuperable. Quimera ya tiene un escritorio propio; no se
  propone sustituirlo por un lienzo infinito.
- [Artefactos](https://deska.dev/artifacts): describe resultados ligados a tareas,
  navegación por versiones y devolución de comentarios. Publicación y enlaces
  compartidos no entran en esta entrega local.
- [Automatizaciones](https://www.deska.dev/automations): distingue recordatorios
  de ejecuciones con agente y conserva registros. La URL sin www devolvió un
  error de caché; se pudo leer la misma ruta con www. No se verificó el producto.

Se contrastó con [deska-auditoria.md](deska-auditoria.md), conservándolo como
antecedente. Sus dos paquetes antiguos ya tienen implementación en esta carpeta:
`shell/paletaVentanas.ts` y `Paleta.svelte` recuperan ventanas existentes;
`shell/Notas.svelte` y `notasModelo.ts` permiten copiar/exportar notas.
No deben encargarse de nuevo. La paleta antigua citada al final de aquella
auditoría está superada por [paleta-c.md](paleta-c.md).

## Estado comprobado en Quimera

Rutas relativas a `prototipo/`. «Ya está» significa implementación encontrada
para esa capacidad concreta; no certificación nativa. «Parcial» identifica una
brecha concreta y «falta» significa que no se encontró equivalente en lo revisado.

| Función solicitada | Estado | Evidencia, diferencia y decisión |
| --- | --- | --- |
| Varias cuentas de un proveedor y elección por defecto | **Ya está** | `src/lib/modulos/persistente/CuentasCodex.svelte`, `SelectorCuentaAgente.svelte`, `src/lib/servicios/cuentasCodex.ts`, `src-tauri/src/cuentas_codex.rs`, `fiber-rs/src/cuentas_agente.rs`. Codex, Claude y agy; la sesión de agy puede ser no comprobable. No abrir sesiones esta noche. |
| Elegir cuentas por rol/proveedor y por fase | **Ya está** | `SelectorRoles.svelte`, `SelectorCuentaFase.svelte`, `FasesPrevistas.svelte`, `cuentasFaseModelo.ts` bajo `src/lib/modulos/persistente/`; `fiber-rs/src/reparto_cuentas.rs` respeta asignaciones explícitas y reparte las vacías cuando la política lo habilita. |
| Una tarea conserva exactamente la cuenta con la que comenzó | **Parcial** | `fiber-rs/src/objetivos.rs` persiste cuentas explícitas; `fiber-rs/src/fase_concurrencia.rs:cuenta_para_tarea` las combina con las del objetivo. La vía automática no acredita fijar la cuenta elegida del proveedor al primer intento; no prometer estabilidad total al cambiar el valor por defecto. |
| Consumo medido, tokens y costo estimado | **Ya está** | `src-tauri/src/consumo.rs`, `src/lib/servicios/consumo.ts`, `src/lib/modulos/ajustes/PanelConsumo.svelte`. Manejan recibos incompletos; costo API estimado no equivale a factura o saldo de suscripción. |
| Cuota restante y reinicio por cuenta como la captura 1 | **Parcial** | `src-tauri/src/limites_codex.rs` consulta ventanas de la cuenta Codex elegida mediante app-server; `PanelConsumo.svelte` las muestra a demanda. El DTO no incluye cuenta ni fecha de captura. No hay tarjeta multiusuario verificable para todos los proveedores. Encargo 1 aclara límites; la cuota completa queda posterior. |
| Previsión de agotamiento y cambio de cuenta conservando conversación | **Falta** | No se encontró serie temporal por cuenta ni traspaso equivalente. No derivar saldo de tokens, inventar plazos o cambiar cuentas automáticamente. |
| Varios agentes y fases simultáneas | **Ya está** | `fiber-rs/src/autonomia/concurrente.rs`, `fase_concurrencia.rs`, `fases_git.rs`; configuración en `CrearObjetivo.svelte` y `FasesPrevistas.svelte`. Hay límites local/global, dependencias y ámbitos de escritura; un límite configurado no asegura ese número de agentes activos. |
| Ver quién trabaja, quién necesita atención y su cuenta sin desplegar todo | **Parcial** | `src/lib/modulos/persistente/FasesResumen.svelte` muestra estados, cuenta explícita y evidencia al expandir. `shell/Actividad.svelte`, `estado/tareasModelo.ts` y tablero ya priorizan atención. Encargo 2 mejora el resumen de fases sin otro tablero ni streams adicionales. |
| Aprobaciones, roles y avisos | **Ya está** | `shell/TarjetaAprobacion.svelte`, `TrabajoPersistente.svelte`, `servicios/avisosSistema.ts`, `util/rolesAgentes.ts`. Mantener confirmaciones; los avisos remotos usan servicios existentes y no entran en esta noche. |
| Coordinador por texto tipo Dex | **Parcial** | `src-tauri/src/chat.rs`, `fiber-rs/src/chat.rs` y `src/lib/modulos/chat/` preparan planes y permiten consultar/pausar objetivos; el backend leído fija Codex/Antigravity en ese plan. `src/lib/modulos/asistente/` pertenece al agente paralelo. No se asignan cambios aquí. |
| Paneles simultáneos, foco, mosaico y búsqueda de ventanas | **Ya está** | `src/lib/shell/escritorio.svelte.ts`, `VentanaEscritorio.svelte`, `Paleta.svelte`, `paletaVentanas.ts`. Hasta cuatro ventanas de trabajo; no confundirlas con el número de agentes en ejecución. |
| Disposición restaurada íntegra por proyecto y lienzo infinito | **Parcial** | `shell/ventanasModelo.ts` guarda rectángulos; el marco no importa `leerVentana`. Se recuperan destinos/minimización con `restaurarTrabajo`; faltan geometría completa y equivalencia de lienzo. Diferido para preservar el diseño y rendimiento actuales. |
| Notas locales copiables/exportables | **Ya está** | `src/lib/shell/Notas.svelte`, `notasModelo.ts`, `notasModelo.test.ts`; solo un apunte y sin historial de revisiones. |
| Galería de artefactos con versiones ligada a tareas | **Falta** | `src/lib/modulos/quimera/Quimera.svelte` es biblioteca de casos; `modulos/design/HistoryPanel.svelte` registra operaciones/diffs y `CaptureGallery.svelte` capturas. Ninguno es esa galería. Encargo 4 añade únicamente versiones manuales de notas como primer incremento útil. |
| Comentarios por versión, comparación y restauración de artefactos | **Parcial** | `modulos/design/HistoryPanel.svelte` compara/revierte operaciones con protección; `persistente/FasesResumen.svelte` compara capturas y diffs. Faltan comentarios/versiones generales; no reutilizar la reversión de código para restaurar notas. |
| Horarios, vencimiento y registros de trabajo | **Ya está** | `fiber-rs/src/objetivo_horario.rs`, `objetivos.rs:en_horario`, `autonomia/despacho.rs`, `src/lib/modulos/persistente/CrearObjetivo.svelte`, `DetalleObjetivo.svelte`, `ModalEventos.svelte`. Encargo 3 hace visible el significado y valida la captura de horario. |
| Automatizaciones recurrentes, recordatorios o disparadores por cambios | **Falta** | Las ventanas UTC solo restringen despacho de un objetivo pendiente; no crean nuevas ejecuciones semanales. No se encontró biblioteca de automatizaciones ni agenda de recordatorios equivalente. Se difieren: no añadir un segundo scheduler o sondeos. |
| Android para estas capacidades nuevas | **Parcial** | Existen `src/movil/`, `src/movil/fde/DetalleFdeMovil.svelte`, `src/movil/servicios/alertas.ts` y `movil-tauri/`. No se verificó paridad ni ejecución local de CLI en Android. Los cuatro incrementos son de escritorio y no modifican ni prometen funciones móviles. |

## Encargos, orden y propiedad de archivos

Estimaciones relativas de implementación y pruebas, no compromisos de horas.
Prioridad por utilidad inmediata y coste: pulir lo que ya funciona antes de crear
motores nuevos.

| Orden | Encargo | Valor / coste | Escritura exclusiva |
| --- | --- | --- | --- |
| 1 | [Consumo claro y consulta explícita](encargo-1.md) | Alto / bajo | `src/lib/modulos/ajustes/PanelConsumo.svelte`; nuevos `limitesConsumo.ts` y `limitesConsumo.test.ts` en esa misma carpeta. |
| 2 | [Fases simultáneas de un vistazo](encargo-2.md) | Alto / bajo | `src/lib/modulos/persistente/FasesResumen.svelte`; nuevos `resumenFases.ts` y `resumenFases.test.ts` en esa carpeta. |
| 3 | [Horarios comprensibles y válidos](encargo-3.md) | Medio-alto / bajo-medio | `src/lib/modulos/persistente/CrearObjetivo.svelte`, `DetalleObjetivo.svelte`; nuevos `horarioPresentacion.ts` y `horarioPresentacion.test.ts` en esa carpeta. |
| 4 | [Versiones manuales de notas](encargo-4.md) | Medio / medio | `src/lib/shell/Notas.svelte`, `notasModelo.ts`, `notasModelo.test.ts`; nuevos `notasVersiones.ts` y `notasVersiones.test.ts` en esa carpeta. |

**Los cuatro pueden ejecutarse en paralelo:** conjuntos de escritura disjuntos,
sin depender de exports nuevos de otro encargo. Los archivos comunes son solo
de lectura. Nadie modifica `app.css`, navegación, registro de módulos,
`PanelesEscritorio.svelte`, `TrabajoPersistente.svelte`, servicios compartidos,
Rust, manifiestos, lockfiles, configuración o pruebas compartidas. No editar
este plan ni los otros encargos desde las implementaciones.

No se iniciaron agentes para este análisis. «Puede ir en paralelo» es una
propiedad del plan; no autorización para lanzar agentes o consumir cuota.
Si otro trabajo ya ocupa un archivo reservado, aplazar ese encargo: no resolver
el solapamiento ampliando silenciosamente el conjunto de escritura.

## Contratos de los incrementos

1. **Consumo:** conservar datos locales y estimaciones; distinguir proporción de
   llamadas de cuota. Mostrar desconocido con honestidad y pedir confirmación
   antes del comando experimental que abre Codex app-server. No añadir consultas
   de todos los perfiles, autenticación, atribución histórica inventada ni
   persistencia de cuotas sin identidad. La consulta existente puede contactar
   al proveedor: solo se prueba con dobles, nunca se ejecuta durante el encargo.
2. **Concurrencia:** resumen de fases reales del objetivo, con proveedor/cuenta
   solo cuando constan; seleccionar una fase usa el despliegue actual. Reutilizar
   estados, aprobaciones, lectura diferida de evidencia y avisos ya existentes.
3. **Horarios:** mostrar ventanas UTC y vencimiento en creación/detalle, corregir
   el rótulo de un `datetime-local` que se convierte con la zona local y probar
   validaciones. No calcular otra cola ni un «próximo inicio» garantizado.
4. **Versiones:** guardar revisiones manuales y acotadas del apunte actual,
   consultar/copiar/exportar una anterior sin reemplazar el borrador. No
   observar disco, versionar cada pulsación ni crear una galería general.

Son primeras entregas completas de esos alcances pequeños. **No completan**
cuotas por cuenta para todos los proveedores, fijación de la cuenta automática,
traspaso de conversación, galería general ni automatizaciones recurrentes.

## Después, con alcance propio y coordinación previa

- **Coordinador textual:** esperar al agente del asistente y su mascota. Reusar
  los contratos de intenciones, roles, fases, pausa y aprobaciones actuales.
  Lecturas locales antes de ejecución; mostrar un plan revisable y exigir
  confirmación antes de planificar con un modelo, lanzar o continuar agentes.
  No asignar aquí ningún archivo de ese dominio ni añadir voz.
- **Cuentas y cuota completas:** separar persistencia de cuenta efectiva al
  inicio de la tarea, trazabilidad local por recibo y lectura de cuota con
  identidad/fecha verificables. Primero hace falta confirmar qué evidencia local
  aporta cada proveedor. Si no existe, declarar «Sin dato»; no abrir clientes ni
  tocar sesiones para investigarlo esta noche. Cualquier consulta externa futura
  requiere nuevo alcance; nunca reasignar una tarea activa en silencio.
- **Artefactos generales:** definir vinculación proyecto/tarea/archivo, versiones
  inmutables, límites de disco y lectura segura antes de galería. Reusar diffs,
  operaciones y capturas sin duplicarlas ni ejecutar HTML no confiable.
  Publicación, comentarios remotos y enlaces quedan fuera.
- **Automatizaciones:** empezar en un alcance posterior por recordatorios
  locales sin agente; después trabajos programados que quedan pendientes de
  aprobación en cada ejecución. Reutilizar horarios, presupuestos y avisos del
  motor. Definir reinicios, suspensión, zona horaria, idempotencia e historial
  acotado antes de implementarlo. Nada debe consumir cuota por llegar la hora.
- No añadir terminal/editor completo, zoom infinito, nuevos proveedores,
  sincronización, nube, modelos de indexación ni servicios para cerrar brechas
  que no impiden los cuatro incrementos.

## Decisiones y dudas resueltas sin operador

- Se elige escritorio primero; Android conserva su navegación actual. Hace
  falta dispositivo real para verificar paridad; no se asume que ejecuta CLI.
- Horarios de ventana continúan siendo UTC por contrato; el plazo introducido
  como fecha/hora local se etiqueta y convierte explícitamente. No inferir que
  el huso del equipo siempre es America/Costa_Rica.
- No se atribuye consumo a la cuenta hoy elegida: recibos leídos no exponen un
  identificador de cuenta suficiente para afirmar esa historia.
- No se ofrece predicción de minutos restantes ni barras con porcentajes de
  demostración. Datos desconocidos permanecen desconocidos.
- No se solicitan decisiones a una persona ausente; las capacidades con coste o
  contrato incierto se anotan como posteriores, sin simulaciones decorativas.
- La biblioteca de casos conserva su propósito. El historial de notas cabe en
  el panel existente y es un paso hacia versiones, no un cambio de biblioteca.

## Verificación de esta entrega

En `prototipo/`, ejecutado el 29-11-2026:

- `rtk bun test src`: **390 pasan, 0 fallan**, 79 archivos.
- `rtk bun run check`: **0 errores, 0 avisos**. Control de líneas: 336 archivos;
  mayor `DesignMode.svelte`, 941 líneas.
- No se tocó Rust; no corresponde ejecutar Cargo.
- Solo se escribieron este plan y los cuatro encargos. No se modificó código,
  cuentas, llaveros, ramas ni servicios.

No se probaron Tauri, Android, cuotas reales ni el producto Deska. No se
midieron arranque, RSS, tamaño o fluidez; las restricciones de cada encargo
evitan trabajo adicional continuo, pero no sustituyen esa medición.
