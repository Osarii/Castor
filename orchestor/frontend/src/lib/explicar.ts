import type { RunEvent } from "@/lib/api"

export type Gravedad = "info" | "exito" | "aviso" | "error"

export interface Explicacion {
  titulo: string        // una frase corta: qué pasó
  detalle: string       // por qué, en lenguaje llano (1-2 frases)
  queHacer?: string     // acción concreta, si la hay
  gravedad: Gravedad
  codigo?: string       // el código original, para "Detalles técnicos"
}

const CATALOGO: Record<string, { titulo: string; detalle: string; queHacer?: string; gravedad: Gravedad }> = {
  "ACCEPTANCE": { titulo: "Criterios de aceptación incompletos o no válidos", detalle: "La tarea debe especificar entre 1 y 16 criterios de aceptación en una lista.", gravedad: "error" },
  "ADVISORY_ONLY_REPAIR": { titulo: "Aviso menor en la auditoría", detalle: "El auditor sugirió ajustes menores, pero ninguno bloquea la aprobación de la misión.", queHacer: "Revisa las recomendaciones menores; no impiden continuar la misión.", gravedad: "aviso" },
  "AGENT_NOT_ALLOWED": { titulo: "Agente no autorizado para esta fase", detalle: "El agente seleccionado no tiene los permisos necesarios para actuar en esta etapa.", gravedad: "error" },
  "AGY_BINARY_DIGEST_MISMATCH": { titulo: "El ejecutable de Antigravity no coincide con el resumen esperado", detalle: "El binario descargado o configurado de Antigravity tiene una suma de verificación distinta a la esperada.", gravedad: "error" },
  "AGY_BINARY_DIR": { titulo: "Ubicación del binario de Antigravity no permitida", detalle: "La ruta del ejecutable de Antigravity se encuentra dentro del espacio de trabajo temporal.", gravedad: "error" },
  "AGY_EFFORT_INVALID": { titulo: "Nivel de esfuerzo de Antigravity no válido", detalle: "El nivel de esfuerzo configurado para Antigravity no es uno de los admitidos (low, medium, high, xhigh, max).", gravedad: "error" },
  "AGY_KEYCHAIN_OPTION": { titulo: "Opción de llavero de Antigravity no válida", detalle: "La opción de acceso al llavero de credenciales de Antigravity debe ser un valor booleano.", gravedad: "error" },
  "AGY_MODEL_INVALID": { titulo: "Modelo de Antigravity no válido", detalle: "El identificador del modelo especificado para Antigravity no cumple con el formato permitido.", gravedad: "error" },
  "AGY_MODE_INVALID": { titulo: "Modo de ejecución de Antigravity no válido", detalle: "El modo de operación seleccionado para Antigravity no está entre los modos permitidos.", gravedad: "error" },
  "AGY_PROMPT_INVALID": { titulo: "Instrucción de Antigravity no válida", detalle: "La instrucción o prompt enviado a Antigravity está vacío o supera la longitud máxima permitida.", gravedad: "error" },
  "AGY_SOURCE_DIGEST_MISMATCH": { titulo: "Código fuente de Antigravity alterado", detalle: "El archivo de origen de Antigravity no coincide con el resumen criptográfico registrado.", gravedad: "error" },
  "AGY_TIMEOUT_INVALID": { titulo: "Tiempo límite de Antigravity no válido", detalle: "El tiempo de espera asignado a Antigravity está fuera del rango permitido de 10 a 3600 segundos.", gravedad: "error" },
  "AGY_USER_CACHE_UNKNOWN": { titulo: "Ruta de caché de Antigravity no segura", detalle: "La carpeta de caché temporal de usuario de Antigravity no se encuentra en una ubicación del sistema reconocida.", gravedad: "error" },
  "AGY_WORKTREE": { titulo: "Espacio de trabajo de Antigravity no permitido", detalle: "La carpeta de trabajo asignada a Antigravity entra en conflicto con la raíz del sistema o la carpeta personal.", gravedad: "error" },
  "ALLOWED_PREFIXES": { titulo: "Rutas autorizadas fuera de los prefijos permitidos", detalle: "Las rutas declaradas para modificación no respetan los prefijos estipulados.", gravedad: "error" },
  "ALREADY_PREPARED": { titulo: "El entorno ya había sido preparado previamente", detalle: "No se permite volver a preparar un entorno de trabajo que ya está configurado.", gravedad: "error" },
  "API_UNREACHABLE": { titulo: "El servidor de Castor no responde", detalle: "No se pudo contactar con la API local de Castor. El proceso del servidor puede estar detenido.", queHacer: "Verifica que el servidor de Castor esté en ejecución en el puerto configurado.", gravedad: "error" },
  "APPLIED": { titulo: "Cambios integrados en el registro", detalle: "La integración del commit se completó y se registró formalmente en el almacén.", gravedad: "exito" },
  "APPROVED": { titulo: "Plan o propuesta aprobada", detalle: "La propuesta ha sido verificada y cuenta con la aprobación requerida.", gravedad: "exito" },
  "ASSIGNMENTS_REQUIRED_FOR_SEVERAL_IMPLEMENTERS": { titulo: "Asignación obligatoria cuando hay varios implementadores", detalle: "Cuando intervienen múltiples implementadores es indispensable definir el ámbito de cada uno.", gravedad: "error" },
  "ATTEMPT_STATE": { titulo: "Estado del intento no válido", detalle: "La transición de estado registrada para este intento no es coherente.", gravedad: "error" },
  "ATTESTED": { titulo: "Entorno verificado y atestiguado", detalle: "El entorno del proveedor superó las comprobaciones técnicas de certificación.", gravedad: "exito" },
  "AUDIT_BLOCK": { titulo: "Auditoría bloqueada por problemas críticos", detalle: "El auditor detectó problemas críticos o infracciones graves que impiden continuar con la misión.", queHacer: "Resuelve los problemas críticos detectados antes de continuar.", gravedad: "error" },
  "AUDIT_INPUT": { titulo: "Datos de entrada del auditor no válidos", detalle: "La tarea o intento suministrado al auditor no se encuentra en el estado esperado.", gravedad: "error" },
  "AUDIT_JSON_INVALID": { titulo: "Informe del auditor con formato no válido", detalle: "El auditor devolvió un informe que no cumple con el formato estructurado JSON esperado.", queHacer: "Verifica que el informe de auditoría cumpla con el formato JSON esperado.", gravedad: "error" },
  "AUDIT_NOT_PASSED": { titulo: "El auditor no aprobó el resultado", detalle: "El auditor no aprobó el resultado y se agotaron las reparaciones permitidas. Revisa sus hallazgos.", queHacer: "Revisa los hallazgos del auditor y corrige los problemas señalados.", gravedad: "error" },
  "AUDIT_PASS_WITH_FINDINGS": { titulo: "Auditoría aprobada con observaciones", detalle: "La solución fue aprobada aunque existen notas o mejoras sugeridas de carácter no bloqueante.", queHacer: "Consulta los hallazgos no bloqueantes para planificar mejoras futuras.", gravedad: "aviso" },
  "AUDIT_REPAIR_WITHOUT_FINDINGS": { titulo: "Petición de reparación sin problemas especificados", detalle: "El auditor solicitó reparar el código pero no listó ningún hallazgo concreto.", gravedad: "error" },
  "AUDIT_REQUIRED": { titulo: "Auditoría obligatoria pendiente", detalle: "La tarea requiere superar una auditoría independiente antes de proceder a la integración.", gravedad: "error" },
  "AUDIT_UNAVAILABLE": { titulo: "Auditor independiente no disponible", detalle: "El servicio del auditor independiente no respondió o no se pudo invocar para evaluar los cambios.", queHacer: "Verifica la configuración del auditor o vuelve a intentar la auditoría.", gravedad: "error" },
  "AUTHORIZATION_BINDING": { titulo: "Autorización no vinculada a la sesión actual", detalle: "El pase de autorización presentado no se corresponde con la sesión en curso.", gravedad: "error" },
  "AUTHORIZATION_CONSUMED": { titulo: "Autorización ya consumida anteriormente", detalle: "Este pase de autorización ya fue empleado en una ejecución previa y no puede reutilizarse.", gravedad: "error" },
  "AUTHORIZATION_REQUIRED": { titulo: "Operación pendiente de autorización", detalle: "Esta acción requiere que el operador o usuario confirme la autorización antes de proseguir.", gravedad: "error" },
  "AUTHORIZATION_REUSED": { titulo: "Reutilización de autorización no permitida", detalle: "No se permite reciclar una autorización previa para una nueva operación.", gravedad: "error" },
  "AUTHORIZED_FILES_MISMATCH": { titulo: "Archivos modificados difieren de los autorizados", detalle: "Los archivos tocados en el trabajo no coinciden con los que estaban autorizados.", gravedad: "error" },
  "AVAILABLE": { titulo: "Recurso disponible y listo", detalle: "El componente o proyecto se encuentra verificado y disponible para su uso.", gravedad: "info" },
  "AWAITING_APPROVAL": { titulo: "A la espera de aprobación", detalle: "La tarea se encuentra pausada aguardando la confirmación del operador.", gravedad: "info" },
  "AWAITING_INFERENCE_APPROVAL": { titulo: "A la espera de autorización para inferencia", detalle: "Se requiere el visto bueno del operador para iniciar las llamadas a modelos de IA.", gravedad: "info" },
  "BASE_ENTRY_TYPE": { titulo: "Tipo de entrada base de Git no válido", detalle: "El tipo de objeto en el árbol de Git no es un blob o commit reconocible.", gravedad: "error" },
  "BASE_SHA": { titulo: "Commit base de Git con formato incorrecto", detalle: "El identificador del commit base no cumple las normas de longitud o formato de Git.", gravedad: "error" },
  "BASE_TREE_FORMAT": { titulo: "Estructura del árbol base de Git no válida", detalle: "El formato del listado de objetos del commit base presenta anomalías estructurales.", gravedad: "error" },
  "BLOCKED": { titulo: "Ejecución bloqueada por política de seguridad", detalle: "El motor detuvo la ejecución preventiva porque una comprobación previa no fue superada.", gravedad: "error" },
  "BLOCKED_RECOVERY": { titulo: "Ejecución detenida pendiente de recuperación", detalle: "La tarea se detuvo en un estado que requiere asistencia o reintento por parte del operador.", gravedad: "error" },
  "BLOCKED_WITH_CAUSE": { titulo: "Operación bloqueada por incidencia previa", detalle: "La ejecución no puede continuar debido a un fallo o bloqueo anterior no resuelto.", gravedad: "error" },
  "BUDGET": { titulo: "Presupuesto de recursos no válido", detalle: "La definición de presupuesto de tiempo o llamadas no cumple con las restricciones exigidas.", gravedad: "error" },
  "BUILD_CONTEXT_PACK_INVALID": { titulo: "Paquete de contexto de compilación no válido", detalle: "La estructura del paquete de contexto de compilación no es un objeto válido.", gravedad: "error" },
  "CACHE_PATH": { titulo: "Ruta de directorio de caché no válida", detalle: "La ruta asignada al directorio de caché no cumple los estándares de seguridad.", gravedad: "error" },
  "CANCELLATION_UNCONFIRMED": { titulo: "Cancelación de procesos no confirmada", detalle: "No se pudo confirmar fehacientemente que todos los procesos hayan finalizado.", gravedad: "error" },
  "CANCELLED": { titulo: "Ejecución cancelada por el usuario", detalle: "La misión fue cancelada por el operador o usuario antes de terminar.", queHacer: "Vuelve a enviar la orden si deseas ejecutarla de nuevo.", gravedad: "aviso" },
  "CANDIDATE_CHANGED_DURING_AUDIT": { titulo: "Los archivos cambiaron durante la auditoría", detalle: "El código del candidato fue modificado mientras el auditor estaba examinándolo.", queHacer: "Asegúrate de que los archivos permanezcan intactos durante la auditoría.", gravedad: "error" },
  "CANDIDATE_CHANGED_DURING_TESTS": { titulo: "Los archivos cambiaron durante las pruebas", detalle: "El código del candidato fue modificado mientras las pruebas estaban ejecutándose.", queHacer: "Evita modificar archivos mientras se están ejecutando las pruebas.", gravedad: "error" },
  "CANDIDATE_DIRTY_AFTER_INSTALL": { titulo: "Espacio de trabajo sucio tras instalar dependencias", detalle: "El proceso de instalación de dependencias dejó cambios sin confirmar en archivos controlados por Git.", queHacer: "Asegúrate de que la instalación de dependencias no modifique archivos no ignorados.", gravedad: "error" },
  "CANDIDATE_NOT_IMMUTABLE": { titulo: "El espacio de trabajo cambió durante la verificación", detalle: "Los archivos del candidato se modificaron mientras se estaban realizando las pruebas o la auditoría.", queHacer: "Asegúrate de que ningún proceso externo modifique el código durante la verificación.", gravedad: "error" },
  "CANDIDATE_SOURCE_CHANGED": { titulo: "El código de origen cambió durante la preparación", detalle: "El árbol de archivos original sufrió alteraciones externas mientras se preparaba el candidato.", gravedad: "error" },
  "CLAUDE_PROFILE_PATH": { titulo: "Ruta del perfil de Claude no permitida", detalle: "El directorio de perfil de Claude se encuentra fuera de la ubicación aislada designada.", gravedad: "error" },
  "CLAUDE_SCHEMA_REQUIRED": { titulo: "Respuesta de Claude sin esquema requerido", detalle: "La salida generada por Claude no incluyó la estructura o esquema de datos obligatorio.", gravedad: "error" },
  "CLAUDE_USER_CACHE_UNKNOWN": { titulo: "Carpeta de caché de Claude no reconocida", detalle: "La ruta de almacenamiento temporal de Claude no pertenece a las ubicaciones del sistema admitidas.", gravedad: "error" },
  "CLEANUP_FAILED": { titulo: "Limpieza de recursos temporales fallida", detalle: "No se pudieron eliminar todos los archivos o entornos temporales al culminar la tarea.", gravedad: "error" },
  "CLIENT_REQUIRED": { titulo: "Cliente autorizado requerido", detalle: "La operación necesita un cliente conectado e identificado ante el servidor.", queHacer: "Conecta un cliente autorizado para interactuar con el servidor.", gravedad: "error" },
  "CODEX_DANGER_FULL_ACCESS_OUTSIDE_PROFILE": { titulo: "Codex solicitó acceso no seguro al sistema", detalle: "Codex solicitó acceso amplio al sistema de archivos fuera de su perfil delimitado.", queHacer: "Restringe el acceso de Codex únicamente a su perfil autorizado.", gravedad: "error" },
  "CODEX_HOME_NOT_ISOLATED": { titulo: "Carpeta de Codex no aislada del sistema", detalle: "El directorio personal o de configuración de Codex no está aislado del sistema principal.", queHacer: "Configura una carpeta aislada para el perfil de Codex.", gravedad: "error" },
  "CODEX_STARTUP_DENIED": { titulo: "Inicio de Codex denegado por seguridad", detalle: "El motor rechazó el arranque de Codex porque la configuración del entorno no cumplía las restricciones de contención.", queHacer: "Verifica que el entorno de ejecución de Codex tenga los permisos necesarios.", gravedad: "error" },
  "COMMAND": { titulo: "Orden o argumentos no permitidos", detalle: "La llamada contiene comandos o argumentos fuera de la lista de órdenes autorizadas.", gravedad: "error" },
  "COMPLETED": { titulo: "Ejecución completada con éxito", detalle: "La operación finalizó todas sus etapas sin que se reportaran errores.", gravedad: "exito" },
  "CONCURRENT_LAUNCH": { titulo: "Lanzamiento concurrente detectado", detalle: "Ya existe una corrida en marcha en este espacio de trabajo; no se permiten ejecuciones solapadas.", gravedad: "error" },
  "CONCURRENT_MODIFICATION": { titulo: "Modificación concurrente de archivos", detalle: "Se detectaron cambios simultáneos en los archivos mientras el motor estaba procesándolos.", gravedad: "error" },
  "CONFIRMED": { titulo: "Operación confirmada en el registro", detalle: "La operación fue certificada y registrada en el historial del motor.", gravedad: "exito" },
  "CONFLICTING_RECEIPT": { titulo: "Recibo digital en conflicto", detalle: "El comprobante digital aportado choca con otro registro existente en el almacén.", gravedad: "error" },
  "CONTEXT_BUDGET": { titulo: "Presupuesto de contexto excedido", detalle: "El volumen de texto o tokens acumulado en el contexto supera el tope permitido.", gravedad: "error" },
  "CONTEXT_FROM_PHASES_WITHOUT_DEPENDENCY": { titulo: "Contexto requerido de fases sin dependencia", detalle: "Una fase intentó leer contexto de otra fase sin haber declarado una dependencia previa.", gravedad: "error" },
  "CONTEXT_INCLUDE": { titulo: "Inclusión de contexto no permitida", detalle: "La directiva de inclusión de archivos en el contexto no cumple con las restricciones de seguridad.", gravedad: "error" },
  "CONTEXT_MAX_BYTES": { titulo: "Límite de bytes de contexto superado", detalle: "El tamaño total de los archivos incorporados al contexto excede el máximo permitido.", gravedad: "error" },
  "COUNT": { titulo: "Conteo de elementos fuera de rango", detalle: "El número de asignaciones o elementos no se ajusta a los límites establecidos.", gravedad: "error" },
  "CROSS_PHASE_OVERLAP": { titulo: "Solapamiento entre distintas fases", detalle: "Se detectó que dos fases independientes intentan escribir sobre los mismos archivos.", gravedad: "error" },
  "CWD_ESCAPE": { titulo: "Intento de escape del directorio de trabajo", detalle: "La ruta física del comando intentó acceder a ubicaciones fuera de la carpeta autorizada.", gravedad: "error" },
  "DEPENDENCIES": { titulo: "Lista de dependencias de la tarea no válida", detalle: "Las dependencias de la tarea deben especificarse como un arreglo de identificadores.", gravedad: "error" },
  "DEPENDENCY_CONTAINMENT_UNPROVEN": { titulo: "Entorno no verificado para instalar dependencias", detalle: "El motor no pudo verificar que el aislamiento fuera seguro antes de instalar paquetes.", gravedad: "error" },
  "DEPENDENCY_CYCLE": { titulo: "Dependencia circular detectada", detalle: "Se encontró un ciclo de referencias cruzadas entre los paquetes del proyecto.", gravedad: "error" },
  "DEPENDENCY_INSTALL_FAILED": { titulo: "Falló la instalación de dependencias", detalle: "falló la instalación de dependencias: el gestor de paquetes no pudo instalar los paquetes requeridos en el entorno de trabajo.", queHacer: "Revisa el registro de instalación de npm para identificar paquetes conflictivos o faltantes.", gravedad: "error" },
  "DEPENDENCY_INSTALL_TIMEOUT_INVALID": { titulo: "Tiempo límite de dependencias no válido", detalle: "El tiempo de espera especificado para la instalación de dependencias no es un entero válido.", gravedad: "error" },
  "DEPENDENCY_LOCKFILE_MUTATED": { titulo: "El archivo de dependencias fue alterado", detalle: "La instalación modificó package.json o package-lock.json inesperadamente.", queHacer: "Restaura el lockfile original o actualízalo limpiamente con npm install.", gravedad: "error" },
  "DEPENDENCY_LOCKFILE_REQUIRED": { titulo: "Falta el archivo de bloqueo de dependencias", detalle: "El motor requiere un archivo package-lock.json consistente en la raíz para garantizar versiones reproducibles.", queHacer: "Genera y añade el archivo package-lock.json al repositorio antes de continuar.", gravedad: "error" },
  "DEPENDENCY_NODE_MODULES_NOT_IGNORED": { titulo: "La carpeta node_modules no está ignorada en Git", detalle: "La carpeta node_modules debe figurar en el archivo .gitignore del repositorio.", queHacer: "Añade node_modules/ al archivo .gitignore del proyecto.", gravedad: "error" },
  "DEPENDENCY_PROFILE_PATH": { titulo: "Perfil de dependencias fuera de la zona segura", detalle: "La ruta de instalación de dependencias apunta a un directorio no permitido del sistema.", gravedad: "error" },
  "DEPENDENCY_REQUEST": { titulo: "Petición de dependencia no válida", detalle: "El formato de la solicitud de instalación de paquetes es incorrecto o está vacío.", gravedad: "error" },
  "DEPENDENCY_REQUESTS": { titulo: "Lista de peticiones de dependencias vacía o incorrecta", detalle: "La lista de paquetes solicitados no contiene elementos válidos para procesar.", gravedad: "error" },
  "DETECTED": { titulo: "Herramienta detectada en el sistema", detalle: "La herramienta o CLI fue localizada e identificada correctamente en el PATH.", gravedad: "info" },
  "DISCOVERY_FAILED": { titulo: "Detección de herramienta fallida", detalle: "No se pudo localizar el binario ni verificar su versión en el sistema.", gravedad: "error" },
  "DISPATCHED": { titulo: "Orden despachada al agente", detalle: "La tarea ha sido asignada y enviada al proceso del agente para su ejecución.", gravedad: "info" },
  "DISPATCHER_REQUIRED": { titulo: "Despachador de tareas no disponible", detalle: "Es necesario contar con un despachador activo para coordinar el trabajo de los agentes.", gravedad: "error" },
  "DISPOSABLE_BOUNDARY": { titulo: "Límite del entorno desechable vulnerado", detalle: "La operación intentó interactuar con ubicaciones fuera del entorno desechable asignado.", gravedad: "error" },
  "DUPLICATE_DEPENDENCY": { titulo: "Dependencia duplicada en la configuración", detalle: "La misma dependencia fue declarada más de una vez en la lista de requerimientos.", gravedad: "error" },
  "DUPLICATE_ID": { titulo: "Identificador duplicado detectado", detalle: "Se encontró un identificador repetido en la definición de tareas o fases.", gravedad: "error" },
  "DUPLICATE_IMPLEMENTER": { titulo: "Implementador asignado por duplicado", detalle: "El mismo agente implementador no puede tener múltiples asignaciones simultáneas en la fase.", gravedad: "error" },
  "DUPLICATE_PATH": { titulo: "Ruta de archivo duplicada", detalle: "La misma ruta de archivo figura más de una vez en la lista de rutas autorizadas.", gravedad: "error" },
  "EMPTY": { titulo: "Dato o contenido vacío", detalle: "El campo o respuesta recibida no contiene datos utilizables.", gravedad: "error" },
  "EMPTY_EXPORTS": { titulo: "Módulo sin exportaciones utilizables", detalle: "El archivo de código analizado no exporta ninguna función o componente utilizable.", gravedad: "error" },
  "ESCALATED": { titulo: "Incidencia escalada a supervisión", detalle: "La tarea encontró un bloqueo que requiere la atención directa del supervisor o del operador.", gravedad: "error" },
  "EVIDENCE_DETAIL": { titulo: "Detalle de evidencia incompleto", detalle: "El informe de evidencia carece de información requerida para certificar la corrida.", gravedad: "error" },
  "EXECUTABLE_IDENTITY": { titulo: "Identidad del ejecutable no certificada", detalle: "No se pudo comprobar la identidad o el hash criptográfico del archivo ejecutable.", gravedad: "error" },
  "EXECUTION_NOT_ACTIVE": { titulo: "No hay una ejecución activa", detalle: "Se intentó enviar una acción o comando pero no existe ninguna ejecución en curso.", gravedad: "error" },
  "EXTERNAL_RUN_REPORTED": { titulo: "Corrida externa comunicada al motor", detalle: "Se registró la notificación de una ejecución completada fuera del entorno local.", gravedad: "info" },
  "FAILED": { titulo: "Ejecución finalizada con errores", detalle: "La corrida concluyó sin superar los criterios de verificación exigidos.", gravedad: "error" },
  "FILES_ARRAY_REQUIRED": { titulo: "Lista de archivos obligatoria ausente", detalle: "La especificación exige proporcionar un arreglo con los nombres de los archivos.", gravedad: "error" },
  "FILE_TOO_LARGE": { titulo: "Archivo demasiado voluminoso", detalle: "El tamaño del archivo excede el límite máximo fijado por la política del sistema.", gravedad: "error" },
  "FIXTURE_PLAN_INVALID": { titulo: "Plan de pruebas predefinido no válido", detalle: "El plan precargado para pruebas de desarrollo contiene errores estructurales.", gravedad: "error" },
  "GIT_ARGS": { titulo: "Argumentos del comando de Git no permitidos", detalle: "Se pasaron argumentos o banderas no autorizadas en la llamada al comando de Git.", gravedad: "error" },
  "GIT_BINARY": { titulo: "Ejecutable de Git no encontrado o no válido", detalle: "El archivo binario de Git especificado no existe o no es un ejecutable regular.", gravedad: "error" },
  "GIT_FAILED": { titulo: "Fallo al ejecutar la operación de Git", detalle: "El comando interno de Git terminó con error durante la preparación del repositorio.", gravedad: "error" },
  "GIT_IDENTITY": { titulo: "Identidad de usuario de Git no válida", detalle: "La configuración de nombre y correo electrónico de Git no cumple las reglas de formato.", gravedad: "error" },
  "GIT_METADATA_TAMPERED": { titulo: "Metadatos de Git alterados externamente", detalle: "La estructura interna del directorio .git presenta incoherencias o cambios no autorizados.", gravedad: "error" },
  "GIT_OPTIONS": { titulo: "Opciones de configuración de Git no permitidas", detalle: "Las opciones adicionales suministradas a Git contienen valores fuera de la directiva.", gravedad: "error" },
  "GIT_SHA": { titulo: "Identificador de commit de Git no válido", detalle: "La referencia SHA del commit no cumple con el formato hexadecimal de Git.", gravedad: "error" },
  "GLOBAL_LAUNCH_LOCKED": { titulo: "Lanzamiento global bloqueado temporalmente", detalle: "El motor impide iniciar una nueva misión mientras otra operación global está bloqueando los recursos del sistema.", gravedad: "error" },
  "GRAVITY_CODEX_MANIFEST_UNREADABLE": { titulo: "Manifiesto de Gravity hacia Codex ilegible", detalle: "No se pudo leer el archivo de configuración del flujo de ejecución conjunta entre Gravity y Codex.", gravedad: "error" },
  "GRAVITY_CODEX_S0_REQUIRED": { titulo: "Flujo Gravity hacia Codex requiere misión previa", detalle: "Para ejecutar el flujo combinado es obligatorio disponer de la misión de arranque S0 verificada.", gravedad: "error" },
  "HOST_VERIFICATION_FAILED": { titulo: "Comprobación de seguridad del anfitrión fallida", detalle: "El equipo no superó los requisitos de seguridad necesarios para la ejecución aislada.", gravedad: "error" },
  "HUMAN_APPROVAL_REQUIRED": { titulo: "Aprobación humana obligatoria", detalle: "Esta acción exige la confirmación expresa de una persona para poder continuar.", gravedad: "error" },
  "IMPLEMENTERS": { titulo: "Lista de implementadores no válida", detalle: "La especificación de agentes implementadores no tiene un formato válido.", gravedad: "error" },
  "IMPLEMENTERS_MISMATCH": { titulo: "Discrepancia en la lista de implementadores", detalle: "Los implementadores asignados difieren de los comprometidos en la propuesta.", gravedad: "error" },
  "IMPLEMENTER_CONTAINMENT_UNPROVEN": { titulo: "No se pudo comprobar que el entorno fuera seguro", detalle: "No se pudo comprobar que el agente implementador dispusiera de una red segura y aislada, así que el motor no lo lanzó. Suele pasar si el equipo se suspendió o se cortó la conexión.", queHacer: "Comprueba tu conexión de red o si el equipo entró en suspensión y vuelve a enviar la orden.", gravedad: "error" },
  "IMPLEMENTER_INCOMPLETE": { titulo: "El implementador no generó los archivos requeridos", detalle: "El agente implementador terminó sin escribir sus archivos; se reparará sin gastar una auditoría.", queHacer: "Permite que la fase de reparación genere los archivos pendientes.", gravedad: "aviso" },
  "IMPLEMENTER_NETWORK_PROFILE_MISMATCH": { titulo: "Perfil de red del implementador no coincidente", detalle: "La configuración de red del implementador discrepa de la directiva de seguridad.", gravedad: "error" },
  "IMPLEMENTER_PROFILE_PATH": { titulo: "Ruta de perfil del implementador no autorizada", detalle: "La ubicación del perfil del implementador se encuentra fuera del área permitida.", gravedad: "error" },
  "IMPLEMENTER_SCOPE_VIOLATION": { titulo: "El implementador modificó archivos no asignados", detalle: "El agente implementador tocó archivos fuera de los límites de alcance que tenía autorizados.", queHacer: "Restringe las modificaciones del implementador a las rutas asignadas a su fase.", gravedad: "error" },
  "IMPLEMENTER_WITHOUT_ASSIGNMENT": { titulo: "Implementador sin tareas asignadas", detalle: "Se incluyó a un implementador en la fase pero no se le asignó ningún archivo para editar.", gravedad: "error" },
  "INFERENCE_AUTHORIZATION_REQUIRED": { titulo: "Llamadas a modelos requieren autorización", detalle: "Se requiere aprobación previa antes de habilitar las peticiones a la API del modelo.", gravedad: "error" },
  "INFERENCE_DISABLED": { titulo: "Llamadas a modelos desactivadas", detalle: "La ejecución de inferencia hacia proveedores de IA está desactivada en este entorno.", gravedad: "aviso" },
  "INTEGRATING": { titulo: "Integrando cambios en el repositorio", detalle: "El motor está aplicando los cambios aprobados en la rama principal.", gravedad: "info" },
  "INTEGRATION_REQUIRED": { titulo: "Integración obligatoria pendiente", detalle: "La tarea debe integrarse formalmente antes de permitir el inicio de fases posteriores.", gravedad: "error" },
  "INTEGRATION_SCOPE": { titulo: "Alcance de integración no coincidente", detalle: "Los archivos que se pretenden integrar no concuerdan con los aprobados.", gravedad: "error" },
  "INTEGRATION_SHA": { titulo: "Commit de integración con formato no válido", detalle: "El identificador del commit resultante de la integración no es un hash válido.", gravedad: "error" },
  "INVALID_APPROVAL": { titulo: "Comprobante de aprobación no válido", detalle: "La firma o formato del recibo de aprobación no pudo ser validado.", gravedad: "error" },
  "INVALID_CANDIDATE_SHA": { titulo: "Identificador de candidato no válido", detalle: "El código SHA que identifica al candidato de cambios tiene un formato incorrecto.", gravedad: "error" },
  "INVALID_ID": { titulo: "Identificador con formato no válido", detalle: "El identificador suministrado no cumple las reglas de nomenclatura esperadas.", gravedad: "error" },
  "INVALID_JSON": { titulo: "Sintaxis JSON no válida", detalle: "El texto analizado no corresponde a un documento JSON sintácticamente correcto.", gravedad: "error" },
  "INVALID_LOCKFILE": { titulo: "Archivo de dependencias bloqueadas corrupto", detalle: "El contenido del archivo package-lock.json presenta daños o una estructura ilegible.", gravedad: "error" },
  "INVALID_PATH": { titulo: "Ruta de archivo no permitida", detalle: "La ruta indicada contiene caracteres no válidos o intenta acceder a ubicaciones restringidas.", gravedad: "error" },
  "INVALID_PLAN_SHA": { titulo: "Suma del plan de trabajo no válida", detalle: "El resumen criptográfico del plan no concuerda con la versión autorizada.", gravedad: "error" },
  "INVALID_PREFIX": { titulo: "Prefijo de ruta no permitido", detalle: "La ruta especificada no comienza con ninguno de los prefijos autorizados en el proyecto.", gravedad: "error" },
  "INVALID_RECEIPT": { titulo: "Recibo digital no válido", detalle: "El recibo criptográfico de la operación no pudo ser verificado por el motor.", gravedad: "error" },
  "INVALID_SHA": { titulo: "Resumen SHA no válido", detalle: "El hash criptográfico proporcionado no tiene la longitud o caracteres hexadecimales correctos.", gravedad: "error" },
  "INVALID_SOURCE": { titulo: "Fuente de datos no válida", detalle: "El origen de datos especificado no es reconocible o no cumple las garantías de seguridad.", gravedad: "error" },
  "INVALID_STATUS": { titulo: "Estado no compatible con la transición", detalle: "El estado actual del componente no admite la operación solicitada.", gravedad: "error" },
  "INVALID_TASK_APPROVAL": { titulo: "Aprobación de la tarea no válida", detalle: "El certificado de aprobación de la tarea no contiene las firmas obligatorias.", gravedad: "error" },
  "INVALID_VALUE": { titulo: "Valor fuera del rango permitido", detalle: "El dato proporcionado no se ajusta al tipo o rango de valores esperado.", gravedad: "error" },
  "INVOCATION": { titulo: "Parámetros de llamada al modelo no válidos", detalle: "La estructura de la petición enviada al proveedor de IA no cumple las especificaciones.", gravedad: "error" },
  "ISOLATION_UNAVAILABLE": { titulo: "Mecanismo de aislamiento no disponible", detalle: "El sistema no dispone del entorno de aislamiento o contenedor requerido para ejecutar de forma segura.", queHacer: "Instala o activa el mecanismo de aislamiento requerido en el sistema.", gravedad: "error" },
  "JOURNAL_INVALID": { titulo: "Libro de registro de eventos corrupto", detalle: "El archivo de registro histórico de eventos presenta incoherencias o daños en el formato.", gravedad: "error" },
  "JOURNAL_TERMINAL": { titulo: "Libro de eventos en estado terminal", detalle: "El registro histórico ha concluido y no admite añadir nuevos eventos a esta sesión.", gravedad: "error" },
  "LIVE_EXECUTION_DISABLED": { titulo: "Ejecución en vivo deshabilitada", detalle: "El motor está configurado en modo seguro o simulado y no permite ejecuciones en vivo.", queHacer: "Activa la ejecución en vivo en la configuración para permitir corridas reales.", gravedad: "aviso" },
  "MAX_PHASES": { titulo: "Límite máximo de fases superado", detalle: "La planificación excede el número máximo de fases permitidas por el motor.", gravedad: "error" },
  "MAX_PROVIDER_INVOCATIONS": { titulo: "Límite de invocaciones del proveedor alcanzado", detalle: "Se llegó al número máximo de llamadas permitidas para este agente en la tarea.", gravedad: "error" },
  "MAX_REPAIRS": { titulo: "Límite de reparaciones alcanzado", detalle: "Se agotó el número máximo de ciclos de corrección permitidos para esta fase.", gravedad: "error" },
  "MAX_TOTAL_INVOCATIONS": { titulo: "Límite total de invocaciones alcanzado", detalle: "Se alcanzó el número máximo acumulado de llamadas a los modelos en esta misión.", queHacer: "Aumenta el límite global de invocaciones o haz que los agentes actúen en menos pasos.", gravedad: "error" },
  "MISSING_DEPENDENCY": { titulo: "Falta una dependencia requerida", detalle: "No se encontró un paquete o biblioteca indispensable para completar la operación.", gravedad: "error" },
  "MISSING_ID": { titulo: "Identificador obligatorio ausente", detalle: "El registro o mensaje carece del identificador requerido por el protocolo.", gravedad: "error" },
  "MISSING_KEYS": { titulo: "Propiedades obligatorias ausentes en el objeto", detalle: "El objeto de datos carece de una o varias claves indispensables.", gravedad: "error" },
  "MISSION_ACCEPTANCE_REQUIRED": { titulo: "Criterios de aceptación obligatorios ausentes", detalle: "La definición de la misión debe incluir al menos un criterio de aceptación comprobable.", gravedad: "error" },
  "ORCH_ERR_BUDGET_EXHAUSTED": { titulo: "Presupuesto de ejecución agotado", detalle: "La tarea consumió el límite de tiempo o invocaciones asignado para el entorno sin poder concluir.", queHacer: "Incrementa el presupuesto de tiempo o invocaciones configurado.", gravedad: "error" },
  "MISSION_BUDGET_EXHAUSTED": { titulo: "Presupuesto total de la misión agotado", detalle: "Se superó el límite global de invocaciones o tiempo fijado para toda la misión.", queHacer: "Revisa el alcance de la misión o incrementa el presupuesto total asignado.", gravedad: "error" },
  "MISSION_CODEX_HOME_REQUIRED": { titulo: "Directorio aislado de Codex obligatorio", detalle: "Para ejecutar la misión es obligatorio configurar una carpeta aislada para Codex.", gravedad: "error" },
  "MISSION_DISABLED": { titulo: "Modo de misión deshabilitado", detalle: "El modo de misión se encuentra desactivado en la configuración actual del motor.", queHacer: "Habilita la misión en la configuración antes de lanzarla.", gravedad: "error" },
  "MISSION_IMPLEMENTERS": { titulo: "Lista de implementadores de la misión no válida", detalle: "La especificación de los agentes implementadores no tiene un formato válido.", gravedad: "error" },
  "MISSION_IMPLEMENTERS_INVALID": { titulo: "Configuración de implementadores no válida", detalle: "Uno o varios agentes implementadores indicados no están admitidos en el motor.", gravedad: "error" },
  "MISSION_IMPLEMENTER_INVALID": { titulo: "Agente implementador no válido", detalle: "El agente asignado para la implementación de la misión no está reconocido.", gravedad: "error" },
  "MISSION_INVOCATIONS_INVALID": { titulo: "Límite de invocaciones de la misión no válido", detalle: "El límite de invocaciones debe ser un número entero positivo dentro del rango.", gravedad: "error" },
  "MISSION_JSON_INVALID": { titulo: "Configuración de la misión no válida", detalle: "El archivo mission.json contiene errores de sintaxis o propiedades obligatorias no definidas.", queHacer: "Comprueba la sintaxis y los campos obligatorios del archivo mission.json.", gravedad: "error" },
  "MISSION_MANIFEST_BASE_MISMATCH": { titulo: "Commit base del manifiesto no coincide", detalle: "El commit base indicado en el manifiesto no concuerda con el repositorio local.", gravedad: "error" },
  "MISSION_MANIFEST_CONFIG_CONFLICT": { titulo: "Conflicto de configuración en la misión", detalle: "Las opciones del manifiesto de la misión chocan con la configuración del motor.", gravedad: "error" },
  "MISSION_MANIFEST_INVALID": { titulo: "Estructura del manifiesto de misión no válida", detalle: "El manifiesto de la misión no contiene los campos obligatorios o presenta errores.", gravedad: "error" },
  "MISSION_MANIFEST_OBJECTIVE_MISMATCH": { titulo: "Objetivo del manifiesto no concuerda", detalle: "El objetivo especificado en el manifiesto no coincide con la orden encomendada.", gravedad: "error" },
  "MISSION_MANIFEST_PROJECT_MISMATCH": { titulo: "Proyecto del manifiesto no coincide", detalle: "El proyecto indicado en el manifiesto de la misión no corresponde al proyecto actual.", gravedad: "error" },
  "MISSION_MANIFEST_TEST_COMMAND_MISMATCH": { titulo: "Comando de pruebas del manifiesto incompatible", detalle: "El comando de pruebas indicado en el manifiesto no concuerda con el del proyecto.", gravedad: "error" },
  "MISSION_MANIFEST_UNREADABLE": { titulo: "Archivo de manifiesto de misión ilegible", detalle: "No se pudo acceder o leer el archivo que contiene el manifiesto de la misión.", gravedad: "error" },
  "MISSION_NO_CHANGES": { titulo: "La misión culminó sin realizar cambios", detalle: "Los agentes completaron su turno pero no generaron modificaciones en el repositorio.", gravedad: "error" },
  "MISSION_REPAIRS_INVALID": { titulo: "Número de reparaciones de la misión no válido", detalle: "El límite de ciclos de reparación debe ser un número entero mayor o igual a cero.", gravedad: "error" },
  "MISSION_S0_INVALID": { titulo: "Misión de arranque inicial no válida", detalle: "La configuración de la misión previa S0 no cumple las condiciones requeridas.", gravedad: "error" },
  "MISSION_S0_REQUIRED": { titulo: "Misión fundacional requerida", detalle: "Se necesita completar la misión base S0 antes de habilitar esta funcionalidad.", queHacer: "Configura la misión base S0 antes de iniciar esta operación.", gravedad: "error" },
  "MISSION_TEST_CONTRACT_NOT_ISOLATABLE": { titulo: "El contrato de pruebas no se puede aislar", detalle: "Las pruebas de la misión requieren condiciones de red o sistema que impiden su aislamiento.", gravedad: "error" },
  "MODE_INVALID": { titulo: "Modo de ejecución no reconocido", detalle: "El modo de orquestación especificado no es uno de los modos soportados por el motor.", gravedad: "error" },
  "NEEDS_INPUT": { titulo: "A la espera de instrucciones o datos", detalle: "El sistema necesita que el usuario aporte información complementaria para continuar.", gravedad: "info" },
  "NODE_MODULES_SYMLINK": { titulo: "Enlace simbólico no permitido en dependencias", detalle: "Se detectó un symlink en node_modules que compromete el aislamiento de seguridad.", gravedad: "error" },
  "NON_REGISTRY_PACKAGE": { titulo: "Paquete de dependencias no seguro", detalle: "Se detectó una dependencia con URL directa, archivo local o fuera del registro oficial de npm.", queHacer: "Usa únicamente dependencias publicadas en el registro oficial de paquetes.", gravedad: "error" },
  "NOT_AN_ARRAY": { titulo: "Se esperaba una lista de elementos", detalle: "El valor proporcionado no es un arreglo (array) como exige el formato.", gravedad: "error" },
  "NOT_AN_OBJECT": { titulo: "Se esperaba un objeto estructurado", detalle: "El valor recibido no es un objeto con propiedades como exige la norma.", gravedad: "error" },
  "NOT_CHECKED": { titulo: "Verificación técnica aún no realizada", detalle: "El componente aún no ha sido evaluado por las comprobaciones automáticas.", gravedad: "info" },
  "NOT_FOUND": { titulo: "Elemento o recurso no encontrado", detalle: "No se localizó el recurso, archivo o identificador especificado en el sistema.", gravedad: "error" },
  "NOT_JSON": { titulo: "El contenido recibido no es JSON", detalle: "La salida generada no tiene el formato JSON exigido para su procesamiento.", gravedad: "error" },
  "NOT_PREPARED": { titulo: "Entorno no preparado para la acción", detalle: "No se han ejecutado los pasos preliminares necesarios antes de realizar esta operación.", gravedad: "error" },
  "NOT_READY": { titulo: "Recurso no listo para su uso", detalle: "El componente se encuentra en proceso de inicialización y aún no puede responder.", gravedad: "info" },
  "NOT_REGISTERED": { titulo: "Elemento no inscrito en el registro", detalle: "El proyecto o recurso referenciado no figura en el catálogo oficial de Castor.", gravedad: "error" },
  "NOT_RUNNING": { titulo: "Proceso no activo", detalle: "No existe ninguna instancia en ejecución activa para atender esta solicitud.", gravedad: "info" },
  "NOT_STARTED": { titulo: "Misión no iniciada", detalle: "La ejecución de la misión aún no ha comenzado.", queHacer: "Inicia la misión para comenzar la ejecución.", gravedad: "info" },
  "NO_READY_TASK": { titulo: "No hay tareas listas para ejecutar", detalle: "Todas las tareas pendientes dependen de otras que aún no han concluido.", gravedad: "error" },
  "OBJECTIVE": { titulo: "Descripción de objetivo no válida", detalle: "El enunciado del objetivo técnico está vacío o no describe una acción concreta.", gravedad: "error" },
  "OBJECTIVES_MISMATCH": { titulo: "Discrepancia en los objetivos planteados", detalle: "Los objetivos descritos en la tarea no corresponden con los aprobados en el plan.", gravedad: "error" },
  "OBJECTIVE_REQUIRED": { titulo: "Objetivo obligatorio no especificado", detalle: "Es obligatorio definir el objetivo que los agentes deben cumplir en esta tarea.", gravedad: "error" },
  "OBJECTIVE_UNVERIFIED": { titulo: "Objetivo de la fase no verificado", detalle: "No se pudo comprobar de forma independiente que los cambios cumplan con el objetivo propuesto.", queHacer: "Añade pruebas o evidencias que verifiquen el objetivo de la fase.", gravedad: "error" },
  "OPEN": { titulo: "Sesión de trabajo abierta", detalle: "La sesión está activa y lista para recibir solicitudes de programación.", gravedad: "info" },
  "OPERATOR_AUTHORIZATION_REQUIRED": { titulo: "Autorización del operador requerida", detalle: "Esta acción requiere la confirmación o el código de autorización del operador local.", queHacer: "Introduce el código de operador o confirma la autorización en la consola.", gravedad: "aviso" },
  "OPERATOR_MUST_START_SERVER": { titulo: "El operador debe iniciar el servidor de Castor", detalle: "El proceso del servidor de Castor no está activo; el operador debe iniciarlo en la terminal.", gravedad: "error" },
  "OPTIONS": { titulo: "Opciones de configuración no válidas", detalle: "Los parámetros opcionales de configuración contienen valores incompatibles.", gravedad: "error" },
  "ORCHESTOR_LOCAL_NO_OPERATOR_CODE_INVALID": { titulo: "Valor no válido en ajuste de código de operador", detalle: "La variable para desactivar el código de operador local debe ser exactamente igual a 1.", gravedad: "error" },
  "ORCHESTOR_LOCAL_NO_OPERATOR_CODE_REQUIRES_LOOPBACK": { titulo: "Desactivar código de operador exige conexión local", detalle: "Omitir el código de operador solo es admisible si el servidor escucha en localhost o loopback.", gravedad: "error" },
  "ORCHESTOR_OPERATOR_CODE_INVALID": { titulo: "Código de operador con formato no válido", detalle: "El código de autorización del operador debe coincidir con el formato XXXX-XXXX.", gravedad: "error" },
  "ORCH_M05B1_": { titulo: "Comprobación del intermediario de comandos rechazada", detalle: "El intermediario de ejecución detuvo el comando por una comprobación de seguridad en los argumentos o rutas.", gravedad: "error" },
  "ORCH_M05B2_": { titulo: "Error en la verificación del motor M0.5", detalle: "El motor detectó una inconsistencia de seguridad durante la verificación del entorno M0.5.", gravedad: "error" },
  "ORCH_M05B3_OWNER_REQUIRED": { titulo: "Propietario de sesión obligatorio ausente", detalle: "La sesión requiere que se especifique un identificador de propietario válido.", gravedad: "error" },
  "ORCH_M05B3_PROJECT_UNREGISTERED": { titulo: "Proyecto no registrado en el espacio de trabajo", detalle: "El proyecto asociado a la sesión no figura en el registro oficial del espacio de trabajo.", gravedad: "error" },
  "ORCH_M05B3_PROVIDER_UNKNOWN": { titulo: "Proveedor no reconocido en el espacio de trabajo", detalle: "El proveedor especificado para la sesión no está catalogado en el entorno.", gravedad: "error" },
  "ORCH_M05B3_REGISTRY_INVALID": { titulo: "Registro del espacio de trabajo no válido", detalle: "El archivo de registro de proyectos y sesiones del espacio de trabajo presenta anomalías.", gravedad: "error" },
  "ORCH_M05B3_SESSION_MISSING": { titulo: "Sesión del espacio de trabajo no encontrada", detalle: "No se localizó la sesión solicitada en el almacén de datos del espacio de trabajo.", gravedad: "error" },
  "ORCH_M05B3_WORKSPACE_MIGRATION_UNKNOWN_LAYOUT": { titulo: "Estructura de espacio de trabajo desconocida", detalle: "El formato del espacio de trabajo no corresponde con ninguna versión migratoria admitida.", gravedad: "error" },
  "ORCH_M05B3_WORKSPACE_SCHEMA": { titulo: "Esquema de espacio de trabajo no válido", detalle: "La estructura de datos del espacio de trabajo no cumple con el esquema requerido.", gravedad: "error" },
  "ORCH_M05B5_": { titulo: "Error de ejecución en el motor M0.5", detalle: "Se produjo una anomalía durante la coordinación de tareas en el entorno M0.5.", gravedad: "error" },
  "ORCH_M0D_": { titulo: "Fallo en la inicialización del entorno", detalle: "La inicialización de las carpetas y servicios base de la demostración no pudo completarse.", gravedad: "error" },
  "ORCH_M0F_": { titulo: "Fallo en el flujo de simulación del motor", detalle: "La ejecución del flujo de simulación o demostración no pudo completarse por una incoherencia en los datos.", gravedad: "error" },
  "ORCH_M0F_PLAN_INVALID": { titulo: "Plan de simulación no válido", detalle: "El borrador de plan utilizado en la simulación no cumple con los requisitos del motor.", gravedad: "error" },
  "ORCH_M0F_PROJECT_UNAVAILABLE": { titulo: "Proyecto de simulación no disponible", detalle: "El proyecto asignado para la simulación no se encuentra accesible en el sistema.", gravedad: "error" },
  "ORCH_M0S_": { titulo: "No se pudo preparar el espacio de trabajo de un agente", detalle: "El motor no pudo confirmar que la carpeta de trabajo de Git es la que él creó, y por seguridad detuvo la ejecución. No es un error del código generado.", gravedad: "error" },
  "ORCH_M0S_GIT_IDENTITY": { titulo: "No se pudo preparar el espacio de trabajo de un agente", detalle: "El motor no pudo confirmar que la carpeta de trabajo de Git es la que él creó, y por seguridad detuvo la ejecución. No es un error del código generado.", queHacer: "Revisa el estado de la carpeta de trabajo de Git y vuelve a enviar la orden.", gravedad: "error" },
  "ORCH_M0S_GIT_IDENTITY_MISSING": { titulo: "Identidad de Git no encontrada en el espacio seguro", detalle: "El espacio de trabajo aislado no dispone de la configuración de identidad requerida para Git.", gravedad: "error" },
  "ORCH_M0_": { titulo: "Error de orquestación del motor", detalle: "El motor detectó una incoherencia en la preparación o el plan de la misión.", gravedad: "error" },
  "ORCH_M0_PLAN_INVALID": { titulo: "Plan de la misión no válido", detalle: "La definición del plan en el borrador no satisface las restricciones exigidas.", gravedad: "error" },
  "ORCH_M0_PROJECT_UNAVAILABLE": { titulo: "Proyecto de la misión no disponible", detalle: "El proyecto necesario para la misión no se encuentra disponible en este momento.", gravedad: "error" },
  "ORCH_M0_TASK_UNKNOWN": { titulo: "Tarea de la misión desconocida", detalle: "Se solicitó una operación sobre una tarea que no existe en el catálogo de la misión.", gravedad: "error" },
  "ORCH_M1C1_": { titulo: "Fallo en el lanzador M1C1", detalle: "El lanzador individual M1C1 no pudo completar la preparación del entorno de trabajo.", gravedad: "error" },
  "ORCH_M1C4_": { titulo: "Fallo en el lanzador M1C4", detalle: "El subsistema M1C4 reportó un error durante la coordinación de la corrida.", gravedad: "error" },
  "ORCH_MVP_SUPERVISED_": { titulo: "Fallo en el flujo supervisado", detalle: "El flujo de supervisión supervisada detectó una incoherencia de seguridad.", gravedad: "error" },
  "OUT_OF_SCOPE": { titulo: "Modificación fuera del alcance autorizado", detalle: "El cambio incluye archivos que no forman parte del alcance de la tarea.", gravedad: "error" },
  "OVERLAP": { titulo: "Solapamiento de archivos en asignaciones", detalle: "Se detectó que dos asignaciones de la fase comparten los mismos archivos.", gravedad: "error" },
  "OVERLAPPING_PREFIX": { titulo: "Prefijos de ruta en conflicto", detalle: "Dos rutas autorizadas comparten un prefijo incompatible en la jerarquía de directorios.", gravedad: "error" },
  "OWNERSHIP_OVERLAP": { titulo: "Conflicto de propiedad de archivos entre agentes", detalle: "Dos agentes tienen asignada la edición simultánea de los mismos archivos.", gravedad: "error" },
  "PACKAGE_ROOT": { titulo: "Raíz del paquete no válida", detalle: "La ruta especificada como carpeta raíz del paquete no existe o no es válida.", gravedad: "error" },
  "PACKAGE_ROOTS": { titulo: "Lista de raíces de paquetes no válida", detalle: "La configuración de ubicaciones de paquetes contiene entradas erróneas.", gravedad: "error" },
  "PACKAGE_ROOT_ESCAPES_CANDIDATE": { titulo: "La raíz del paquete escapa del proyecto", detalle: "La carpeta raíz del paquete intenta apuntar fuera de los límites del repositorio.", gravedad: "error" },
  "PACKAGE_ROOT_MISSING": { titulo: "Carpeta raíz del paquete no encontrada", detalle: "No se localizó la carpeta raíz requerida por la configuración del paquete.", gravedad: "error" },
  "PASS_WITH_FINDINGS": { titulo: "Aprobado con observaciones menores", detalle: "La revisión se dio por buena aunque se señalaron aspectos secundarios de mejora.", queHacer: "Consulta los hallazgos no bloqueantes para planificar mejoras futuras.", gravedad: "aviso" },
  "PATH_NOT_ALLOWED": { titulo: "Acceso a la ruta denegado por seguridad", detalle: "La ruta indicada se encuentra fuera del perímetro de seguridad del proyecto.", gravedad: "error" },
  "PENDING": { titulo: "Operación pendiente de inicio", detalle: "La tarea o fase está en cola aguardando a que se cumplan sus dependencias.", gravedad: "info" },
  "PERSISTENCE_FAILURE": { titulo: "Fallo al guardar datos en el almacén", detalle: "No se pudieron persistir los datos de la sesión o del intento en el disco.", gravedad: "error" },
  "PHASED_CONFIG_CONFLICT": { titulo: "Conflicto en la configuración de fases", detalle: "Las opciones del manifiesto por fases presentan parámetros contradictorios.", gravedad: "error" },
  "PHASED_MANIFEST_BASE_MISMATCH": { titulo: "Commit base del manifiesto por fases no coincide", detalle: "El commit de partida indicado en el manifiesto difiere de la base del repositorio.", gravedad: "error" },
  "PHASED_MANIFEST_OBJECTIVE_MISMATCH": { titulo: "Objetivo del manifiesto por fases no coincide", detalle: "El objetivo redactado en el manifiesto de fases no coincide con la petición original.", gravedad: "error" },
  "PHASED_MANIFEST_PROJECT_MISMATCH": { titulo: "Proyecto del manifiesto por fases no coincide", detalle: "El proyecto referenciado en el plan por fases no corresponde al proyecto activo.", gravedad: "error" },
  "PHASED_MANIFEST_TEST_COMMAND_MISMATCH": { titulo: "Comando de pruebas incompatible con fases", detalle: "El comando de pruebas del proyecto no se ajusta al contrato estricto exigido para el modo por fases (node --test).", queHacer: "Alinea el comando de pruebas del package.json con el contrato exigido.", gravedad: "error" },
  "PHASED_MANIFEST_UNREADABLE": { titulo: "Manifiesto de fases ilegible", detalle: "No se pudo leer o analizar el archivo de manifiesto del plan por fases.", gravedad: "error" },
  "PHASED_PLAN_INVALID": { titulo: "Plan por fases no válido", detalle: "El plan propuesto no cumple las reglas estructurales requeridas para la ejecución por fases.", queHacer: "Revisa el manifiesto del plan para corregir los errores estructurales señalados.", gravedad: "error" },
  "PHASED_PROPOSAL_INVALID": { titulo: "Propuesta de fases no válida", detalle: "La propuesta emitida por el planificador contiene discrepancias o campos incorrectos.", queHacer: "Corrige los campos de la propuesta de fases según el esquema esperado.", gravedad: "error" },
  "PHASE_BUDGET_EXHAUSTED": { titulo: "Límite de intentos de la fase agotado", detalle: "La fase consumió el número máximo de intentos o tiempo permitido sin completar la verificación.", queHacer: "Aumenta el límite de intentos de la fase o simplifica los requisitos.", gravedad: "error" },
  "PHASE_CONTEXT_UNVERIFIED": { titulo: "Contexto entre fases no verificado", detalle: "Los datos transferidos desde la fase anterior no pudieron ser comprobados con certeza.", gravedad: "error" },
  "PHASE_COUNT": { titulo: "Número de fases fuera del rango permitido", detalle: "La cantidad de fases propuestas debe estar entre 1 y el máximo configurado.", gravedad: "error" },
  "PHASE_ID_MISMATCH": { titulo: "Identificador de fase incoherente", detalle: "El identificador de la fase recibida no coincide con el identificador del plan en curso.", gravedad: "error" },
  "PHASE_NOT_FOUND": { titulo: "Fase de la misión no encontrada", detalle: "No existe ninguna fase registrada con ese identificador en el plan actual.", gravedad: "error" },
  "PHASE_RESULT_INVALID": { titulo: "Resultado de la fase no válido", detalle: "La estructura del resultado devuelto al terminar la fase no cumple el esquema exigido.", gravedad: "error" },
  "PLANNER_POLICY_INVALID": { titulo: "Política del planificador no válida", detalle: "La configuración de políticas impuesta al planificador no cumple las restricciones del motor.", queHacer: "Ajusta la política del planificador a una configuración permitida.", gravedad: "error" },
  "PLANNER_POLICY_UNREADABLE": { titulo: "Directivas del planificador ilegibles", detalle: "No se pudo leer el archivo que contiene las directivas y reglas para el planificador.", gravedad: "error" },
  "PLANNER_PROMPT_INVALID": { titulo: "Instrucción del planificador no válida", detalle: "La orden enviada al planificador de fases está vacía o supera la longitud máxima.", gravedad: "error" },
  "PLANNING_AUTHORIZATION_REQUIRED": { titulo: "Autorización requerida para planificar", detalle: "Es necesario autorizar la ejecución antes de que el supervisor genere el plan.", gravedad: "error" },
  "PLAN_APPROVAL_REQUIRED": { titulo: "El plan de trabajo requiere aprobación", detalle: "El plan generado debe ser revisado y aprobado formalmente antes de comenzar a ejecutar.", gravedad: "error" },
  "PLAN_APPROVED": { titulo: "Plan de trabajo aprobado", detalle: "El plan propuesto ha sido aprobado y sellado para su posterior ejecución.", gravedad: "info" },
  "PLAN_FIELDS": { titulo: "Campos obligatorios del plan ausentes", detalle: "La estructura del plan carece de atributos requeridos para su correcta interpretación.", gravedad: "error" },
  "PLAN_HEADER": { titulo: "Encabezado del plan no válido", detalle: "Los metadatos iniciales del plan contienen errores de formato o propiedades ausentes.", gravedad: "error" },
  "PLAN_INVALID": { titulo: "Estructura del plan de trabajo no válida", detalle: "El plan propuesto no cumple las especificaciones de formato exigidas por el motor.", gravedad: "error" },
  "PLAN_NOT_VALIDATED": { titulo: "Plan pendiente de validación técnica", detalle: "El plan aún no ha superado la comprobación técnica de integridad requerida.", gravedad: "error" },
  "PLAN_OBJECT": { titulo: "El plan debe ser un objeto estructurado", detalle: "La respuesta del planificador no produjo un objeto de datos válido.", gravedad: "error" },
  "PLAN_PENDING": { titulo: "Plan pendiente de revisión", detalle: "El plan se encuentra a la espera de ser revisado o aprobado por el operador.", gravedad: "info" },
  "PLAN_REQUIRED": { titulo: "Se requiere un plan sellado", detalle: "No se puede iniciar la ejecución sin disponer previamente de un plan de trabajo aprobado.", gravedad: "error" },
  "PLAN_SHA_MISMATCH": { titulo: "Discrepancia en el hash del plan", detalle: "La suma criptográfica del plan no coincide con la versión que fue autorizada.", gravedad: "error" },
  "PLAN_VALID": { titulo: "Plan de trabajo validado correctamente", detalle: "El plan de trabajo cumple todos los requisitos estructurales y de seguridad.", gravedad: "exito" },
  "POLICY_NOT_VALIDATED": { titulo: "Política de seguridad pendiente de validación", detalle: "Las reglas de política no han sido validadas antes de autorizar su aplicación.", gravedad: "error" },
  "PREFLIGHT_OK_NO_VM_EXECUTION": { titulo: "Comprobación preliminar superada sin máquina virtual", detalle: "El entorno superó las comprobaciones previas sin requerir emulación.", gravedad: "exito" },
  "PREVIOUS_PHASE_NOT_VERIFIED": { titulo: "Fase previa pendiente de verificación", detalle: "Esta fase depende de una anterior que todavía no ha sido verificada satisfactoriamente.", queHacer: "Revisa por qué falló la fase anterior; esta fase no llegó a ejecutarse.", gravedad: "error" },
  "PROCESS_TERMINATION_UNCONFIRMED": { titulo: "Cierre del proceso del agente no confirmado", detalle: "El motor no pudo confirmar que el subproceso del proveedor haya finalizado limpiamente.", queHacer: "Verifica si el proceso sigue activo en el sistema antes de reintentar.", gravedad: "error" },
  "PROJECT": { titulo: "Configuración de proyecto no válida", detalle: "La información de configuración del proyecto contiene campos incorrectos o ausentes.", gravedad: "error" },
  "PROJECT_GIT_INIT_FAILED": { titulo: "No se pudo inicializar Git en el proyecto", detalle: "El motor intentó crear un nuevo repositorio de Git en el proyecto pero la orden falló.", gravedad: "error" },
  "PROJECT_NAME_INVALID": { titulo: "Nombre de proyecto no válido", detalle: "El nombre asignado al proyecto contiene caracteres no permitidos o está en blanco.", gravedad: "error" },
  "PROJECT_NOT_CLEAN": { titulo: "El proyecto tiene cambios sin guardar en Git", detalle: "El árbol de trabajo de Git contiene archivos modificados o sin seguimiento antes de iniciar la misión.", queHacer: "Haz commit o descarta los cambios pendientes en el repositorio antes de empezar.", gravedad: "error" },
  "PROJECT_NOT_FOUND": { titulo: "Proyecto no encontrado en el registro", detalle: "El identificador del proyecto no figura entre los proyectos locales registrados.", gravedad: "error" },
  "PROJECT_TEST_COMMAND_CHANGED": { titulo: "El comando de pruebas del proyecto fue alterado", detalle: "El comando de pruebas registrado en package.json fue modificado respecto al original.", gravedad: "error" },
  "PROPOSAL_BINDING": { titulo: "Propuesta no vinculada al plan en curso", detalle: "La propuesta enviada no coincide con el identificador del plan autorizado.", gravedad: "error" },
  "PROPOSAL_CONTENT": { titulo: "Contenido de la propuesta no válido", detalle: "Los datos contenidos en la propuesta de cambios no cumplen las normas exigidas.", gravedad: "error" },
  "PROPOSAL_FILES": { titulo: "Lista de archivos de la propuesta no válida", detalle: "La propuesta no especifica una lista válida de archivos modificados.", gravedad: "error" },
  "PROPOSAL_FILE_MISSING": { titulo: "Falta un archivo comprometido en la propuesta", detalle: "Uno de los archivos anunciados en la propuesta no fue encontrado en el espacio de trabajo.", gravedad: "error" },
  "PROPOSAL_FILE_TYPE": { titulo: "Tipo de archivo no permitido en la propuesta", detalle: "La propuesta contiene archivos con extensiones o tipos no admitidos por la política.", gravedad: "error" },
  "PROPOSAL_MALFORMED": { titulo: "Propuesta de cambios malformada", detalle: "La estructura de la propuesta generada por el agente presenta errores de sintaxis.", gravedad: "error" },
  "PROPOSAL_OUTPUT": { titulo: "Salida de la propuesta fuera de límites", detalle: "El volumen de datos generado en la propuesta sobrepasa el límite establecido.", gravedad: "error" },
  "PROPOSAL_RECEIPT": { titulo: "Recibo de la propuesta no verificado", detalle: "No se pudo certificar el comprobante digital adjunto a la propuesta.", gravedad: "error" },
  "PROPOSAL_SCOPE": { titulo: "La propuesta excede el alcance permitido", detalle: "La propuesta intenta modificar archivos que no estaban concedidos a este agente.", gravedad: "error" },
  "PROPOSAL_SYMLINK": { titulo: "Enlace simbólico no permitido en la propuesta", detalle: "La propuesta intenta crear un enlace simbólico, lo cual está restringido por seguridad.", gravedad: "error" },
  "PROPOSAL_UNVERIFIABLE": { titulo: "Propuesta técnica no verificable", detalle: "El motor no dispone de medios técnicos para comprobar la corrección de la propuesta.", gravedad: "error" },
  "PROTECTED_PATH": { titulo: "Intento de modificar un archivo protegido", detalle: "La ruta indicada pertenece a archivos protegidos del sistema que no pueden alterarse.", gravedad: "error" },
  "PROVIDER": { titulo: "Proveedor de IA no válido", detalle: "La configuración del proveedor de inteligencia artificial no es válida o está incompleta.", gravedad: "error" },
  "PROVIDER_API_ERROR": { titulo: "Error en la API del proveedor de IA", detalle: "La API del proveedor devolvió un error inesperado al procesar la solicitud del agente.", queHacer: "Comprueba tu clave de API, cuota o conectividad con el proveedor.", gravedad: "error" },
  "PROVIDER_AUTH_FAILED": { titulo: "La sesión de Claude caducó", detalle: "Claude no tiene sesión válida. El proveedor no pudo autenticar la sesión para ejecutar el modelo.", queHacer: "Ejecuta claude auth login en tu terminal y vuelve a enviar la orden.", gravedad: "error" },
  "PROVIDER_CONNECTION_ERROR": { titulo: "Error de conexión con el proveedor", detalle: "No se pudo establecer o mantener la conexión de red con los servidores del proveedor.", queHacer: "Comprueba tu conexión a Internet o los cortafuegos del sistema.", gravedad: "error" },
  "PROVIDER_INVALID": { titulo: "Identificador de proveedor no admitido", detalle: "El motor no reconoce al proveedor especificado para ejecutar este agente.", gravedad: "error" },
  "PROVIDER_NETWORK_DENIED": { titulo: "Acceso a la red denegado para el proveedor", detalle: "No se pudo comprobar que el proveedor dispusiera de red segura y aislada, así que el motor no lo lanzó. Suele pasar si el equipo entró en suspensión o se cortó la conexión.", queHacer: "Comprueba la conexión de red o si el equipo estuvo en suspensión y vuelve a intentarlo.", gravedad: "error" },
  "PROVIDER_OUTPUT": { titulo: "Formato de salida del proveedor inesperado", detalle: "La salida generada por el proveedor contiene datos que no se ajustan a la especificación.", gravedad: "error" },
  "PROVIDER_OUTPUT_LIMIT": { titulo: "Límite de salida del proveedor superado", detalle: "La respuesta generada por el agente excedió el tamaño máximo de salida permitido por el motor.", queHacer: "Divide la tarea en pasos más pequeños para no exceder el límite de respuesta.", gravedad: "error" },
  "PROVIDER_OVERLOADED": { titulo: "Servicio del proveedor sobrecargado", detalle: "Los servidores del modelo están experimentando una sobrecarga temporal de tráfico.", queHacer: "Vuelve a intentarlo en unos instantes cuando disminuya la carga del proveedor.", gravedad: "error" },
  "PROVIDER_RATE_LIMIT": { titulo: "Límite de tasa del proveedor alcanzado", detalle: "Se excedió la cantidad de solicitudes por minuto permitidas por la API (código 429).", queHacer: "Espera a que expire el límite de tasa antes de enviar nuevas peticiones.", gravedad: "error" },
  "PROVIDER_RESPONSE_BINDING": { titulo: "Respuesta del proveedor no vinculada a la petición", detalle: "La respuesta devuelta por el proveedor no corresponde al identificador de llamada solicitado.", gravedad: "error" },
  "PROVIDER_RESPONSE_MALFORMED": { titulo: "Respuesta del proveedor malformada", detalle: "La respuesta del proveedor no pudo ser procesada debido a una sintaxis dañada.", gravedad: "error" },
  "PROVIDER_UNAVAILABLE": { titulo: "Servicio del proveedor de IA no disponible", detalle: "El servicio respondió «no disponible» (503). Es un fallo temporal; vuelve a intentarlo.", queHacer: "Espera unos momentos y vuelve a intentar la operación.", gravedad: "error" },
  "PROVISIONING": { titulo: "Preparando recursos del entorno", detalle: "El motor está reservando y configurando los espacios de trabajo para la ejecución.", gravedad: "info" },
  "READLINK": { titulo: "Fallo al resolver enlace simbólico", detalle: "No se pudo determinar el destino real del enlace simbólico en el sistema de archivos.", gravedad: "error" },
  "READY": { titulo: "Listo para la ejecución", detalle: "Todos los recursos necesarios están preparados para comenzar las tareas.", gravedad: "info" },
  "RECEIPT_CORRUPT": { titulo: "Recibo digital dañado o ilegible", detalle: "El archivo de comprobante digital presenta daños que impiden su validación.", gravedad: "error" },
  "RECORDED_AWAITING_DIRECTOR": { titulo: "Petición registrada a la espera del director", detalle: "La orden fue registrada y espera a que el director comience su análisis.", gravedad: "info" },
  "RECOVERY_CLASSIFICATION": { titulo: "Clasificación de recuperación indeterminada", detalle: "El motor no pudo categorizar la estrategia de recuperación adecuada para este error.", gravedad: "error" },
  "RECOVERY_REQUIRED": { titulo: "Intervención de recuperación requerida", detalle: "Se produjo un error no gestionable automáticamente que requiere la actuación del operador.", gravedad: "error" },
  "REGISTRY_PROXY_TEST_ONLY": { titulo: "Proxy de registro exclusivo de pruebas", detalle: "El uso del proxy de registro de paquetes está restringido a entornos de prueba.", gravedad: "error" },
  "REGISTRY_UNSAFE": { titulo: "Registro de paquetes no seguro", detalle: "La URL del registro de paquetes no cumple los requisitos de seguridad exigidos.", gravedad: "error" },
  "REGISTRY_USED_MISSING": { titulo: "Paquete no localizado en el registro local", detalle: "La dependencia solicitada no se encontró en el registro local utilizado para la prueba.", gravedad: "error" },
  "REJECTED": { titulo: "Propuesta rechazada por el revisor", detalle: "La propuesta o plan fue rechazado debido a problemas en su contenido.", gravedad: "error" },
  "REPAIRS_OVER_POLICY": { titulo: "Límite de reparaciones excedido", detalle: "La cantidad de intentos de reparación solicitados supera el máximo fijado por la política.", gravedad: "error" },
  "REPAIR_WITHOUT_FINDINGS": { titulo: "Solicitud de reparación sin hallazgos", detalle: "El auditor emitió un veredicto de reparación pero no especificó qué problemas resolver.", gravedad: "error" },
  "REPORT_BINDING": { titulo: "Informe no vinculado a la tarea activa", detalle: "El informe suministrado no corresponde a la tarea que se está evaluando.", gravedad: "error" },
  "REPORT_CONFLICT": { titulo: "Informes contradictorios detectados", detalle: "Existen informes técnicos discrepantes sobre el resultado de esta etapa.", gravedad: "error" },
  "REPORT_INVALID": { titulo: "Estructura del informe no válida", detalle: "El informe remitido carece de campos obligatorios o tiene un formato no admitido.", gravedad: "error" },
  "REPORT_PATH": { titulo: "Ruta de guardado del informe no válida", detalle: "La ubicación especificada para almacenar el informe técnico no es válida.", gravedad: "error" },
  "REPORT_REQUIRED": { titulo: "Informe técnico obligatorio ausente", detalle: "Es necesario adjuntar un informe técnico estructurado para completar esta acción.", gravedad: "error" },
  "REPORT_SCOPE": { titulo: "Alcance del informe incoherente", detalle: "Los archivos evaluados en el informe no coinciden con los asignados a la tarea.", gravedad: "error" },
  "REPOSITORY_HEAD_UNAVAILABLE": { titulo: "Cabecera del repositorio no disponible", detalle: "No fue posible consultar el commit de cabecera (HEAD) del repositorio local de Git.", gravedad: "error" },
  "REPOSITORY_UNTRUSTED": { titulo: "Repositorio no catalogado como de confianza", detalle: "La ruta del repositorio no pertenece a las ubicaciones autorizadas por la política.", gravedad: "error" },
  "REQUIRES_AUTHORIZATION": { titulo: "Acción pendiente de autorización formal", detalle: "El motor necesita que se autorice esta operación para poder continuar.", gravedad: "error" },
  "REVIEW_STATE": { titulo: "Estado de revisión no válido", detalle: "La revisión de la tarea se encuentra en un estado que no permite la acción solicitada.", gravedad: "error" },
  "RUNNER_STATUS": { titulo: "Estado del ejecutor inconsistente", detalle: "El estado comunicado por el servicio ejecutor no es coherente con la secuencia del flujo.", gravedad: "error" },
  "RUNNER_UNAVAILABLE": { titulo: "Servicio ejecutor no disponible", detalle: "El componente encargado de despachar procesos no está operativo en este momento.", gravedad: "error" },
  "RUNNING": { titulo: "Ejecución en curso", detalle: "El proceso de los agentes está trabajando activamente en este momento.", gravedad: "info" },
  "RUNTIME_IDENTITY_UNAVAILABLE": { titulo: "Identidad del entorno de ejecución no disponible", detalle: "No fue posible verificar las credenciales de identidad del entorno donde corre el motor.", gravedad: "error" },
  "RUN_INTERRUPTED_BY_SHUTDOWN": { titulo: "El servidor de Castor se cerró a mitad del run", detalle: "El servidor de Castor se cerró a mitad del run. Suele pasar si se cerró la terminal o el equipo entró en suspensión.", queHacer: "Arráncalo de nuevo y reenvía la orden.", gravedad: "error" },
  "SCHEMA": { titulo: "Infracción de esquema de datos", detalle: "Los datos analizados no respetan la estructura obligatoria definida en el esquema.", gravedad: "error" },
  "SCOPE_BASE": { titulo: "Referencia base de alcance no válida", detalle: "La referencia del commit utilizada para verificar los límites de alcance no es válida.", gravedad: "error" },
  "SCOPE_OPTIONS": { titulo: "Opciones de control de alcance no válidas", detalle: "Las opciones de comprobación de alcance contienen parámetros no permitidos.", gravedad: "error" },
  "SCOPE_RULES": { titulo: "Reglas de alcance no válidas", detalle: "Las reglas que definen qué archivos pueden modificarse están mal configuradas.", gravedad: "error" },
  "SCOPE_UNVERIFIABLE": { titulo: "Límites de alcance no comprobables", detalle: "El motor no pudo verificar si los cambios realizados respetaron los límites permitidos.", gravedad: "error" },
  "SCOPE_VIOLATION": { titulo: "Infracción del alcance de archivos autorizado", detalle: "Un agente intentó modificar archivos fuera de la lista de rutas autorizadas para esta tarea.", queHacer: "Limita los cambios a los archivos autorizados para esta tarea.", gravedad: "error" },
  "SHORT_READ": { titulo: "Lectura incompleta de datos", detalle: "No se pudieron leer todos los bytes esperados del flujo de datos o archivo.", gravedad: "error" },
  "SINGLE_BUDGET_EXHAUSTED": { titulo: "Presupuesto del modo individual agotado", detalle: "Se consumió el límite de tiempo o invocaciones asignado para el modo de un solo proveedor.", gravedad: "error" },
  "SINGLE_CODEX_HOME_REQUIRED": { titulo: "Directorio aislado de Codex requerido en modo individual", detalle: "Para ejecutar Codex en modo individual es obligatorio configurar una carpeta aislada.", gravedad: "error" },
  "SINGLE_MODE_DISABLED": { titulo: "Modo individual deshabilitado", detalle: "El modo de ejecución de un único proveedor está desactivado en la configuración.", gravedad: "error" },
  "SINGLE_MODE_TEST_CONTRACT_MISMATCH": { titulo: "Contrato de pruebas incompatible con modo individual", detalle: "El comando de pruebas no se ajusta al contrato requerido para el modo individual.", gravedad: "error" },
  "SOURCE_HASH_MISMATCH": { titulo: "Discrepancia en el hash del código de origen", detalle: "El código fuente del repositorio no coincide con la suma criptográfica registrada.", gravedad: "error" },
  "SOURCE_MANIFEST_INVALID": { titulo: "Manifiesto de origen no válido", detalle: "El archivo de manifiesto base contiene datos corruptos o mal estructurados.", gravedad: "error" },
  "SOURCE_MANIFEST_MISMATCH": { titulo: "Discrepancia con el manifiesto de origen", detalle: "Los archivos del proyecto no se corresponden con lo indicado en el manifiesto de origen.", gravedad: "error" },
  "SOURCE_ROOT_UNTRUSTED": { titulo: "Directorio de origen no seguro", detalle: "La carpeta raíz del código fuente no pertenece a una ubicación catalogada como segura.", gravedad: "error" },
  "SPECIFICATION": { titulo: "Especificación técnica incompleta", detalle: "El documento de especificación carece de detalles obligatorios para formular el plan.", gravedad: "error" },
  "STALE_APPROVAL": { titulo: "Aprobación de Git caducada", detalle: "La aprobación concedida anteriormente ya no es válida tras registrarse nuevos cambios.", gravedad: "error" },
  "STALE_BASE": { titulo: "La rama base de Git está desactualizada", detalle: "El commit base del repositorio no coincide con el estado actual de Git o fue modificado externamente.", queHacer: "Actualiza la rama base con los últimos cambios de Git antes de continuar.", gravedad: "error" },
  "STALE_BASE_SHA": { titulo: "Referencia base de Git desfasada", detalle: "El commit base del trabajo ya no coincide con la cabecera actual del repositorio.", gravedad: "error" },
  "STATEMENT": { titulo: "Enunciado del objetivo demasiado extenso o vacío", detalle: "El texto que describe el criterio o paso no cumple el límite de tamaño permitido.", gravedad: "error" },
  "STATE_DIR_NOT_EMPTY": { titulo: "Directorio de estado previo no limpio", detalle: "La carpeta donde se guarda el estado del motor contiene restos de ejecuciones anteriores.", gravedad: "error" },
  "STATE_INVALID": { titulo: "Estado del motor no válido o incoherente", detalle: "Los registros de estado persistidos contienen información inconsistente.", gravedad: "error" },
  "STATE_MISSING": { titulo: "Archivo de estado del motor no encontrado", detalle: "No se halló la información de estado necesaria para continuar o recuperar la ejecución.", gravedad: "error" },
  "STATE_PLAN_MISMATCH": { titulo: "Discrepancia entre estado y plan", detalle: "El estado almacenado no se corresponde con el plan que se intenta ejecutar.", gravedad: "error" },
  "STATUS_NOT_VERIFIED": { titulo: "Estado de verificación no comprobado", detalle: "No se pudo confirmar de forma fehaciente el estado de verificación solicitado.", gravedad: "error" },
  "SUPERVISOR_PLAN_ASSIGNMENT": { titulo: "Asignación del supervisor fuera de directivas", detalle: "El reparto de tareas y ámbitos propuesto por el supervisor vulnera las reglas establecidas.", gravedad: "error" },
  "SUPERVISOR_PLAN_INVALID": { titulo: "Propuesta de plan del supervisor no válida", detalle: "El supervisor emitió un plan que carece de atributos requeridos o presenta incoherencias.", gravedad: "error" },
  "TASK_BINDING": { titulo: "Tarea no asociada al grafo de ejecución", detalle: "La tarea referenciada no está correctamente enlazada con las dependencias del plan.", gravedad: "error" },
  "TASK_COUNT": { titulo: "Cantidad de tareas fuera de rango", detalle: "El número total de tareas programadas supera el límite admitido por la política.", gravedad: "error" },
  "TASK_FIELDS": { titulo: "Atributos obligatorios de la tarea ausentes", detalle: "La especificación de la tarea no contiene todos los campos necesarios.", gravedad: "error" },
  "TASK_ID": { titulo: "Identificador de tarea no válido o duplicado", detalle: "El identificador proporcionado para la tarea no es único o tiene caracteres inválidos.", gravedad: "error" },
  "TASK_NOT_": { titulo: "Estado de la tarea incompatible", detalle: "La tarea se encuentra en un estado que no admite la acción solicitada.", gravedad: "error" },
  "TASK_NOT_FOUND": { titulo: "Tarea no encontrada en el registro", detalle: "No se localizó ninguna tarea con ese identificador en el registro del motor.", gravedad: "error" },
  "TASK_NOT_PROVISIONING": { titulo: "La tarea no está en preparación", detalle: "La acción solicitada solo se puede aplicar cuando la tarea está en fase de preparación.", gravedad: "error" },
  "TASK_NOT_READY": { titulo: "La tarea aún no está lista para empezar", detalle: "La tarea tiene dependencias pendientes que deben completarse antes de iniciarla.", gravedad: "error" },
  "TASK_UNKNOWN": { titulo: "Identificador de tarea no reconocido", detalle: "El motor no tiene constancia de la tarea especificada en el plan.", gravedad: "error" },
  "TESTS_FAILED": { titulo: "Las pruebas automatizadas fallaron", detalle: "La suite de pruebas del proyecto encontró errores en el código generado por el agente.", queHacer: "Revisa el registro de pruebas y corrige las aserciones que fallaron.", gravedad: "error" },
  "TESTS_FAILED_AFTER_AUDIT_PASS": { titulo: "Las pruebas fallaron tras el visto bueno del auditor", detalle: "La suite de pruebas no pasó a pesar de que el informe del auditor fue favorable.", queHacer: "Investiga por qué las pruebas fallaron tras la aprobación del auditor.", gravedad: "error" },
  "TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED": { titulo: "Misión completada y verificada", detalle: "El motor comprobó el alcance, las pruebas pasaron y el auditor independiente dio su aprobación.", queHacer: "Puedes integrar o desplegar los cambios con seguridad.", gravedad: "exito" },
  "TEST_COMMAND": { titulo: "Comando de pruebas no permitido", detalle: "El comando de pruebas configurado en el proyecto no cumple con el contrato exigido.", gravedad: "error" },
  "TEST_CONTRACT_NOT_ISOLATABLE": { titulo: "Contrato de pruebas no aislable", detalle: "Las pruebas requieren acceso a recursos externos que no pueden ejecutarse en el sandbox.", gravedad: "error" },
  "TEST_CONTRACT_REQUIRED": { titulo: "Contrato de pruebas obligatorio ausente", detalle: "Es necesario definir un contrato de ejecución de pruebas en el archivo de manifiesto.", gravedad: "error" },
  "TEST_NETWORK": { titulo: "Configuración de red de pruebas no permitida", detalle: "La directiva de acceso a red para las pruebas no coincide con las políticas del entorno.", gravedad: "error" },
  "TEST_OUT_OF_SCOPE": { titulo: "Las pruebas intentaron acceder fuera de su ámbito", detalle: "El ejecutor de pruebas intentó leer o modificar rutas no autorizadas durante la corrida.", gravedad: "error" },
  "TEST_REGISTRY_NOT_LOOPBACK": { titulo: "Registro de paquetes de prueba fuera de loopback", detalle: "El registro temporal para pruebas debe apuntar estrictamente a una dirección local (127.0.0.1).", gravedad: "error" },
  "TEST_RUNNER_OUTSIDE_WORKTREE": { titulo: "Ejecutor de pruebas fuera del espacio de trabajo", detalle: "El proceso de pruebas intentó ejecutarse en un directorio ajeno al espacio de trabajo seguro.", gravedad: "error" },
  "TEST_RUNNER_UNAVAILABLE": { titulo: "Ejecutor de pruebas no disponible", detalle: "El sistema no pudo iniciar el proceso de ejecución de pruebas automatizadas.", gravedad: "error" },
  "TEST_SANDBOX_INEFFECTIVE": { titulo: "Aislamiento de pruebas ineficaz", detalle: "El entorno de pruebas no logró restringir el acceso a red o disco según las reglas exigidas.", queHacer: "Ajusta las políticas de contención para asegurar que las pruebas no escapen del entorno seguro.", gravedad: "error" },
  "TEST_SANDBOX_PATH": { titulo: "Ruta del entorno de pruebas no válida", detalle: "La ubicación asignada para el sandbox de pruebas no es accesible o no es segura.", gravedad: "error" },
  "TEST_SANDBOX_UNAVAILABLE": { titulo: "Entorno aislado de pruebas no disponible", detalle: "No se pudo activar el sandbox para ejecutar las pruebas en un entorno controlado.", queHacer: "Verifica la configuración del sandbox de pruebas en el sistema anfitrión.", gravedad: "error" },
  "TEST_SOCKET_DIR_INVALID": { titulo: "Directorio del socket de pruebas no válido", detalle: "La carpeta asignada a los sockets de comunicación para las pruebas no es válida o accesible.", gravedad: "error" },
  "TEST_SOCKET_DIR_TOO_LONG": { titulo: "Ruta del socket de pruebas demasiado larga", detalle: "La ruta del directorio de sockets para las pruebas excede el límite máximo de caracteres del sistema operativo.", queHacer: "Usa una ruta más corta para el directorio temporal del socket.", gravedad: "error" },
  "TIMEOUT": { titulo: "Tiempo máximo de ejecución sobrepasado", detalle: "La operación excedió el tiempo límite estipulado y fue abortada por seguridad.", gravedad: "error" },
  "TITLE": { titulo: "Título de fase o tarea no válido", detalle: "El título proporcionado está en blanco o contiene caracteres no permitidos.", gravedad: "error" },
  "TOO_LONG": { titulo: "Longitud de campo excedida", detalle: "El texto o valor proporcionado excede el número máximo de caracteres permitidos.", gravedad: "error" },
  "TOO_MANY_ENTRIES": { titulo: "Demasiados elementos en la colección", detalle: "La cantidad de elementos proporcionados supera el tope configurado por la directiva.", gravedad: "error" },
  "TOO_MANY_PHASES": { titulo: "Demasiadas fases en la planificación", detalle: "El número total de fases supera el límite admitido por la política de ejecución del motor.", queHacer: "Reduce el número de fases dividiendo la misión en misiones más pequeñas.", gravedad: "error" },
  "TOTAL_TOO_LARGE": { titulo: "Tamaño total acumulado fuera de límite", detalle: "El volumen acumulado de archivos o datos excede el límite máximo del motor.", gravedad: "error" },
  "TRUSTED_TERMINAL_NOT_DURABLE": { titulo: "Terminal segura sin persistencia", detalle: "La terminal de confianza configurada no permite mantener la sesión entre llamadas.", gravedad: "error" },
  "TRUSTED_TERMINAL_REQUIRED": { titulo: "Terminal segura requerida para esta orden", detalle: "Esta operación únicamente puede ser ejecutada desde una terminal de confianza autenticada.", gravedad: "error" },
  "UNAUTHORIZED": { titulo: "Acceso no autorizado al servidor", detalle: "No se proporcionó una credencial válida para ejecutar esta operación en el motor.", queHacer: "Proporciona credenciales válidas para acceder a este recurso.", gravedad: "error" },
  "UNAVAILABLE": { titulo: "Servicio o recurso no disponible", detalle: "El componente solicitado no se encuentra accesible en la configuración actual.", gravedad: "error" },
  "UNEXPECTED_KEYS": { titulo: "Propiedades adicionales no permitidas en el objeto", detalle: "El objeto de datos contiene claves que no forman parte del esquema autorizado.", gravedad: "error" },
  "UNKNOWN_ID": { titulo: "Identificador desconocido", detalle: "El identificador suministrado no corresponde a ningún elemento registrado en el sistema.", gravedad: "error" },
  "UNKNOWN_IMPLEMENTER": { titulo: "Agente implementador no reconocido", detalle: "El nombre del implementador no figura en el catálogo de agentes soportados.", gravedad: "error" },
  "UNKNOWN_PHASE": { titulo: "Fase desconocida en el plan", detalle: "La fase referenciada no existe en la definición de la misión.", gravedad: "error" },
  "UNKNOWN_TEST_CONTRACT": { titulo: "Contrato de pruebas desconocido", detalle: "El tipo de contrato de pruebas especificado no está implementado en el motor.", gravedad: "error" },
  "UNROUTABLE_FINDINGS": { titulo: "Hallazgos de auditoría no asignables", detalle: "El motor no pudo asociar los problemas reportados por el auditor con ningún archivo o agente responsable.", queHacer: "Asigna los hallazgos a los archivos y fases correspondientes antes de pedir reparación.", gravedad: "error" },
  "UNSAFE_PATH": { titulo: "Ruta de archivo potencialmente peligrosa", detalle: "La ruta especificada intenta vulnerar el perímetro de seguridad del sistema.", gravedad: "error" },
  "UNVERIFIABLE_OBJECTIVE": { titulo: "Objetivo técnico no comprobable", detalle: "El objetivo planteado no define criterios técnicos que el motor pueda medir o auditar mediante pruebas.", queHacer: "Define criterios de aceptación comprobables mediante pruebas automatizadas.", gravedad: "error" },
  "UNVERIFIED": { titulo: "Componente pendiente de verificación", detalle: "El estado del componente no ha sido certificado aún por los mecanismos del motor.", gravedad: "aviso" },
  "UNVERIFIED_OBJECTIVES": { titulo: "Objetivos pendientes de verificar", detalle: "Existen objetivos de la misión que no han podido ser acreditados de forma concluyente.", gravedad: "error" },
  "UNVERIFIED_PHASE": { titulo: "Fase pendiente de verificación técnica", detalle: "La fase ha concluido su trabajo pero todavía no ha sido verificada formalmente.", gravedad: "error" },
  "VALID": { titulo: "Validación superada correctamente", detalle: "Todos los criterios evaluados cumplen las condiciones requeridas.", gravedad: "exito" },
  "VERIFIED": { titulo: "Verificación completada con éxito", detalle: "El resultado final fue verificado y aprobado formalmente.", gravedad: "exito" },
  "VERIFYING": { titulo: "Comprobación técnica en curso", detalle: "El motor está ejecutando las verificaciones de pruebas y auditoría.", gravedad: "info" },
  "WORKFLOW_FAILED": { titulo: "Flujo de trabajo interrumpido por error", detalle: "La secuencia automatizada de tareas se detuvo debido a un fallo irrecuperable.", gravedad: "error" },
  "WORKTREE_EXISTS": { titulo: "El espacio de trabajo de Git ya existe", detalle: "La carpeta de trabajo indicada ya está creada en el sistema de archivos.", gravedad: "error" },
  "WORKTREE_NAME_TOO_LONG": { titulo: "Nombre del espacio de trabajo de Git demasiado largo", detalle: "El nombre asignado al worktree de Git supera la longitud segura soportada por el sistema.", queHacer: "Usa un nombre más corto para la rama o directorio de trabajo.", gravedad: "error" },
  "WRITE_SCOPE": { titulo: "Ámbito de escritura no permitido", detalle: "Las rutas autorizadas para escribir contienen directorios no permitidos por la política.", gravedad: "error" },
  "WRONG_TYPE": { titulo: "Tipo de dato incorrecto", detalle: "El valor proporcionado no corresponde con el tipo de dato exigido por el esquema.", gravedad: "error" },
}

const AGENT_NAMES: Record<string, string> = {
  antigravity: "Antigravity",
  codex: "Codex",
  claude: "Claude",
}

function normalizeAgent(name?: string | null): string {
  if (!name) return "El agente"
  const low = name.toLowerCase().trim()
  return AGENT_NAMES[low] ?? (name.charAt(0).toUpperCase() + name.slice(1))
}

function parsePhaseName(rawPhase: string): string {
  const p = rawPhase.toLowerCase().trim()
  if (p === "implementation" || p === "implementer") return "implementación"
  if (p === "audit" || p === "auditor") return "auditoría"
  if (p === "supervisor" || p === "planner" || p === "plan") return "planificación"
  const repairMatch = p.match(/^repair-?(\d+)$/)
  if (repairMatch) return `reparación ${repairMatch[1]}`
  if (p === "repair") return "reparación"
  return rawPhase
}

function humanizarCodigo(codigo: string): string {
  return codigo.toLowerCase().replace(/[_-]+/g, " ").trim()
}

export function explicar(
  codigo: string,
  contexto?: { agente?: string; fase?: string; detalle?: unknown; gravedad?: Gravedad }
): Explicacion {
  const codeTrimmed = (codigo ?? "").trim()
  const detalleStr = typeof contexto?.detalle === "string" ? contexto.detalle : JSON.stringify(contexto?.detalle ?? "")

  // 1. Direct match in catalogue
  if (CATALOGO[codeTrimmed]) {
    const entry = CATALOGO[codeTrimmed]
    return {
      titulo: entry.titulo,
      detalle: entry.detalle,
      queHacer: entry.queHacer,
      gravedad: contexto?.gravedad ?? entry.gravedad,
      codigo: codeTrimmed,
    }
  }

  // 2. Dynamic provider agent pattern: "<agente> <fase> timed out" | "ERROR" | "exited N"
  const agentErrMatch = codeTrimmed.match(/^(\w+)\s+(.+?)\s+(timed out|ERROR|exited\s+\d+)$/i)
  if (agentErrMatch) {
    const rawAgent = agentErrMatch[1]
    const rawPhase = agentErrMatch[2]
    const rawAction = agentErrMatch[3].trim()

    const agente = normalizeAgent(rawAgent)
    const fase = parsePhaseName(rawPhase)
    const combinedDetail = `${codeTrimmed} ${detalleStr}`

    if (rawAction.toLowerCase() === "timed out") {
      return {
        titulo: `${agente} agotó el tiempo en la ${fase}`,
        detalle: `El proceso de ${agente} agotó el tiempo límite asignado durante la ${fase} y no pudo completarse.`,
        queHacer: "Aumenta el tiempo límite de ejecución o divide la tarea en pasos más pequeños.",
        gravedad: "error",
        codigo: codeTrimmed,
      }
    }

    if (rawAction.toUpperCase() === "ERROR") {
      if (combinedDetail.includes("503") || combinedDetail.toUpperCase().includes("UNAVAILABLE")) {
        const provDetalle =
          agente.toLowerCase() === "antigravity"
            ? "de Google"
            : agente.toLowerCase() === "claude"
            ? "de Anthropic"
            : agente.toLowerCase() === "codex"
            ? "de OpenAI"
            : "del proveedor"
        return {
          titulo: `${agente} no pudo terminar su ${fase}`,
          detalle: `${agente} no pudo terminar su parte: su servicio respondió "no disponible" (503). Suele ser un fallo temporal ${provDetalle}; vuelve a intentarlo.`,
          queHacer: "Vuelve a intentarlo en unos instantes.",
          gravedad: "error",
          codigo: codeTrimmed,
        }
      }
      if (combinedDetail.includes("429") || combinedDetail.toUpperCase().includes("RATE_LIMIT")) {
        return {
          titulo: `${agente} alcanzó el límite de peticiones en su ${fase}`,
          detalle: `El servicio del proveedor devolvió un límite de tasa (429). Espera a que se restablezca la cuota del servicio.`,
          queHacer: "Espera unos momentos antes de reintentar.",
          gravedad: "error",
          codigo: codeTrimmed,
        }
      }
      if (combinedDetail.toLowerCase().includes("overloaded")) {
        return {
          titulo: `${agente} no pudo completar su ${fase} por sobrecarga`,
          detalle: `Los servidores del proveedor están temporalmente sobrecargados de solicitudes.`,
          queHacer: "Vuelve a intentarlo en unos instantes.",
          gravedad: "error",
          codigo: codeTrimmed,
        }
      }
      return {
        titulo: `${agente} no pudo terminar su ${fase}`,
        detalle: `${agente} no pudo terminar su parte en la ${fase}. Revisa los detalles técnicos o los registros del motor.`,
        queHacer: "Revisa los registros técnicos del agente para ver la causa del error.",
        gravedad: "error",
        codigo: codeTrimmed,
      }
    }

    if (rawAction.toLowerCase().startsWith("exited")) {
      return {
        titulo: `${agente} terminó inesperadamente en su ${fase}`,
        detalle: `El subproceso de ${agente} finalizó de forma anómala con código (${rawAction}).`,
        queHacer: "Verifica los detalles técnicos para depurar el fallo.",
        gravedad: "error",
        codigo: codeTrimmed,
      }
    }
  }

  // 3. Dynamic families by prefix
  if (codeTrimmed.startsWith("ORCH_M0S_")) {
    return {
      titulo: "No se pudo preparar el espacio de trabajo de un agente",
      detalle: "El motor no pudo confirmar que la carpeta de trabajo de Git es la que él creó, y por seguridad detuvo la ejecución. No es un error del código generado.",
      queHacer: "Revisa el estado de la carpeta de trabajo de Git y vuelve a enviar la orden.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }
  if (codeTrimmed.startsWith("ORCH_M0F_")) {
    return {
      titulo: "Fallo en el flujo de simulación del motor",
      detalle: "La ejecución del flujo de simulación o demostración no pudo completarse por una incoherencia en los datos.",
      queHacer: "Verifica el estado del proyecto y vuelve a lanzar la simulación.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }
  if (codeTrimmed.startsWith("ORCH_M05B3_")) {
    return {
      titulo: "Error en la gestión de sesión del espacio de trabajo",
      detalle: "No se pudo acceder o actualizar la sesión solicitada en el almacén de datos del espacio de trabajo.",
      queHacer: "Recupera la sesión más reciente o crea una nueva.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }
  if (codeTrimmed.startsWith("ORCH_M05B1_")) {
    return {
      titulo: "Comprobación del intermediario de comandos rechazada",
      detalle: "El intermediario de ejecución detuvo el comando por una comprobación de seguridad en los argumentos o rutas.",
      queHacer: "Comprueba los argumentos de ejecución permitidos en la configuración.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }
  if (codeTrimmed.startsWith("ORCH_M05B2_") || codeTrimmed.startsWith("ORCH_M05B5_")) {
    return {
      titulo: "Error de verificación en el motor M0.5",
      detalle: "El motor detectó una inconsistencia técnica durante la coordinación de tareas en el entorno M0.5.",
      queHacer: "Consulta los registros técnicos o reinicia la sesión.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }
  if (codeTrimmed.startsWith("ORCH_M0D_")) {
    return {
      titulo: "Fallo en la inicialización del entorno",
      detalle: "La inicialización de las carpetas y servicios base de la demostración no pudo completarse.",
      queHacer: "Verifica que las rutas y permisos sean correctos.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }
  if (codeTrimmed.startsWith("ORCH_M0_")) {
    return {
      titulo: "Error de orquestación del motor",
      detalle: "El motor detectó una incoherencia en la preparación o el plan de la misión.",
      queHacer: "Revisa la configuración de la misión antes de ejecutarla.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }
  if (codeTrimmed.startsWith("ORCH_M1C1_") || codeTrimmed.startsWith("ORCH_M1C4_")) {
    return {
      titulo: "Error en el lanzador del motor",
      detalle: "El subsistema del lanzador reportó un fallo durante la preparación o coordinación de la corrida.",
      queHacer: "Revisa los parámetros del lanzador o consulta el registro.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }
  if (codeTrimmed.startsWith("ORCH_MVP_SUPERVISED_")) {
    return {
      titulo: "Fallo en el flujo supervisado",
      detalle: "El flujo de supervisión supervisada detectó una incoherencia de seguridad.",
      queHacer: "Consulta los detalles técnicos o reinicia la sesión.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }
  if (codeTrimmed.startsWith("TASK_NOT_")) {
    return {
      titulo: "Estado de la tarea incompatible",
      detalle: "La tarea se encuentra en un estado que no admite la acción solicitada.",
      queHacer: "Espera a que la tarea complete su transición actual.",
      gravedad: "error",
      codigo: codeTrimmed,
    }
  }

  // 4. Honest generic fallback for unknown codes
  const grav = contexto?.gravedad ?? "error"
  const humanizado = humanizarCodigo(codeTrimmed)
  return {
    titulo: grav === "aviso" ? "Aviso del motor" : "El motor detuvo la ejecución por una comprobación de seguridad",
    detalle: `${humanizado}. Revisa los detalles técnicos o consulta el registro.`,
    gravedad: grav,
    codigo: codeTrimmed,
  }
}

export function explicarEvento(evento: RunEvent): { texto: string; gravedad: Gravedad } | null {
  if (!evento || !evento.type) return null

  // 1. Esconder o suprimir el ruido técnico
  if (evento.type === "provider_output" || evento.type === "test_output") {
    return null
  }
  if (evento.type === "provider_state" && (evento as any).final !== true) {
    return null
  }

  const agente = normalizeAgent((evento as any).agent ?? (evento as any).provider)
  const faseRaw = (evento as any).phase ? String((evento as any).phase) : ""
  const fase = faseRaw ? parsePhaseName(faseRaw) : ""

  switch (evento.type) {
    case "run_started":
      return {
        texto: `Inicio de ejecución (${(evento as any).mode ?? "individual"})`,
        gravedad: "info",
      }

    case "phase_started": {
      const idx = (evento as any).phase_index ?? (evento as any).phase_id ?? ""
      const titulo = (evento as any).title ? ` (${(evento as any).title})` : ""
      return {
        texto: `Iniciando fase ${idx}${titulo}`.trim(),
        gravedad: "info",
      }
    }

    case "phased_plan_proposed": {
      const phasesCount = Array.isArray((evento as any).phases) ? (evento as any).phases.length : "?"
      return {
        texto: `Propuesta de plan por fases recibida (${phasesCount} fases)`,
        gravedad: "info",
      }
    }

    case "plan_created":
      return {
        texto: "Plan de la misión establecido y sellado",
        gravedad: "info",
      }

    case "mission_planned":
      return {
        texto: `${agente} completó la planificación de la misión`,
        gravedad: "info",
      }

    case "scheduler_state":
      return {
        texto: "El motor organizó el plan",
        gravedad: "info",
      }

    case "worktree_created":
      return {
        texto: "Espacio de trabajo seguro de Git preparado",
        gravedad: "info",
      }

    case "sandbox_applied":
      return {
        texto: "Entorno aislado (sandbox) aplicado correctamente",
        gravedad: "info",
      }

    case "provider_started": {
      const role = String((evento as any).role ?? "")
      if (role === "supervisor" || role === "planner" || fase === "planificación") {
        const idx = (evento as any).phase_index ? `fase ${(evento as any).phase_index} ` : ""
        const faseLabel = fase ? `(${fase})` : ""
        return {
          texto: `${agente} está planificando la ${idx}${faseLabel}`.trim(),
          gravedad: "info",
        }
      }
      if (role === "auditor" || fase === "auditoría") {
        return {
          texto: `${agente} está auditando${fase ? ` la fase (${fase})` : ""}`,
          gravedad: "info",
        }
      }
      return {
        texto: `${agente} inició su ${fase ? `fase de ${fase}` : "tarea"}`,
        gravedad: "info",
      }
    }

    case "provider_state":
      return {
        texto: `${agente}: paso de ejecución completado`,
        gravedad: "info",
      }

    case "provider_completed": {
      const filesCount = Array.isArray((evento as any).files)
        ? (evento as any).files.length
        : Array.isArray((evento as any).changed_files)
        ? (evento as any).changed_files.length
        : null
      const filesSuffix = filesCount !== null ? ` (${filesCount} archivo${filesCount === 1 ? "" : "s"})` : ""
      return {
        texto: `${agente} terminó su ${fase || "tarea"}${filesSuffix}`,
        gravedad: "exito",
      }
    }

    case "provider_failed": {
      const rawErr = String((evento as any).error ?? "fallo desconocido")
      const errExpl = explicar(rawErr, { agente, fase })
      return {
        texto: `${agente} falló en su ${fase || "tarea"}: ${errExpl.titulo}`,
        gravedad: "error",
      }
    }

    case "scope_checked":
      return {
        texto: (evento as any).ok
          ? "Comprobación de alcance: correcta, sin infracciones"
          : "Comprobación de alcance: se detectaron archivos fuera del límite",
        gravedad: (evento as any).ok ? "exito" : "error",
      }

    case "candidate_created": {
      const count = Array.isArray((evento as any).files) ? (evento as any).files.length : 0
      return {
        texto: `Candidato de código registrado (${count} archivo${count === 1 ? "" : "s"})`,
        gravedad: "info",
      }
    }

    case "dependency_preflight_completed":
      return {
        texto: "Comprobación previa de dependencias superada",
        gravedad: "info",
      }

    case "dependencies_installed":
      return {
        texto: "Dependencias del proyecto instaladas correctamente",
        gravedad: "exito",
      }

    case "tests_started":
      return {
        texto: "Iniciando ejecución de pruebas automatizadas",
        gravedad: "info",
      }

    case "tests_completed": {
      const passed = (evento as any).passed ?? 0
      const total = (evento as any).total ?? 0
      const ok = (evento as any).exit_code === 0 && (evento as any).failed === 0
      return {
        texto: `El motor ejecutó las pruebas: ${passed} de ${total} correctas`,
        gravedad: ok ? "exito" : "error",
      }
    }

    case "audit_completed": {
      const verdict = (evento as any).verdict
      const findings = Array.isArray((evento as any).findings) ? (evento as any).findings : []
      if (verdict === "PASS") {
        const obs = findings.length > 0 ? ` con ${findings.length} observación(es)` : ""
        return {
          texto: `El auditor aprobó el resultado${obs}`,
          gravedad: "exito",
        }
      }
      if (verdict === "REPAIR") {
        const blockingCount = findings.length || 1
        return {
          texto: `El auditor pidió una reparación: ${blockingCount} problema${blockingCount === 1 ? "" : "s"} bloqueante${blockingCount === 1 ? "" : "s"}`,
          gravedad: "aviso",
        }
      }
      if (verdict === "BLOCK") {
        return {
          texto: "El auditor bloqueó la entrega por problemas críticos",
          gravedad: "error",
        }
      }
      return {
        texto: `Auditoría completada con veredicto ${verdict ?? "desconocido"}`,
        gravedad: "info",
      }
    }

    case "audit_reply_rejected":
      return {
        texto: "Respuesta del auditor rechazada por formato no válido",
        gravedad: "error",
      }

    case "phased_plan_rejected":
      return {
        texto: "Plan por fases rechazado por el validador",
        gravedad: "error",
      }

    case "repair_requested": {
      const ciclo = (evento as any).cycle ?? 1
      return {
        texto: `Solicitud de reparación enviada al implementador (ciclo ${ciclo})`,
        gravedad: "aviso",
      }
    }

    case "phase_completed": {
      const p = (evento as any).phase ? ` (${(evento as any).phase})` : ""
      return {
        texto: `Fase completada${p}`,
        gravedad: "exito",
      }
    }

    case "run_finished": {
      const status = (evento as any).status
      if (status === "VERIFIED") {
        return {
          texto: "Ejecución finalizada con éxito y verificada",
          gravedad: "exito",
        }
      }
      if (status === "CANCELLED") {
        return {
          texto: "Ejecución cancelada por el usuario",
          gravedad: "aviso",
        }
      }
      return {
        texto: "Ejecución finalizada con errores",
        gravedad: "error",
      }
    }

    // Eventos nuevos de A6
    case "provider_retry": {
      const prov = normalizeAgent((evento as any).provider)
      const attempt = (evento as any).attempt ?? 1
      const reason = (evento as any).reason
      let motivo = "reintentando llamada"
      if (reason === "PROVIDER_UNAVAILABLE") motivo = "servicio no disponible"
      else if (reason === "PROVIDER_RATE_LIMIT") motivo = "límite de tasa alcanzado"
      else if (reason === "PROVIDER_OVERLOADED") motivo = "servicio sobrecargado"
      else if (reason === "PROVIDER_CONNECTION_ERROR") motivo = "error de conexión"
      return {
        texto: `${prov}: ${motivo}, reintentando (${attempt}/2)`,
        gravedad: "aviso",
      }
    }

    case "codex_doctor_probe": {
      const attempt = (evento as any).attempt ?? 1
      const pStatus = (evento as any).provider_reachability?.status
      const wStatus = (evento as any).websocket_reachability?.status
      let estadoRed = "correcta"
      if (pStatus === "BLOCKED" || wStatus === "BLOCKED") {
        estadoRed = "bloqueada"
      } else if (pStatus === "WARNING" || wStatus === "WARNING") {
        estadoRed = "con aviso"
      }
      return {
        texto: `Comprobando la red de Codex (intento ${attempt}): ${estadoRed}`,
        gravedad: estadoRed === "correcta" ? "exito" : estadoRed === "con aviso" ? "aviso" : "error",
      }
    }

    default:
      return {
        texto: humanizarCodigo(evento.type),
        gravedad: "info",
      }
  }
}
