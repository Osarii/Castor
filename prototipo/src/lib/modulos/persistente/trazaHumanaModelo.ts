import { textoPublicable, lenguajeLlano } from './hechosActividadModelo';
import { formatoDuracion, limitar } from '$lib/ui/trazaTiempo';
import { comandoLimpio } from './trazaEventos';
import { auditoriaLegible, falloTrazaLegible } from './textoHumanoModelo';
import { clasificarFallo, type ClasificacionFallo, type SeveridadFallo } from './clasificadorFalloModelo';
import { tieneRelojPropio, type SpanTraza } from './trazaModelo';

type Frases = readonly [enCurso: string, terminada: string];
const etapas: Record<string, Frases> = {
  proyecto: ['Preparando el proyecto', 'Preparó el proyecto'],
  dependencias: ['Instalando lo que necesita el proyecto', 'Instaló las dependencias'],
  supervisor: ['está preparando el plan', 'planificó la fase'],
  implementador: ['está haciendo los cambios', 'hizo los cambios'],
  resumen: ['está resumiendo el trabajo', 'resumió el trabajo'],
  pruebas: ['Probando que todo funcione', 'Probó que todo funcionara'],
  captura: ['Tomando una captura de la pantalla', 'Tomó una captura de la pantalla'],
  auditor: ['revisa el trabajo', 'revisó el trabajo'],
  destrabador: ['Está diagnosticando el bloqueo', 'Destrabador'],
  integracion: ['Integrando los cambios', 'Integró los cambios'],
  bloqueo: ['El sistema requiere atención', 'El sistema impidió continuar'],
  evidencia: ['Reuniendo evidencia', 'Reunió evidencia'],
  trabajo: ['está trabajando en la fase', 'trabajó en la fase'],
  apoyo: ['Un agente de apoyo está colaborando', 'Un agente de apoyo colaboró'],
};

const propositos: Record<string, Frases> = {
  interfaz: ['Está verificando la interfaz', 'Probó la verificación de la interfaz'],
  pruebas: ['Está corriendo las pruebas', 'Corrió las pruebas'],
  dependencias: ['Está instalando las dependencias', 'Instaló las dependencias'],
  captura: ['Está levantando la app para la captura', 'Levantó la app para la captura'],
  compilacion: ['Está compilando la app', 'Compiló la app'],
  intentoCompilacion: ['Está compilando la app', 'Intentó compilar la app'],
  busqueda: ['Está buscando información', 'Buscó información'],
  red: ['Está consultando un servicio', 'Consultó un servicio'],
  cambios: ['Está revisando los cambios', 'Revisó los cambios'],
  plan: ['Está actualizando el plan', 'Actualizó el plan'],
  archivos: ['Está revisando la lista de archivos', 'Revisó la lista de archivos'],
  otro: ['Está haciendo una comprobación', 'Hizo una comprobación'],
};

const tareasDeEtapa: Record<string, string> = {
  proyecto: 'preparar el proyecto', dependencias: 'instalar las dependencias', supervisor: 'planificar la fase',
  implementador: 'hacer los cambios', resumen: 'resumir el trabajo', pruebas: 'probar los cambios',
  captura: 'tomar una captura de la pantalla', auditor: 'revisar el trabajo', integracion: 'integrar los cambios',
  destrabador: 'diagnosticar el bloqueo',
  evidencia: 'reunir evidencia', trabajo: 'completar el trabajo', apoyo: 'ayudar en la fase',
};

export interface HitoTraza extends SpanTraza {
  resumen?: string;
  archivos: string[];
  fallo?: string;
  severidadFallo?: SeveridadFallo;
  registros: string[];
  marcas: readonly SpanTraza[];
}

const proveedores = ['Claude', 'Codex', 'Gemini', 'Antigravity'];
const respuesta = /^(?:Respondió|Mensaje del agente)/;
const edicion = /^(?:Editó|Escribió|Cambió)(?:\s|$)/;
const lectura = /^(?:Leyó|Revisó archivos)(?:\s|$)/;
const nombreCapitalizado = (texto: string) => texto.charAt(0).toUpperCase() + texto.slice(1);

export function archivoAmigable(ruta: string) {
  const base = (ruta.split(/[/\\]/).pop() ?? '').replace(/^\./, '').replace(/(?:\.[a-z\d]+)+$/gi, '');
  const palabras = base.replace(/([a-z\d])([A-Z])/g, '$1 $2').replace(/[-_.]+/g, ' ')
    .replace(/[^\p{L}\p{N} ]/gu, ' ').replace(/\s+/g, ' ').trim();
  return palabras ? nombreCapitalizado(palabras.toLowerCase()) : '';
}

function etapaDe(span: SpanTraza) {
  const rol = span.agente?.rol;
  const texto = span.label.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  if (span.kind === 'agent' && span.parentId) return 'apoyo';
  if (/resumen|redactor/.test(texto)) return 'resumen';
  if (rol === 'supervisor' || rol === 'planificador') return 'supervisor';
  if (rol === 'implementador' || rol === 'ejecutor') return 'implementador';
  if (rol === 'redactor') return 'resumen';
  if (rol === 'auditor') return 'auditor';
  if (rol === 'destrabador' || texto === 'destrabador') return 'destrabador';
  if (rol === 'verificador' || /pruebas|verific/.test(texto)) return 'pruebas';
  if (/instaland|dependencias/.test(texto)) return 'dependencias';
  if (/prepar|copia de trabajo/.test(texto)) return 'proyecto';
  if (/captura/.test(texto)) return 'captura';
  if (/integra/.test(texto)) return 'integracion';
  if (/bloqueo del sistema/.test(texto)) return 'bloqueo';
  return /evidencia/.test(texto) ? 'evidencia' : 'trabajo';
}

function proposito(span: SpanTraza) {
  const comando = comandoLimpio(span.comando) ?? '';
  const texto = [comando, span.label, span.resumen].join(' ');
  if (/\b(?:verify|verificar)[-:_\w]*(?:ui|interfaz)\b|\b(?:playwright|cypress)\s+test\b/i.test(texto)) return 'interfaz';
  if (/\b(?:tests?|pruebas|pytest|vitest|jest)\b/i.test(texto)) return 'pruebas';
  if (/\b(?:bun|npm|pnpm|yarn|pip|cargo)\s+(?:install|ci|add)\b/i.test(comando)) return 'dependencias';
  if (/\b(?:run\s+dev|vite\s+--host|npm\s+start|bun\s+dev|tauri\s+dev)\b/i.test(comando)) return 'captura';
  if (/\b(?:build|check|compile|tsc)\b/i.test(comando)) return 'compilacion';
  if (/\bgit\s+(?:diff|status|show|log)\b/i.test(comando)) return 'cambios';
  if (/^(?:ls|find)\b|^(?:Listó archivos)/i.test(comando || span.resumen || span.label)) return 'archivos';
  if (/\b(?:curl|wget)\b|(?:consultó|buscó en) la web/i.test(texto)) return 'red';
  if (/^(?:rg|grep)\b|^Buscó/i.test(comando || span.label)) return 'busqueda';
  if (/^Actualizó/i.test(span.label)) return 'plan';
  return 'otro';
}

function archivosDe(spans: readonly SpanTraza[]) {
  const rutas = new Set(spans.flatMap(span => span.rutas ?? [...(span.resumen ?? span.label).matchAll(/«([^»]+)»/g)].map(m => m[1])));
  const visibles = [...rutas].filter(textoPublicable);
  return { cantidad: visibles.length, nombres: [...new Set(visibles.map(archivoAmigable).filter(Boolean))] };
}

export function mensajeDeTraza(texto?: string) {
  if (!texto) return '';
  const auditoria = auditoriaLegible(texto);
  if (auditoria) return auditoria;
  // shortcut: conserva frases de prosa y omite bloques o líneas técnicos, ampliar si el proveedor entrega un resumen estructurado.
  const limpio = texto.replace(/\x60{3}[\s\S]*?(?:\x60{3}|$)/g, '')
    .replace(/!\[[^\]]*\]\([^)]+\)/g, '').replace(/\[([^\]]+)\]\([^)]+\)/g, '$1');
  return limpio.split(/\n+|(?<=[.!?])\s+(?=[\p{Lu}¿¡])/u).map(linea => linea.trim()
    .replace(/^(?:#{1,6}|[-*>]|\d+[.)])\s+/, '').replace(/[*~]/g, '').trim())
    .filter(linea => textoPublicable(linea) && /^[¿¡«"'\p{L}]/u.test(linea)
      && /\b(?:el|la|los|las|un|una|que|para|del|hice)\b|\b(?:completé|cambié|revisé|probé)(?=\W|$)/i.test(linea)
      && !/[/\\{}\[\]\x60_$|<>:=]|(?:^|\s)--?\w|\b[\w-]+\.(?:[a-z]{1,8})\b|\b(?:exit|stdout|stderr|json|tool|span|io|gpt-[\w.-]+|claude-[\w.-]+|gemini-[\w.-]+|o[134](?:-mini)?|stack trace)\b/i.test(linea)
      && !/\b(?:npm|bun|git|cargo|node|curl|cd|rtk|sudo|pnpm|yarn|python\d*|bash|zsh)\s+[\w-]+|\b(?:ERR[A-Z]\w*|E[A-Z]{4,})\b|^(?:at |error\b|warning\b)/.test(linea))
    .slice(0, 2).join(' ').slice(0, 245).trim();
}

const falloGenericoTraza = falloTrazaLegible();

function diagnostico(span: SpanTraza, reintentado = false): ClasificacionFallo {
  const clasificacion = clasificarFallo({
    comando: span.comando,
    salida: span.salida,
    detail: span.detail,
    crudo: span.crudo,
    etiquetaPaso: span.label,
    reintentado,
  });
  if (clasificacion.severidad !== 'fallo') return clasificacion;
  const combinado = [span.label, span.comando, span.salida, span.detail, span.crudo].filter(Boolean).join('\n');
  const legado = falloTrazaLegible(combinado);
  const tieneDetalleEspecifico = /La prueba `|Falló la prueba `|vuelve a las /i.test(clasificacion.causa);
  if (legado !== falloGenericoTraza && !tieneDetalleEspecifico) {
    return { ...clasificacion, causa: legado };
  }
  return clasificacion;
}

function tieneRegistro(span: SpanTraza) {
  return Boolean(span.comando || span.salida || span.crudo || span.detail);
}

function hijosDe(spans: SpanTraza[], padre: string, activa: boolean) {
  const grupos = new Map<string, SpanTraza[]>();
  for (const span of spans) {
    if (respuesta.test(span.label) || span.status === 'queued') continue;
    const clave = span.label.startsWith('Se recortó la salida') ? `recorte:${span.id}`
      : edicion.test(span.label) ? 'edicion' : lectura.test(span.resumen ?? span.label) ? 'lectura'
      : span.kind === 'model' ? 'enfoque' : span.kind === 'tool' ? proposito(span)
      : span.status === 'error' ? 'otro' : undefined;
    if (!clave) continue;
    const grupo = grupos.get(clave);
    if (grupo) grupo.push(span);
    else grupos.set(clave, [span]);
  }
  return [...grupos].map(([clave, grupo]): HitoTraza => {
    const ultima = grupo[grupo.length - 1];
    if (clave.startsWith('recorte:')) {
      return { ...ultima, id: padre + ':' + clave, parentId: padre, resumen: ultima.detail,
        archivos: [], registros: [], marcas: [ultima] };
    }
    const enCurso = activa && ultima.status === 'running' && tieneRelojPropio(ultima);
    const estado = enCurso ? 'running' : ultima.status === 'running' ? 'queued' : ultima.status;
    const archivos = archivosDe(grupo);
    const cantidad = archivos.cantidad;
    const frases = propositos[clave === 'compilacion' && estado === 'error' ? 'intentoCompilacion' : clave];
    const label = clave === 'enfoque' ? 'Pensó el enfoque'
      : clave === 'lectura' ? cantidad ? 'Revisó ' + cantidad + (cantidad === 1 ? ' archivo' : ' archivos') : 'Revisó archivos'
      : clave === 'edicion' ? cantidad === 1 && archivos.nombres.length ? 'Cambió «' + archivos.nombres[0] + '»'
        : cantidad ? 'Cambió ' + cantidad + ' archivos' : 'Hizo cambios en archivos'
      : frases[enCurso ? 0 : 1];
    const diagError = estado === 'error' ? diagnostico(ultima) : undefined;
    const previoFallido = estado === 'ok' ? grupo.slice(0, -1).reverse().find(span => span.status === 'error') : undefined;
    const diagReintento = previoFallido ? diagnostico(previoFallido, true) : undefined;
    const sinResultados = diagError?.severidad === 'sin_resultados';
    const estadoFinal = sinResultados ? 'ok' : estado;
    const marcas = grupo.map(span => {
      const status = span.status === 'running'
      ? enCurso && span === ultima ? 'running' as const : 'ok' as const
      : sinResultados && span.status === 'error' ? 'ok' as const : span.status;
      const end = tieneRelojPropio(span) || span.duracionReal ? span.end : span.start;
      return span.status === status && span.end === end ? span : { ...span, status, end };
    });
    const fallo = diagError?.causa ?? diagReintento?.causa;
    const severidadFallo = diagError?.severidad ?? diagReintento?.severidad;
    const registros = [...grupo].reverse().filter(tieneRegistro).map(span => span.id);
    const intento = frases ? grupo.length : undefined;
    return {
      id: padre + ':' + clave, parentId: padre, label, kind: ultima.kind, status: estadoFinal, attempt: intento,
      start: marcas.reduce((min, span) => Math.min(min, span.start), ultima.start),
      end: marcas.reduce((max, span) => Math.max(max, span.end), ultima.start),
      archivos: archivos.nombres, fallo: fallo ? lenguajeLlano(fallo) : undefined, severidadFallo, registros, marcas,
    };
  }).sort((a, b) => a.start - b.start);
}

export function agruparTrazaHumana(spans: readonly SpanTraza[], activa: boolean): HitoTraza[] {
  const porId = new Map(spans.map(span => [span.id, span]));
  const etapasPorClave = new Map<string, { intentos: SpanTraza[]; hijos: SpanTraza[]; tipo: string }>();
  const agrupacion = new Map<string, string>();
  const evidenciaInicial: SpanTraza[] = [];
  for (const span of spans) {
    if (span.parentId && span.kind !== 'agent' && porId.has(span.parentId)) continue;
    const tipo = etapaDe(span);
    if (tipo === 'evidencia' && span.status === 'ok' && span.end <= span.start) {
      if (tieneRegistro(span)) evidenciaInicial.push(span);
      continue;
    }
    if (span.kind !== 'agent' && span.end <= span.start && span.status === 'ok' && !tieneRegistro(span) && tipo === 'trabajo') continue;
    const proveedor = proveedores.find(nombre => nombre === span.agente?.nombre);
    const clave = tipo + (tipo === 'apoyo' ? ':' + span.id : span.kind === 'agent' ? ':' + (proveedor ?? 'agente') : '');
    let etapa = etapasPorClave.get(clave);
    if (!etapa) etapasPorClave.set(clave, etapa = { tipo, intentos: [], hijos: [] });
    etapa.intentos.push(span);
    agrupacion.set(span.id, clave);
  }
  const etapasOrdenadas = [...etapasPorClave.entries()].sort(([, a], [, b]) => a.intentos[0].start - b.intentos[0].start);
  for (const span of spans) {
    if (agrupacion.has(span.id)) continue;
    let padre = span.parentId;
    while (padre && !agrupacion.has(padre)) padre = porId.get(padre)?.parentId;
    const etapa = padre ? etapasPorClave.get(agrupacion.get(padre)!) : undefined;
    if (etapa) etapa.hijos.push(span);
  }
  for (const evidencia of evidenciaInicial) {
    etapasOrdenadas.find(([, etapa]) => etapa.intentos[0].start >= evidencia.start)?.[1].hijos.push(evidencia);
  }
  return etapasOrdenadas.flatMap(([id, { intentos, hijos, tipo }]): HitoTraza[] => {
    const ultima = intentos[intentos.length - 1];
    const estado = ultima.status === 'running' && !activa ? 'queued' : ultima.status;
    const proveedor = proveedores.find(nombre => nombre === ultima.agente?.nombre);
    const sujeto = proveedor ?? (ultima.kind === 'agent' || tipo === 'resumen' ? 'El agente' : '');
    const verbo = etapas[tipo][estado === 'running' ? 0 : 1];
    const label = (estado === 'error' || estado === 'queued') && tareasDeEtapa[tipo]
      ? (sujeto ? sujeto + ' intentó ' : 'Se intentó ') + tareasDeEtapa[tipo]
      : sujeto && /^\p{Ll}/u.test(verbo)
      ? sujeto + ' ' + verbo : sujeto && tipo === 'pruebas' ? sujeto + (estado === 'running' ? ' está probando los cambios' : ' probó los cambios')
      : nombreCapitalizado(verbo);
    const grupos = hijosDe(hijos, id, estado === 'running');
    const mensajes = [...hijos].reverse().filter(span => respuesta.test(span.label));
    const resumen = (tipo === 'auditor' ? auditoriaLegible(ultima.crudo) : '')
      || (tipo === 'resumen' ? mensajeDeTraza(ultima.resumen) : '')
      || mensajes.map(span => mensajeDeTraza(span.label === 'Respondió' ? span.detail : span.crudo ?? span.detail)).find(Boolean)
      || grupos.slice(0, 3).map(grupo => grupo.label + (grupo.status === 'error' && grupo.fallo ? ' y encontró un problema.' : '.')).join(' ');
    const fallos = grupos.filter(grupo => grupo.status === 'error' && grupo.fallo);
    const registros = [...new Set([
      ...fallos.flatMap(grupo => grupo.registros),
      ...[ultima, ...[...hijos].reverse(), ...intentos.slice(0, -1).reverse()].filter(tieneRegistro).map(span => span.id),
    ])];
    const diagEtapa = estado === 'error'
      ? (fallos.at(-1)?.fallo ? { severidad: 'fallo' as const, causa: fallos.at(-1)!.fallo! } : diagnostico(ultima))
      : undefined;
    const fallo = diagEtapa?.causa;
    const severidadFallo = diagEtapa?.severidad;
    const tokens = intentos.filter(span => span.tokens != null).map(span => span.tokens!);
    const start = [...intentos, ...hijos].reduce((min, span) => Math.min(min, span.start), ultima.start);
    const finHijos = hijos.reduce((max, span) => Math.max(max, span.duracionReal ? span.end : span.start), ultima.start);
    const end = [...intentos, ...grupos].reduce((max, span) => Math.max(max, span.start, span.end), finHijos);
    return [{
      id, label, start, end, status: estado, kind: ultima.kind, attempt: intentos.length,
      agente: proveedor && ultima.agente && tipo !== 'apoyo' ? ultima.agente : undefined,
      tokens: tokens.length ? tokens.reduce((a, b) => a + b, 0) : undefined,
      resumen, archivos: [...new Set(grupos.filter(grupo => grupo.id.endsWith(':edicion')).flatMap(grupo => grupo.archivos))],
      fallo: fallo ? lenguajeLlano(fallo) : undefined, severidadFallo, registros, marcas: [],
    }, ...grupos];
  });
}

export function tiempoReproducido(desde: number, transcurrido: number, total: number) {
  return limitar(desde + Math.max(0, transcurrido) * Math.max(1, total / 8000), total);
}

const segundosConDecimal = new Intl.NumberFormat('es-CR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });

export function formatoReproduccion(ms: number) {
  return segundosConDecimal.format(ms / 1000) + ' s';
}

export function duracionHumana(ms: number) {
  if (ms >= 60_000) {
    const segundos = Math.floor(ms / 1000);
    return Math.floor(segundos / 60) + ' min' + (segundos % 60 ? ' ' + segundos % 60 + ' s' : '');
  }
  return ms >= 1000 ? Math.round(ms / 1000) + ' s' : formatoDuracion(ms);
}
