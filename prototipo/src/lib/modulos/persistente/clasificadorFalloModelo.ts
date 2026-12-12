import type { EvidenciaFase, TareaObjetivo } from './contrato';
import { causaConcreta, detalleFalloFase, motivoLegible } from './textoHumanoModelo';
import { comandoLimpio } from './trazaEventos';
import { nombreProveedor } from './resumenFases';

export type SeveridadFallo = 'sin_resultados' | 'reintentado' | 'fallo';

export interface ClasificacionFallo {
  severidad: SeveridadFallo;
  causa: string;
  etiqueta: string;
}

export interface EntradaFallo {
  comando?: string | null;
  codigoSalida?: number | null;
  salida?: string | null;
  detail?: string | null;
  crudo?: string | null;
  motivo?: string | null;
  error?: string | null;
  failedTestOutput?: string | null;
  testOutput?: string | null;
  esperaCuota?: TareaObjetivo['espera_cuota'];
  etiquetaPaso?: string | null;
  reintentado?: boolean;
  esFase?: boolean;
}

const PROVEEDOR_RE = /\b(codex|claude|gemini|antigravity|agy)\b/i;
const BUSQUEDA_RE = /(?:^|[|;&]\s*)(?:rg|grep|egrep|fgrep|ag|ack|find)\b/i;
const LECTURA_RE = /(?:^|[|;&]\s*)(?:ls|cat|head|tail|stat|test|\[|readlink|file|wc|sed|awk|rg|grep|find)\b/i;
const ANSI_RE = /\x1b\[[0-9;]*[a-zA-Z]/g;

function limpiarTexto(valor?: string | null): string {
  return (valor ?? '').replace(ANSI_RE, '').trim();
}

function extraerCodigo(entrada: EntradaFallo, combinado: string): number | undefined {
  if (typeof entrada.codigoSalida === 'number' && Number.isFinite(entrada.codigoSalida)) {
    return entrada.codigoSalida;
  }
  const match = combinado.match(/(?:exit(?:_code)?|c[oó]digo(?: de salida)?)\s*[=:]?\s*(\d+)\b/i);
  return match ? Number(match[1]) : undefined;
}

function formatearHoraUnix(unix: number): string | null {
  const fecha = new Date(unix * 1000);
  if (!Number.isFinite(fecha.getTime())) return null;
  return `${fecha.getHours()}:${String(fecha.getMinutes()).padStart(2, '0')}`;
}

function detectarProveedor(texto: string): string {
  const m = texto.match(PROVEEDOR_RE)?.[1]?.toLowerCase();
  if (!m) return 'El agente';
  if (m === 'agy') return 'Antigravity';
  return m.charAt(0).toUpperCase() + m.slice(1);
}

function detectarCuota(entrada: EntradaFallo, texto: string): string | null {
  if (entrada.esperaCuota) {
    const nombre = nombreProveedor(entrada.esperaCuota.agente).replace(/\s*\([^)]+\)$/, '');
    const hora = entrada.esperaCuota.hora_conocida ? formatearHoraUnix(entrada.esperaCuota.hasta_unix) : null;
    return hora
      ? `${nombre} alcanzó su límite de uso; vuelve a las ${hora}.`
      : `${nombre} alcanzó su límite de uso; se reintentará automáticamente.`;
  }
  if (!/CEREBRO_CUPOS_ESPERA|hit your \d+[- ](?:hour|day) limit|usage limit|rate limit|quota exceeded|sin cuota|l[ií]mite de uso|429 Too Many Requests/i.test(texto)) {
    return null;
  }
  const proveedor = detectarProveedor(texto);
  const unix = texto.match(/reinicio en Unix (\d+)/i)?.[1];
  if (unix) {
    const hora = formatearHoraUnix(Number(unix));
    if (hora) return `${proveedor} alcanzó su límite de uso; vuelve a las ${hora}.`;
  }
  const horaLocal = texto.match(/vuelve a las (\d{1,2}:\d{2})/i)?.[1];
  if (horaLocal) return `${proveedor} alcanzó su límite de uso; vuelve a las ${horaLocal}.`;
  const reset = texto.match(/resets?\s+(?:at\s+)?(\d{1,2}(?::\d{2})?\s*(?:am|pm)?)/i)?.[1]?.trim();
  if (reset) return `${proveedor} alcanzó su límite de uso; vuelve a las ${reset}.`;
  return `${proveedor} alcanzó su límite de uso.`;
}

function detectarPruebaFallida(texto: string): string | null {
  if (!texto) return null;
  // pytest: FAILED path/test.py::test_name - AssertionError: ...
  const pytest = texto.match(/FAILED\s+[^\s:]+::([A-Za-z0-9_.\[\]-]+)(?:\s*-\s*([^\n]+))?/);
  if (pytest) {
    const nombre = pytest[1];
    const asercion = (pytest[2] ?? texto.match(/^E\s+(?:AssertionError:\s*)?(.+)$/m)?.[1] ?? '').trim();
    return asercion
      ? `La prueba \`${nombre}\` falló: ${recortar(asercion, 160)}.`
      : `Falló la prueba \`${nombre}\`.`;
  }
  // cargo test: test mod::name ... FAILED  +  panicked at ...: assertion ...
  const cargo = texto.match(/test\s+([A-Za-z0-9_:]+)\s+\.\.\.\s+FAILED/);
  if (cargo) {
    const nombre = cargo[1].split('::').pop() ?? cargo[1];
    const panico = texto.match(/panicked at [^:\n]+:\d+:\d+:\s*\n?([^\n]+)/)?.[1]?.trim()
      ?? texto.match(/assertion\s+[^\n]+/i)?.[0]?.trim();
    return panico
      ? `La prueba \`${nombre}\` falló: ${recortar(panico, 160)}.`
      : `Falló la prueba \`${nombre}\`.`;
  }
  // bun test / vitest / jest: (fail) nombre  o  ✕ nombre  o  FAIL ...
  const jsTest = texto.match(/^\s*(?:\(fail\)|[✕✗×])\s+([^\n[\]()]+?)(?:\s+\[[\d.]+m?s\])?$/m);
  if (jsTest) {
    const nombre = jsTest[1].trim();
    const expected = texto.match(/Expected:\s*([^\n]+)/)?.[1]?.trim();
    const received = texto.match(/Received:\s*([^\n]+)/)?.[1]?.trim();
    const asercion = expected && received
      ? `esperaba ${recortar(expected, 70)} y recibió ${recortar(received, 70)}`
      : (texto.match(/(?:AssertionError|error:\s*expect\([^\n]+)/i)?.[0]?.trim() ?? '');
    return asercion
      ? `La prueba \`${nombre}\` falló: ${recortar(asercion, 160)}.`
      : `Falló la prueba \`${nombre}\`.`;
  }
  // go test: --- FAIL: TestName
  const goTest = texto.match(/---\s+FAIL:\s+([A-Za-z0-9_/]+)/);
  if (goTest) {
    const detalle = texto.match(/^\s+[^\s:]+\.go:\d+:\s*(.+)$/m)?.[1]?.trim();
    return detalle
      ? `La prueba \`${goTest[1]}\` falló: ${recortar(detalle, 160)}.`
      : `Falló la prueba \`${goTest[1]}\`.`;
  }
  // Aserción sin nombre de prueba identificable
  const asercionSuelta = texto.match(/^(?:E\s+)?AssertionError:\s*(.+)$/m)?.[1]?.trim();
  if (asercionSuelta) return `Falló una prueba: ${recortar(asercionSuelta, 160)}.`;
  return null;
}

function detectarArchivoFaltante(texto: string): string | null {
  if (!/No such file or directory|ENOENT|FileNotFoundError|cannot access/i.test(texto)) return null;
  const ruta = texto.match(/['"`]([^'"`\n]+)['"`]:?\s*(?:No such file or directory|cannot access)/i)?.[1]
    ?? texto.match(/(?:No such file or directory|ENOENT)[^'"`\n]*['"`]([^'"`\n]+)['"`]/i)?.[1]
    ?? texto.match(/:\s*([^\s:]+):\s*No such file or directory/i)?.[1];
  return ruta ? (ruta.split(/[/\\]/).pop() || ruta) : '';
}

function primeraLineaUtil(texto: string): string {
  const lineas = texto.split(/\r?\n/);
  for (const bruta of lineas) {
    const linea = bruta.trim()
      .replace(/^(?:FAILED|BLOCKED|BLOQUEO|ERROR|SUPERVISOR_EXIT_NONZERO|IMPLEMENTER_NONZERO_EXIT):\s*/i, '')
      .replace(/^\d+:\s*(?:stdout|stderr|respuesta):\s*/i, '')
      .trim();
    if (!linea) continue;
    if (/^(?:stderr|stdout)\s*:\s*(?:\{\}|\[\])?;?$/i.test(linea)) continue;
    if (/^[\[\]{}(),;:]+$/.test(linea)) continue;
    if (/^(?:Command exited with code|exit(?:_code)?\s*[=:]|c[oó]digo\s+\d+$)/i.test(linea)) continue;
    if (/^\{"type"\s*:/.test(linea)) continue;
    if (/^at\s+\S+\s+\(/.test(linea)) continue;
    return recortar(linea, 200);
  }
  return '';
}

function recortar(texto: string, max: number): string {
  const limpio = texto.replace(/\s+/g, ' ').trim();
  return limpio.length > max ? limpio.slice(0, max - 1).trimEnd() + '…' : limpio;
}

function esSinCoincidencias(comando: string, etiqueta: string, codigo: number | undefined, salida: string): boolean {
  const esBusqueda = BUSQUEDA_RE.test(comando) || /^Busc[oó]\b/i.test(etiqueta);
  if (!esBusqueda) return false;
  if (codigo !== undefined && codigo !== 1) return false;
  const sinRuido = salida
    .replace(/^(?:c[oó]digo\s+1(?:\s*·.*)?|exit(?:_code)?\s*[=:]?\s*1)$/gim, '')
    .trim();
  if (!sinRuido) return true;
  return /^(?:0 matches|no matches found|no files found)$/i.test(sinRuido);
}

/**
 * Clasifica deterministamente la causa real de un fallo de paso o de fase en lenguaje llano.
 * Distingue fallos sin importancia (búsqueda sin resultados, lectura de archivo inexistente,
 * paso reintentado) de fallos reales que detienen un paso o la fase.
 */
export function clasificarFallo(entrada: EntradaFallo): ClasificacionFallo {
  const comando = comandoLimpio(entrada.comando ?? undefined) ?? '';
  const etiqueta = entrada.etiquetaPaso?.trim() ?? '';
  const salidaPruebas = [entrada.failedTestOutput, entrada.testOutput].map(limpiarTexto).filter(Boolean).join('\n');
  const salidaPrincipal = [entrada.salida, entrada.error, entrada.motivo, entrada.detail, entrada.crudo]
    .map(limpiarTexto).filter(Boolean).join('\n');
  const todo = [salidaPruebas, salidaPrincipal].filter(Boolean).join('\n');
  const codigo = extraerCodigo(entrada, todo);

  // 1. Búsqueda sin coincidencias (grep/rg/find con exit 1 y sin error real): no es un error real.
  if (!entrada.esFase && esSinCoincidencias(comando, etiqueta, codigo, limpiarTexto(entrada.salida) || limpiarTexto(entrada.detail))) {
    const causa = /\bfind\b/i.test(comando)
      ? 'La búsqueda de archivos no encontró coincidencias; no es un error real.'
      : 'La búsqueda no encontró coincidencias (grep sale con 1 cuando no hay resultados); no es un error real.';
    return { severidad: 'sin_resultados', etiqueta: 'Sin resultados', causa };
  }

  // 2. Comando de lectura que no encontró un archivo en un paso del agente: no detiene la fase.
  const archivoFaltante = detectarArchivoFaltante(todo);
  if (!entrada.esFase && archivoFaltante !== null && (LECTURA_RE.test(comando) || /^(?:Ley[oó]|Revis[oó])\b/i.test(etiqueta))) {
    const causa = archivoFaltante
      ? `No existe «${archivoFaltante}» en esta copia; no es un error real.`
      : 'El archivo consultado no existe en esta copia; no es un error real.';
    return { severidad: 'sin_resultados', etiqueta: 'Sin resultados', causa };
  }

  const envolver = (causa: string): ClasificacionFallo => entrada.reintentado
    ? { severidad: 'reintentado', etiqueta: 'Reintentado', causa: `${causa.replace(/\.$/, '')}. El agente reintentó y siguió.` }
    : { severidad: 'fallo', etiqueta: 'Falló', causa };

  // 3. Cuota / límite de uso del proveedor (con hora si está disponible).
  const cuota = detectarCuota(entrada, todo);
  if (cuota) return envolver(cuota);
  const concreta = causaConcreta([etiqueta, comando, todo].join('\n'));
  if (concreta) return envolver(concreta);

  // 4. Pruebas fallidas con nombre de prueba y aserción.
  const prueba = detectarPruebaFallida(salidaPruebas || todo);
  if (prueba) return envolver(prueba);

  // 5. Comando no encontrado o dependencia faltante.
  const paquete = todo.match(/(?:cannot find (?:module|package)|no module named)\s+['"](?:@[\w.-]+\/)?([\w.-]+)['"]/i)?.[1];
  if (paquete) {
    return envolver(`Falta \`${paquete}\`: no se instalaron las dependencias del proyecto.`);
  }
  const programa = todo.match(/command not found:\s*([\w.-]+)/i)?.[1]
    ?? todo.match(/(?:^|[:\s])([\w.-]+):\s*(?:command not found|not found)\b/im)?.[1];
  if (programa || codigo === 127) {
    return envolver(programa
      ? `Falta \`${programa}\`: no está instalado o no se instalaron las dependencias.`
      : 'Falta un programa necesario (código 127): revisa las dependencias instaladas.');
  }

  // 6. Permiso denegado por el sandbox / sistema.
  if (/\bTEST_SANDBOX_CANARY_FAILED\b|sandbox-exec|sandbox_apply|operation not permitted|permission denied|EACCES|EPERM|permiso denegado/i.test(todo)) {
    return envolver('El sandbox o el sistema denegó el permiso para ejecutar esta operación.');
  }

  // 7. Red bloqueada / sin conexión.
  if (/ENETUNREACH|ENOTFOUND|EAI_AGAIN|ECONNREFUSED|could not resolve|network (?:is unreachable|disabled)|sin conexi[oó]n|sin (?:acceso a )?(?:red|internet)/i.test(todo)) {
    return envolver('La red está bloqueada o no hubo conexión con el servicio.');
  }

  // 8. Tiempo agotado / silencio.
  if (/ETIMEDOUT|timed?\s*out|tiempo (?:agotado|de espera)|se agot[oó] el tiempo|\bSILENCIO\b/i.test(todo)) {
    return envolver('Se agotó el tiempo de espera antes de recibir respuesta.');
  }

  // 9. Conflicto de Git.
  if (/\bCONFLICTO_INTEGRACION\b|CONFLICT \(|merge conflict|patch failed|cannot apply|would be overwritten by merge/i.test(todo)) {
    return envolver('Hay un conflicto de Git con la rama base al integrar los cambios.');
  }

  // 10. Alcance / archivos protegidos.
  if (/\b(?:SCOPE_VIOLATION|OUT_OF_SCOPE|PROTECTED_PATH|PATH_ESCAPE|FINDING_OUT_OF_SCOPE)\b/i.test(todo)) {
    return envolver(motivoLegible(todo));
  }

  // 11. Archivo inexistente (cuando sí detiene el paso o la fase).
  if (archivoFaltante !== null) {
    return envolver(archivoFaltante
      ? `No se encontró el archivo \`${archivoFaltante}\`.`
      : 'No se encontró un archivo necesario para completar el paso.');
  }

  // 12. Códigos conocidos de fase (auth, preparación, presupuesto, auditoría, etc.).
  const detalleConocido = detalleFalloFase(entrada.motivo ?? '', entrada.error ?? undefined);
  const genericos = new Set([
    '',
    'No se pudo completar la fase.',
    'Hay información adicional sobre esta fase.',
    'La fase quedó bloqueada.',
    'El agente no pudo completar la fase.',
    'El agente terminó con un error.',
    'El supervisor terminó con un error. Consulta su salida en Evidencia.',
  ]);
  if (detalleConocido && !genericos.has(detalleConocido) && detalleConocido !== limpiarTexto(entrada.motivo)) {
    return envolver(detalleConocido);
  }

  // 13. Fallback determinista: primera línea útil del stderr/salida real.
  const linea = primeraLineaUtil(limpiarTexto(entrada.salida) || limpiarTexto(entrada.error) || limpiarTexto(entrada.detail) || limpiarTexto(entrada.crudo) || limpiarTexto(entrada.motivo));
  if (linea) return envolver(linea);
  if (codigo !== undefined) return envolver(`El comando terminó con código de salida ${codigo} sin entregar detalles.`);
  return envolver('El paso terminó con error sin entregar detalles en la salida.');
}

const PROPIOS = /^(?:Codex|Claude|Gemini|Antigravity|Git|Vite|Playwright|macOS|HTTP|API|SQL|`)/;

const ARTICULO: Record<string, string> = {
  misión: 'la misión', objetivo: 'el objetivo', fase: 'la fase', corrida: 'la corrida',
  pregunta: 'la pregunta', tarea: 'la tarea',
};

/**
 * Motivos que el motor escribe como frase nominal («Misión cancelada por el operador»)
 * y que no se leen bien detrás de «No se completó porque …». Devuelve la oración ya
 * redactada para ir después de «porque», o undefined si el motivo no es de este tipo.
 */
export function redactarMotivoNominal(motivo?: string | null): string | undefined {
  const texto = limpiarTexto(motivo)
    .replace(/^(?:FAILED|BLOCKED|BLOQUEO|RUN_CANCELLED|SILENCIO)\s*:\s*/i, '')
    .replace(/^RUN_CANCELLED\s*:\s*/i, '')
    .trim();
  if (!texto) return undefined;
  const sujeto = (palabra: string) => ARTICULO[palabra.toLowerCase()];

  let m = texto.match(/^(Pregunta) y (tarea) canceladas por el operador\b/i);
  if (m) return 'el operador canceló la pregunta y la tarea';
  m = texto.match(/^(Misión|Objetivo|Fase|Corrida|Pregunta|Tarea) (?:cancelad[oa]|detenid[oa]) por el operador\b/i);
  if (m) return `el operador canceló ${sujeto(m[1])}`;
  m = texto.match(/^(Misión|Objetivo|Fase|Corrida|Pregunta|Tarea) descartad[oa] por el operador\b/i);
  if (m) return `el operador descartó ${sujeto(m[1])}`;
  if (/^Corrida interrumpida por reinicio de la app\b/i.test(texto)) return 'la corrida se interrumpió al reiniciarse la app';
  m = texto.match(/^(Misión|Objetivo|Fase|Corrida|Tarea) interrumpid[oa]\b/i);
  if (m) return `se interrumpió ${sujeto(m[1])}`;
  if (/^Reinicio solicitado por el operador\b/i.test(texto)) return 'el operador pidió reiniciar la corrida';
  if (/^El worktree de la fase se perdió/i.test(texto)) return 'se perdió la copia de trabajo de la fase; hay que revisarla y volver a ejecutarla';
  if (/^Agotadas todas las variantes autorizadas para la tarea\b/i.test(texto)) return 'se agotaron todas las variantes autorizadas para la tarea';
  if (/^Límite de fases por corrida alcanzado\b/i.test(texto)) return 'se alcanzó el límite de fases por corrida';
  if (/^confirme una base Git que incluya las dependencias\b/i.test(texto)) return 'falta confirmar una base Git que incluya las dependencias';
  if (/^integre la rama de la dependencia\b/i.test(texto)) return 'falta integrar la rama de la dependencia antes de ejecutar esta fase';
  m = texto.match(/^IMPLEMENTER_NONZERO_EXIT\s*:\s*Implementador (\w+) salió con (\d+)/i);
  if (m) return `${detectarProveedor(m[1])} terminó con código de salida ${m[2]}`;
  m = texto.match(/^AUDIT_DIFF_TRUNCADO\b.*?([\d.,]+) archivos/i);
  if (m) return `los cambios de ${m[1]} archivos superan el tamaño que la revisión puede leer`;
  return undefined;
}

function minusculaInicial(causa: string): string {
  if (PROPIOS.test(causa)) return causa;
  // Siglas o códigos técnicos (p. ej. «HTTP», «IMPLEMENTER_…») se dejan como vienen.
  if (/^[A-ZÁÉÍÓÚÑ]{2}/.test(causa)) return causa;
  return causa.charAt(0).toLowerCase() + causa.slice(1);
}

/**
 * Devuelve «No se completó porque …» para una fase fallida, bloqueada o detenida.
 */
export function causaNoCompletada(fase: TareaObjetivo, evidencia?: EvidenciaFase): string | undefined {
  const esFallo = ['fallida', 'fallida_auditoria', 'bloqueada', 'parcial'].includes(fase.estado)
    || (fase.estado === 'esperando_aprobacion' && (
      /^(?:FAILED:|BLOQUEO:|SILENCIO:|CEREBRO_CUPOS_ESPERA:|Corrida interrumpida|Misión cancelada)/.test(fase.motivo)
      || evidencia?.status === 'FAILED'
    ));
  if (!esFallo) return undefined;

  const redactado = redactarMotivoNominal(fase.motivo);
  if (redactado) return `No se completó porque ${redactado}.`;

  const clasificacion = clasificarFallo({
    motivo: fase.motivo,
    error: evidencia?.error,
    failedTestOutput: evidencia?.extra?.failed_test_output,
    testOutput: evidencia?.extra?.test_output,
    esperaCuota: fase.espera_cuota,
    esFase: true,
  });
  const causa = clasificacion.causa.trim();
  if (!causa) return undefined;
  if (/^no se complet[oó] porque /i.test(causa)) return causa;
  const cuerpo = minusculaInicial(causa);
  return `No se completó porque ${cuerpo}`;
}
