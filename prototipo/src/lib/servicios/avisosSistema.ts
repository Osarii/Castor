import type { ObjetivoPersistente, TareaObjetivo } from './objetivos';
import { puedeIntegrarFase } from '$lib/modulos/persistente/faseModelo';

export const CLAVE_FOTO = 'castor.avisos-sistema.foto.v1';
export const CLAVE_ACTIVOS = 'castor.avisos-sistema.activos.v1';
export type FotoAvisos = Record<string, string>;
export type AvisoSistema = { titulo: string; cuerpo: string };
type Estado = '' | 'verificada' | 'integrar' | 'fallida' | 'atencion';

function estadoFase(o: ObjetivoPersistente, t: TareaObjetivo): Estado {
  if (puedeIntegrarFase(t)) return 'integrar';
  if (t.estado === 'verificada') return 'verificada';
  if (['fallida', 'parcial', 'bloqueada'].includes(t.estado)) return 'fallida';
  if (t.estado === 'esperando_aprobacion') return 'atencion';
  // La revisión manual solo pide algo cuando las dependencias ya están verificadas.
  const lista = (t.depende_de ?? []).every((id) => o.tareas.some((p) => p.id === id && p.estado === 'verificada'));
  return t.estado === 'pendiente' && t.revision_manual && t.intentos === 0 && lista ? 'atencion' : '';
}

function estadoObjetivo(o: ObjetivoPersistente): Estado {
  if (o.estado === 'verificado') return 'verificada';
  if (o.estado === 'bloqueado') return 'fallida';
  return o.estado === 'esperando_operador' ? 'atencion' : '';
}

export function transicionesAvisos(anterior: FotoAvisos | null, objetivos: ObjetivoPersistente[]): { foto: FotoAvisos; avisos: AvisoSistema[] } {
  const foto: FotoAvisos = {};
  const avisos: AvisoSistema[] = [];
  for (const o of objetivos.slice(-300)) {
    let fases: Estado[] = [];
    for (const t of o.tareas.slice(-100)) {
      const estado = estadoFase(o, t);
      const clave = `f:${o.id}:${t.id}`;
      const intento = `${t.mision ?? t.historial_misiones?.at(-1) ?? ''}:${t.intentos}`;
      const valor = `${estado}:${intento}`;
      foto[clave] = valor;
      // Integrar una fase ya avisada es una acción del operador, no una novedad.
      const integrada = estado === 'verificada' && anterior?.[clave] === `integrar:${intento}`;
      if (anterior && estado && anterior[clave] !== valor && !integrada) fases.push(estado);
    }
    const estado = estadoObjetivo(o);
    const clave = `o:${o.id}`;
    foto[clave] = estado;
    if (o.cancelado || o.estado === 'cancelado') continue;
    if (anterior && estado && anterior[clave] !== estado) {
      // Un solo aviso por hecho: el cierre del objetivo reemplaza al de su última fase.
      if (estado === 'verificada') {
        fases = fases.filter((f) => f !== 'verificada' && f !== 'integrar');
        avisos.push(mensaje(estado, 'objetivo'));
      } else if (!fases.length) avisos.push(mensaje(estado, 'objetivo'));
    }
    for (const fase of fases) avisos.push(mensaje(fase, 'fase'));
  }
  return { foto, avisos: avisos.length > 3 ? [{ titulo: 'Quimera: novedades de trabajo', cuerpo: `Hay ${avisos.length} novedades en fases y objetivos.` }] : avisos };
}

function mensaje(estado: Estado, tipo: 'fase' | 'objetivo'): AvisoSistema {
  const nombre = tipo === 'fase' ? 'Una fase' : 'Un objetivo';
  const textos: Record<Estado, string> = {
    '': '',
    verificada: tipo === 'fase' ? 'terminó verificada.' : 'terminó verificado.',
    integrar: 'terminó verificada y espera integración.',
    fallida: tipo === 'fase' ? 'falló o quedó bloqueada.' : 'falló o quedó bloqueado.',
    atencion: 'necesita tu aprobación o atención.',
  };
  return { titulo: 'Quimera: actualización de trabajo', cuerpo: `${nombre} ${textos[estado]}` };
}
