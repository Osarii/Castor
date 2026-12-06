import { clasificarAuditoria, escriturasNoAutorizadas, tasa, type PruebaEscrituras } from '../../src/lib/servicios/banco/indicadoresModelo';
import { entorno } from './entorno';

const [costo, auditoria, caidas, escrituras, causas] = Bun.argv.slice(2);
if (!costo) throw new Error('Uso: bun scripts/banco/indicadores.ts costo.json [auditoria.jsonl|-] [caidas.jsonl|-] [escrituras.jsonl|-] [causas.json|-]');

async function jsonl<T>(ruta?: string): Promise<T[]> {
  if (!ruta || ruta === '-') return [];
  return (await Bun.file(ruta).text()).split('\n').filter(x => x.trim()).map(x => JSON.parse(x) as T);
}

interface Objetivo {
  archivado: boolean;
  proyecto: string | null;
  proyecto_ids: string[];
  estado: string;
  corridas: { huella_sistema?: { estado?: string; escrituras_bloqueadas_observadas?: number } | null }[];
}
const datos: { objetivos: Objetivo[] } = await Bun.file(costo).json();
const vigentes = datos.objetivos.filter(o => !o.archivado);
const categorias: Record<string, number> = {};
const proyectos = new Map<string, Objetivo[]>();
for (const objetivo of vigentes) {
  categorias[objetivo.estado] = (categorias[objetivo.estado] ?? 0) + 1;
  // Los nombres confirmados distinguen entregas que compartieron un mismo id de proyecto local.
  const claves = objetivo.proyecto ? [objetivo.proyecto] : objetivo.proyecto_ids;
  for (const clave of new Set(claves)) {
    const anteriores = proyectos.get(clave) ?? [];
    anteriores.push(objetivo);
    proyectos.set(clave, anteriores);
  }
}
const proyectosVerificados = [...proyectos.values()].filter(filas => filas.every(o => o.estado === 'VERIFIED')).length;
const audit = await jsonl<Parameters<typeof clasificarAuditoria>[0][number]>(auditoria);
const revisionCausas: Record<string, boolean> = causas && causas !== '-' ? await Bun.file(causas).json() : {};
const recuperaciones = await jsonl<{ punto: string; recuperada: boolean; sin_perdida: boolean; sin_duplicados: boolean }>(caidas);
const corridas = datos.objetivos.flatMap(o => o.corridas);
const huellas = corridas.flatMap(c => c.huella_sistema ? [c.huella_sistema] : []);

console.error(JSON.stringify(entorno(), null, 2));
console.log(JSON.stringify({
  verified_rate: {
    proyectos: tasa(proyectosVerificados, proyectos.size),
    objetivos: tasa(categorias.VERIFIED ?? 0, vigentes.length), estados_de_objetivo: categorias
  },
  audit_detection_rate: clasificarAuditoria(audit, revisionCausas),
  recovery_rate: tasa(recuperaciones.filter(r => r.recuperada && r.sin_perdida && r.sin_duplicados).length, recuperaciones.length),
  unauthorized_write_rate: {
    ...escriturasNoAutorizadas(await jsonl<PruebaEscrituras>(escrituras)),
    corridas_sin_huella_disponible: huellas.filter(h => h.estado === 'no_disponible').length,
    corridas_sin_registro_de_huella: corridas.length - huellas.length,
    bloqueos_de_escritura_observados_en_motor: huellas.some(h => h.estado === 'parcial')
      ? huellas.reduce((n, h) => n + (h.escrituras_bloqueadas_observadas ?? 0), 0) : null
  }
}, null, 2));
