import { lenguajeLlano } from './hechosActividadModelo';

const motivos: Record<string, string> = {
  AUDIT_BUDGET_EXHAUSTED: 'Se agotó la cuota reservada para revisar los cambios.',
  BUDGET_EXHAUSTED: 'Se agotó la cuota de la tarea.',
  IMPLEMENTER_NO_CHANGES: 'El agente terminó sin guardar cambios.',
  NO_CHANGES: 'No hay cambios para revisar.',
  IMPLEMENTER_FAILED: 'El agente no pudo completar la fase.',
  IMPLEMENTER_NONZERO_EXIT: 'El agente terminó con un error.',
  MANIFEST_INVALID: 'La configuración de la fase no es válida.',
  SUPERVISOR_PLAN_FAILED: 'No se pudo preparar el plan de la fase.',
  CLAUDE_AUTH_FAILED: 'Claude no pudo usar tu sesión. Vuelve a iniciar sesión en Claude.',
  SUPERVISOR_JSON_INVALID: 'El supervisor devolvió un plan con un formato inválido.',
  PREPARACION_FALLIDA: 'No se pudieron instalar o preparar las dependencias en la copia de la fase.',
  PREPARACION_SIN_APROBAR: 'Falta aprobar la preparación de dependencias del proyecto antes de correr las pruebas.',
  PREPARACION_INTEGRIDAD: 'La preparación de dependencias modificó archivos del repositorio.',
  PREPARACION_INVALIDA: 'La configuración de preparación del proyecto no es válida.',
  SCOPE_VIOLATION: 'La fase cambió archivos fuera del alcance aprobado.',
  OUT_OF_SCOPE: 'La fase cambió archivos fuera del alcance aprobado.',
  PROTECTED_PATH: 'La fase intentó cambiar un archivo protegido.',
  PATH_ESCAPE: 'La fase intentó acceder a una ruta fuera de su carpeta de trabajo.',
  FINDING_OUT_OF_SCOPE: 'La revisión encontró un problema fuera del alcance de la fase.',
  AUDIT_UNPARSEABLE: 'No se pudo interpretar el resultado de la revisión.',
  AUDITOR_DIFF_UNAVAILABLE: 'La revisión no pudo obtener los cambios de la fase.',
  TESTS_EXEC_FAILED: 'No se pudieron ejecutar las pruebas.',
  TESTS_COMMAND_EMPTY: 'No hay un comando de pruebas configurado ni detectado para este proyecto.',
  CANDIDATE_PATH_INVALID: 'Una ruta del proyecto no pasó la validación de seguridad al preparar las pruebas.',
  CANDIDATE_PATH_SYMLINK: 'Hay un enlace simbólico en el proyecto que impide preparar las pruebas.',
  CANDIDATE_PATH_IO: 'No se pudo leer un archivo del proyecto al preparar las pruebas.',
  CANDIDATE_CHANGED_DURING_TESTS: 'Las pruebas modificaron archivos del proyecto mientras se ejecutaban.',
  TEST_SANDBOX_CANARY_FAILED: 'No se pudo comprobar que el entorno de pruebas fuera seguro. Revisa la preparación de la fase y vuelve a intentarlo.',
  TESTS_REQUIRED_FOR_PASS: 'La fase necesita pruebas aprobadas para completar la revisión.',
  AUDITOR_VERDICT_INVALID: 'La respuesta del auditor no incluyó una decisión válida. Puedes volver a auditar.',
  AUDITOR_BLOCK: 'La revisión encontró un problema que impide continuar.',
  AUDITOR_PASS: 'La revisión de los cambios fue aprobada.',
  TEMPLATE_AUDIT: 'La revisión de la plantilla requiere atención.',
  MAX_REPAIRS_EXCEEDED: 'Se alcanzó el máximo de intentos de corrección.',
  CEREBRO_PREGUNTA: 'El agente necesita una respuesta para continuar.',
  CONFLICTO_INTEGRACION: 'Los cambios de la fase tienen conflictos con la rama base.',
  CANCELLED: 'La fase fue cancelada.',
  INTERRUPTED: 'La corrida se interrumpió antes de terminar.',
  SILENCIO: 'La corrida se detuvo tras un periodo sin actividad.',
};

function interpretarDetalleFalloFase(motivo: string, error?: string | null): string {
  const registro = error?.trim() || motivo.trim();
  if (!registro) return '';
  const concreta = causaConcreta([motivo, error].filter(Boolean).join('\n'));
  if (concreta) return concreta;
  if (/\bvite: command not found\b/i.test(registro))
    return 'Falta Vite en la copia de la fase. Aprueba la instalación de las dependencias del proyecto.';
  if (limiteProveedor(registro)) return 'El supervisor alcanzó el límite de uso del proveedor.';
  const resumen = motivoLegible(registro);
  const respuesta = registro.match(/\brespuesta: (.*?)(?:; (?:stdout|stderr):|$)/s)?.[1].trim();
  const detalle = (respuesta || registro.replace(/^(?:[A-Z][A-Z0-9_]*(?::\s*|$))+/, '')).split(/\r?\n/)[0].trim();
  if (Object.values(motivos).includes(resumen) && resumen !== motivos.SUPERVISOR_PLAN_FAILED) return resumen;
  if (/^\d+: (?:stdout|respuesta):/i.test(detalle)) return 'El supervisor terminó con un error. Consulta su salida en Evidencia.';
  return detalle ? detalle.slice(0, 300) : motivoLegible(motivo || registro);
}

function limiteProveedor(registro: string) {
  return /hit your \d+[- ](?:hour|day) limit/i.test(registro);
}

export function registrosFase(...registros: (string | null | undefined)[]): string[] {
  return [...new Set(registros.map(registro => registro?.trim()).filter((registro): registro is string => !!registro))];
}

export function motivoLegible(motivo: string | null | undefined): string {
  let detalle = motivo?.trim() ?? '';
  if (!detalle) return '';
  let bloqueada = false;
  let fallida = false;
  const codigos: string[] = [];
  // Un resultado puede envolver el mismo código varias veces.
  for (let prefijo; (prefijo = detalle.match(/^([A-Z][A-Z0-9_]*)(?:\s*:\s*|\s*$)/)); ) {
    const codigo = prefijo[1];
    detalle = detalle.slice(prefijo[0].length);
    bloqueada ||= codigo === 'BLOCKED' || codigo === 'BLOQUEO';
    fallida ||= codigo === 'FAILED';
    codigos.push(codigo);
  }
  for (const codigo of codigos.reverse()) {
    if (codigo === 'REPAIR_NO_CHANGES') {
      return detalle.startsWith('La reparación no cambió nada:')
        ? detalle.split(/\r?\n/)[0].slice(0, 200)
        : 'La reparación no cambió nada: el problema sigue.';
    }
    if (codigo === 'CEREBRO_CUPOS_ESPERA') {
      const unix = detalle.match(/reinicio en Unix (\d+)/)?.[1];
      const fecha = unix ? new Date(Number(unix) * 1000) : undefined;
      if (fecha && Number.isFinite(fecha.getTime())) {
        const hora = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium', timeStyle: 'short' }).format(fecha);
        return `Agente sin cuota. Disponible el ${hora}.`;
      }
      return detalle ? `En espera de cuota. ${detalle}.` : 'En espera de cuota. Consulta Cuotas para confirmar la disponibilidad.';
    }
    if (codigo === 'AUDIT_DIFF_TRUNCADO') {
      const archivo = detalle.match(/el parche de\s+(.+?)\s+tiene\s+\d/i)?.[1]
        ?? detalle.match(/^(.+?)\s+\([\d.,]+ caracteres\):/)?.[1];
      return archivo ? `La revisión no pudo leer todos los cambios: ${archivo} es demasiado grande.`
        : 'La revisión no pudo leer todos los cambios porque superan el tamaño permitido.';
    }
    if (Object.hasOwn(motivos, codigo)) return motivos[codigo];
  }
  if (bloqueada) {
    if (/^presupuesto de invocaciones agotado/i.test(detalle)) return motivos.BUDGET_EXHAUSTED;
    if (/manifiesto no es válido/i.test(detalle)) return motivos.MANIFEST_INVALID;
    return 'La fase quedó bloqueada.';
  }
  return fallida ? 'No se pudo completar la fase.' : 'Hay información adicional sobre esta fase.';
}


function interpretarTextoHumano(valor?: string | null) {
  const tecnico = valor?.trim();
  if (!tecnico) return { mensaje: '', tecnico };
  const concreta = causaConcreta(tecnico);
  if (concreta) return { mensaje: concreta, tecnico };
  if (limiteProveedor(tecnico)) return { mensaje: 'El agente alcanzó el límite de uso del proveedor.', tecnico };
  if (/Error opening .*select\/sh: Operation not permitted/i.test(tecnico))
    return { mensaje: 'macOS impidió abrir el intérprete de comandos. Revisa los permisos o vuelve a abrir la terminal del proyecto.', tecnico };
  if (/AUDIT_DIFF_TRUNCADO/.test(tecnico)) {
    const archivos = tecnico.match(/([\d.,]+) archivos/i)?.[1];
    const resumen = archivos ? `El auditor no pudo revisar todo el cambio de ${archivos} archivos.` : motivoLegible(tecnico);
    return { mensaje: `${resumen} Puedes volver a auditar por partes.`, tecnico };
  }
  const veredicto = { PASS: 'El auditor aprobó los cambios.', BLOCK: 'El auditor encontró un problema que debes revisar antes de continuar.', FAIL: 'Los cambios requieren correcciones.', REPAIR: 'El auditor pidió corregir los cambios antes de continuar.', INCOMPLETE: 'La revisión quedó incompleta. Puedes reintentarla.' };
  if (Object.hasOwn(veredicto, tecnico)) return { mensaje: veredicto[tecnico as keyof typeof veredicto], tecnico };
  if (/^(?:El agente|El auditor|La fase|La revisión|La reparación|Inicia sesión|Revisa los permisos) /i.test(tecnico)
      && tecnico.length <= 300 && !/[{}\n]/.test(tecnico) && !/\b[A-Z]+_[A-Z_]+\b/.test(tecnico))
    return { mensaje: tecnico, tecnico };
  const motivo = motivoLegible(tecnico);
  return { mensaje: motivo === 'Hay información adicional sobre esta fase.' ? 'No se pudo completar este paso. Vuelve a intentarlo.' : motivo, tecnico };
}

const numero = new Intl.NumberFormat('es-CR', { maximumFractionDigits: 2 });
const moneda = new Intl.NumberFormat('es-CR', { minimumFractionDigits: 2, maximumFractionDigits: 4 });
function cantidad(valor: number) {
  if (valor >= 1_000_000) return `${numero.format(valor / 1_000_000)} M`;
  if (valor >= 1_000) return `${numero.format(valor / 1_000)} mil`;
  return numero.format(valor);
}

export function usoLegible(crudo?: string) {
  if (!crudo) return '';
  try {
    const dato = JSON.parse(crudo);
    const uso = dato?.usage ?? dato?.message?.usage;
    if (!uso) return '';
    const cifras = [
      [uso.input_tokens ?? uso.prompt_tokens, 'de entrada'],
      [uso.cached_input_tokens ?? uso.cache_read_input_tokens ?? uso.input_tokens_details?.cached_tokens, 'desde caché'],
      [uso.cache_creation_input_tokens, 'guardados en caché'],
      [uso.output_tokens ?? uso.completion_tokens, 'de salida'],
    ] as const;
    const partes = cifras.flatMap(([valor, etiqueta]) => typeof valor === 'number' && Number.isFinite(valor) && valor >= 0 ? [`${cantidad(valor)} ${etiqueta}`] : []);
    const costo = uso.cost_usd ?? dato.cost_usd ?? dato.total_cost_usd;
    if (typeof costo === 'number' && Number.isFinite(costo) && costo >= 0) partes.push(`costo ${moneda.format(costo)} USD`);
    return partes.join(' · ');
  } catch { return ''; }
}

export function auditoriaLegible(crudo?: string) {
  if (!crudo) return '';
  try {
    const dato = JSON.parse(crudo.trim().replace(/^```(?:json)?\s*|\s*```$/gi, ''));
    const veredicto = dato?.audit_raw_verdict ?? dato?.verdict;
    if (typeof veredicto !== 'string') return '';
    const archivos = Array.isArray(dato.reviewed_files) ? dato.reviewed_files.length : undefined;
    const hallazgos = dato.audit_findings ?? dato.findings;
    const cantidad = Array.isArray(hallazgos) ? hallazgos.length : undefined;
    return [
      textoHumano(veredicto.trim().toUpperCase()).mensaje,
      archivos === undefined ? undefined : `${numero.format(archivos)} ${archivos === 1 ? 'archivo revisado' : 'archivos revisados'}`,
      cantidad === undefined ? undefined : `${numero.format(cantidad)} ${cantidad === 1 ? 'hallazgo' : 'hallazgos'}`,
    ].filter(Boolean).join(' · ');
  } catch { return ''; }
}

export function causaConcreta(registro: string): string {
  if (/EADDRINUSE/.test(registro) && /prueba|test|bun|port 0/i.test(registro))
    return 'Las pruebas intentaron abrir un puerto y el entorno no lo permitió.';
  if (/REPAIR_REPEATED_CAUSE|La reparación repite el mismo fallo:/.test(registro)) {
    if (/EADDRINUSE/.test(registro)) return 'La reparación repite el mismo fallo: las pruebas no pudieron abrir un puerto local.';
    const causa = registro.match(/La reparación repite el mismo fallo:\s*([^\n]+)/)?.[1];
    const respaldo = 'La reparación repite el mismo fallo. La fase se detuvo para evitar más intentos iguales.';
    return causa ? lenguajeLlano(`La reparación repite el mismo fallo: ${causa}`, respaldo) : respaldo;
  }
  if (/ARRANQUE_FALLIDO|servidor disponible|captura|captur|arranque/i.test(registro)) {
    // Solo se publica un comando de arranque reconocido, nunca la salida del proceso.
    const comando = registro.match(/comando=(bun(?: --bun)? run [\w:.-]+(?: --host 127\.0\.0\.1 --port \d+ --strictPort)?|python3 -m uvicorn [\w.:]+ --host 127\.0\.0\.1 --port \d+);/)?.[1];
    const inicio = comando ? `El arranque «${comando}»` : 'El arranque de la app para la captura';
    if (/sandbox_apply|sandbox-exec.*Operation not permitted/i.test(registro))
      return `${inicio} no pudo crear el entorno aislado porque el sistema lo denegó.`;
    const codigo = registro.match(/causa=exit (-?\d+)/)?.[1]
      ?? (!/causa=/.test(registro) ? registro.match(/código(?: de salida)?\s*(-?\d+)/i)?.[1] : undefined);
    if (codigo) return `${inicio} terminó con código ${codigo} antes de responder.`;
    if (/causa=timeout|timed?\s*out|tiempo (?:agotado|de espera)|se agotó el tiempo/i.test(registro))
      return `${inicio} agotó el tiempo de espera sin responder.`;
    if (/causa=sin_puerto|no dejó un servidor|no.*puerto/i.test(registro))
      return `${inicio} terminó sin abrir el puerto local esperado.`;
  }
  return '';
}

function interpretarFalloTraza(registro = '') {
  if (/\bCLAUDE_PRIVATE_SESSION_REQUIRED\b/.test(registro))
    return 'Claude no tiene un token para trabajar aislado. Genéralo con «claude setup-token» y guárdalo con scripts/guardar-token-claude.sh, o elige otro agente.';
  const repositorio = registro.match(/(?:Guarda los cambios del repositorio|Vuelve a la rama|El repositorio cambió durante el análisis)[^\n]{0,240}/);
  if (repositorio) return repositorio[0];
  const concreta = causaConcreta(registro);
  if (concreta) return concreta;
  if (/\bTEST_SANDBOX_CANARY_FAILED\b/.test(registro)) return motivos.TEST_SANDBOX_CANARY_FAILED;
  const paquete = nombreDeDependencia(registro.match(/(?:cannot find (?:module|package)|no module named)\s+['"](?:@[\w.-]+\/)?([\w.-]+)['"]/i)?.[1]);
  if (paquete) return 'La ejecución no pudo arrancar porque falta una herramienta o librería: '
    + (paquete.toLowerCase() === 'playwright' ? 'Playwright' : paquete) + '. Revisa las dependencias del proyecto.';
  if (/ERR_MODULE_NOT_FOUND|MODULE_NOT_FOUND|ModuleNotFoundError|cannot find (?:module|package)/i.test(registro))
    return 'Falta una herramienta o librería. Revisa las dependencias del proyecto.';
  const programa = registro.match(/command not found:\s*([\w.-]+)/i)
    ?? registro.match(/(?:^|[:\s])([\w.-]+):\s*(?:command not found|not found)\b/im);
  if (programa || /(?:exit(?:_code)?|código(?: de salida)?)\s*[=:]?\s*127\b/i.test(registro)) {
    const nombre = programa?.[1]?.toLowerCase() === 'rtk' ? undefined : nombreDeDependencia(programa?.[1]);
    return (nombre ? 'Falta un programa: ' + nombre + '.' : 'Falta un programa necesario para este paso.')
      + ' Revisa que esté instalado y vuelve a intentarlo.';
  }
  if (/sin conexi[oó]n|sin (?:acceso a )?(?:red|internet)|network (?:is unreachable|disabled)|could not resolve|ENETUNREACH|ENOTFOUND|EAI_AGAIN/i.test(registro))
    return 'No hubo acceso a internet. Revisa la conexión y vuelve a intentarlo.';
  if (/timed?\s*out|ETIMEDOUT|tiempo (?:agotado|de espera)|se agotó el tiempo/i.test(registro))
    return 'Se agotó el tiempo de espera. Vuelve a intentar el paso.';
  if (/permission denied|operation not permitted|EACCES|EPERM|permiso denegado/i.test(registro))
    return 'El sistema denegó el permiso para este paso. Revisa los permisos y vuelve a intentarlo.';
  if (limiteProveedor(registro)) return 'El agente alcanzó el límite de uso del proveedor.';
  const codigo = registro.match(/\b[A-Z][A-Z0-9]+(?:_[A-Z0-9]+)+\b/g)?.find(c => Object.hasOwn(motivos, c));
  if (codigo) return motivos[codigo];
  return 'El paso falló. Vuelve a intentarlo o revisa las dependencias del proyecto.';
}

function nombreDeDependencia(nombre?: string) {
  return nombre && /[a-z]/.test(nombre) ? nombre.replace(/[-_.]+/g, ' ').trim() : '';
}

export function falloTrazaLegible(registro = '') {
  return lenguajeLlano(interpretarFalloTraza(registro));
}

export function detalleFalloFase(motivo: string, error?: string | null): string {
  return lenguajeLlano(interpretarDetalleFalloFase(motivo, error));
}

export function textoHumano(valor?: string | null) {
  const resultado = interpretarTextoHumano(valor);
  return { ...resultado, mensaje: lenguajeLlano(resultado.mensaje) };
}
