import type { RevisionSeguridad, TipoElemento } from './catalogoModelo';

export type OrigenCopia = 'instalada' | 'local';

export type RevisionCopia = {
  id: string;
  catalogoId: string;
  nombre: string;
  tipo: TipoElemento;
  origen: string;
  bloqueada: boolean;
  revision: RevisionSeguridad | null;
  distinta: boolean | null;
  hashes: Record<string, string>;
};

export type ArchivoTextoLocal = Pick<RevisionCopia, 'id' | 'tipo' | 'nombre' | 'origen'>;

export const AVISO_PAPELERA = 'Se movió a la Papelera; puedes recuperarlo desde ahí';
export const AVISO_COPIA_DISTINTA = 'Tu copia es distinta de la del catálogo: el análisis no aplica a esta versión';

export function hallazgosDe(revision: RevisionSeguridad | null | undefined, limite?: number) {
  return (revision?.hallazgos ?? []).slice(0, limite).flatMap(dato => {
    if (typeof dato === 'string' && dato.trim()) return [{ titulo: dato, detalle: '' }];
    if (!dato || typeof dato !== 'object' || Array.isArray(dato)) return [];
    const campos = Object.entries(dato);
    const principal = ['message', 'title', 'finding', 'ruleId', 'rule_id']
      .map(clave => campos.find(([campo, valor]) => campo === clave && typeof valor === 'string' && valor.trim()))
      .find(Boolean);
    const detalle = campos.filter(campo => campo !== principal)
      .map(([clave, valor]) => `${clave} — ${typeof valor === 'string' ? valor : JSON.stringify(valor)}`)
      .join('\n');
    return [{ titulo: typeof principal?.[1] === 'string' ? principal[1] : 'Hallazgo de Skillspector', detalle }];
  });
}
