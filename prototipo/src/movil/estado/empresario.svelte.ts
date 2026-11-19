// Estado del flujo móvil del Empresario (contar problema, resumen, privacidad, mi trabajo y avisos).

export type PasoContar = 'elegir' | 'escuchando' | 'resumen' | 'antes_enviar' | 'enviado';
export type EtapaEscucha = 'escuchando' | 'entendiendo' | 'armando';
export type EtapaTrabajoEmpresario = 'recibido' | 'en_revision' | 'propuesta' | 'aceptado' | 'en_marcha';

export type AudioEmpresario = {
  nombre: string;
  duracionSeg: number;
  origen: 'voz' | 'archivo';
};

export type AvisoEmpresario = {
  id: string;
  titulo: string;
  detalle: string;
  cuando: string;
  resuelto: boolean;
  resolucion?: string;
  acciones: { id: string; etiqueta: string; primaria?: boolean; resultado: string }[];
};

export type TrabajoEmpresario = {
  titulo: string;
  consultor: string;
  presupuesto: string;
  resumen: string;
  enviadoHace: string;
  etapa: EtapaTrabajoEmpresario;
  confirmacion?: string;
};

const AVISOS_INICIALES: AvisoEmpresario[] = [
  {
    id: 'emp-aviso-1',
    titulo: 'Tu propuesta está lista para revisar',
    detalle:
      'Ana Mora preparó un plan en 3 entregas para conectar tus ventas con el inventario y dejar de actualizar el Excel los viernes.',
    cuando: 'Hace 20 min',
    resuelto: false,
    acciones: [
      {
        id: 'aceptar',
        etiqueta: 'Aceptar propuesta',
        primaria: true,
        resultado: 'Propuesta aceptada. El consultor iniciará la primera entrega.',
      },
      {
        id: 'duda',
        etiqueta: 'Tengo una duda',
        primaria: false,
        resultado: 'Avisamos a tu consultor para aclarar tus dudas antes de empezar.',
      },
    ],
  },
  {
    id: 'emp-aviso-2',
    titulo: 'Confirmación rápida sobre tus horarios',
    detalle:
      '¿Las actualizaciones de inventario prefieren hacerlas los miércoles por la tarde o al cierre diario?',
    cuando: 'Hace 2 h',
    resuelto: false,
    acciones: [
      {
        id: 'diario',
        etiqueta: 'Al cierre diario',
        primaria: true,
        resultado: 'Confirmado: descuento automático en cada venta y cierre diario.',
      },
      {
        id: 'miercoles',
        etiqueta: 'Los miércoles',
        primaria: false,
        resultado: 'Confirmado: revisión programada los miércoles por la tarde.',
      },
    ],
  },
];

const TRABAJO_INICIAL: TrabajoEmpresario = {
  titulo: 'Inventario y ventas conectados',
  consultor: 'Ana Mora (consultora verificada)',
  presupuesto: '$900 – $1,400 en custodia',
  resumen:
    'Hoy todo vive en un Excel que se actualiza cada semana. Buscan descontar existencias al cobrar y ver qué falta sin pisar cambios.',
  enviadoHace: 'Enviado ayer',
  etapa: 'propuesta',
};

const STOPWORDS = new Set([
  'para', 'como', 'esta', 'este', 'esto', 'pero', 'porque', 'cuando', 'donde',
  'quieren', 'quiero', 'todos', 'todas', 'mucho', 'poco', 'cada', 'sobre', 'desde', 'hasta',
]);

export function extraerPalabrasClave(texto: string): string[] {
  const limpias = texto
    .split(/[\s,.;:!?¿¡()"]+/)
    .map((w) => w.trim())
    .filter((w) => w.length >= 5 && !STOPWORDS.has(w.toLowerCase()));
  const unicas: string[] = [];
  for (const w of limpias) {
    if (!unicas.some((u) => u.toLowerCase() === w.toLowerCase())) {
      unicas.push(w);
    }
    if (unicas.length >= 4) break;
  }
  return unicas;
}

export const empresario = $state({
  pasoContar: 'elegir' as PasoContar,
  etapaEscucha: 'escuchando' as EtapaEscucha,
  respuestas: {
    quitaTiempo: '',
    comoHoy: '',
    queQuisieras: '',
  },
  audioAdjunto: null as AudioEmpresario | null,
  audioBorrado: false,
  resumenEditable: '',
  palabrasResaltadas: [] as string[],
  trabajo: structuredClone(TRABAJO_INICIAL) as TrabajoEmpresario,
  avisos: structuredClone(AVISOS_INICIALES) as AvisoEmpresario[],
});

export function armarTextoDesdeRespuestas(): string {
  const partes: string[] = [];
  if (empresario.respuestas.quitaTiempo.trim()) {
    partes.push(`Lo que más tiempo quita: ${empresario.respuestas.quitaTiempo.trim()}.`);
  }
  if (empresario.respuestas.comoHoy.trim()) {
    partes.push(`Cómo se hace hoy: ${empresario.respuestas.comoHoy.trim()}.`);
  }
  if (empresario.respuestas.queQuisieras.trim()) {
    partes.push(`Lo que se busca lograr: ${empresario.respuestas.queQuisieras.trim()}.`);
  }
  return partes.join(' ');
}

export function iniciarResumenContar(opciones?: {
  textoDirecto?: string;
  audio?: AudioEmpresario | null;
}) {
  const combinado = (opciones?.textoDirecto ?? '').trim() || armarTextoDesdeRespuestas();
  const textoFinal =
    combinado ||
    'Hoy llevamos el inventario de la ferretería en una hoja de cálculo y perdemos horas cuadrando ventas al final de la semana. Queremos descontar existencias al cobrar y recibir un aviso cuando falte producto.';

  empresario.audioAdjunto = opciones?.audio ?? empresario.audioAdjunto;
  empresario.audioBorrado = false;
  empresario.resumenEditable = textoFinal;
  empresario.palabrasResaltadas = extraerPalabrasClave(textoFinal);
  empresario.etapaEscucha = 'escuchando';
  empresario.pasoContar = 'escuchando';
}

export function fijarEtapaEscucha(etapa: EtapaEscucha) {
  empresario.etapaEscucha = etapa;
}

export function mostrarResumenEditable() {
  empresario.pasoContar = 'resumen';
}

export function actualizarResumenEditable(texto: string) {
  empresario.resumenEditable = texto;
  empresario.palabrasResaltadas = extraerPalabrasClave(texto);
}

export function irAntesDeEnviar() {
  empresario.pasoContar = 'antes_enviar';
}

export function borrarAudioEmpresario() {
  empresario.audioAdjunto = null;
  empresario.audioBorrado = true;
}

export function enviarProblemaEmpresario() {
  const texto = empresario.resumenEditable.trim() || armarTextoDesdeRespuestas();
  if (!texto) return false;
  empresario.trabajo = {
    titulo: 'Nuevo pedido desde tu negocio',
    consultor: 'Asignando consultor verificado',
    presupuesto: 'Por definir en la propuesta',
    resumen: texto,
    enviadoHace: 'Enviado ahora mismo',
    etapa: 'recibido',
  };
  empresario.pasoContar = 'enviado';
  return true;
}

export function volverAContar() {
  empresario.pasoContar = 'elegir';
  empresario.etapaEscucha = 'escuchando';
}

export function aceptarPropuestaEmpresario() {
  empresario.trabajo.etapa = 'aceptado';
  empresario.trabajo.confirmacion =
    '¡Propuesta aceptada! Tu consultor ya recibió la confirmación y el trabajo pasa a ponerse en marcha.';
  const av = empresario.avisos.find((a) => a.id === 'emp-aviso-1' && !a.resuelto);
  if (av) {
    av.resuelto = true;
    av.resolucion = 'Propuesta aceptada desde tu celular.';
  }
}

export function resolverAvisoEmpresario(avisoId: string, accionId: string) {
  const av = empresario.avisos.find((a) => a.id === avisoId);
  if (!av) return null;
  const ac = av.acciones.find((x) => x.id === accionId);
  if (!ac) return null;
  av.resuelto = true;
  av.resolucion = ac.resultado;
  if (avisoId === 'emp-aviso-1' && accionId === 'aceptar') {
    empresario.trabajo.etapa = 'aceptado';
    empresario.trabajo.confirmacion =
      '¡Propuesta aceptada! Tu consultor ya recibió la confirmación y el trabajo pasa a ponerse en marcha.';
  }
  return av;
}

export function reiniciarEmpresario() {
  empresario.pasoContar = 'elegir';
  empresario.etapaEscucha = 'escuchando';
  empresario.respuestas = { quitaTiempo: '', comoHoy: '', queQuisieras: '' };
  empresario.audioAdjunto = null;
  empresario.audioBorrado = false;
  empresario.resumenEditable = '';
  empresario.palabrasResaltadas = [];
  empresario.trabajo = structuredClone(TRABAJO_INICIAL);
  empresario.avisos = structuredClone(AVISOS_INICIALES);
}
