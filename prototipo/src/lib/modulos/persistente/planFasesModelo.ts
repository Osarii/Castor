import type { AreaFasePrevista, FasePrevista } from '$lib/servicios/vistaFases';

export interface EstadoFasesPrevistas {
  tieneOriginal: boolean;
  planListo: boolean;
  cargando: boolean;
  creando: boolean;
  puedePlanificar: boolean;
  puedeCrear: boolean;
  faltaPlan: string;
}

export const ESTADO_FASES_VACIO: EstadoFasesPrevistas = {
  tieneOriginal: false,
  planListo: false,
  cargando: false,
  creando: false,
  puedePlanificar: false,
  puedeCrear: false,
  faltaPlan: '',
};

export const AREAS_FASE: Record<AreaFasePrevista, string> = {
  frontend: 'Frontend', backend: 'Backend', integracion: 'Integración',
  pruebas: 'Pruebas', docs: 'Documentación', datos: 'Datos', otro: 'Otra área',
};

export const lineas = (texto: string) => texto.split('\n').map(p => p.trim()).filter(Boolean);

export function explicitarDependencias(fases: FasePrevista[]) {
  return fases.map((fase, i) => ({
    ...fase, depende_de: fase.depende_de ?? (i ? [fases[i - 1].id] : []),
  }));
}

export function editarEstructura(
  fases: FasePrevista[], i: number, accion: 'subir' | 'bajar' | 'unir' | 'partir', idNuevo?: string,
): FasePrevista[] {
  const fase = fases[i];
  if (!fase) return fases;
  const unir = (a: string[] = [], b: string[] = []) => [...new Set([...a, ...b])];
  const lista = [...fases];
  if (accion === 'subir' || accion === 'bajar') {
    const j = i + (accion === 'subir' ? -1 : 1);
    if (!lista[j]) return fases;
    [lista[i], lista[j]] = [lista[j], lista[i]];
    return lista;
  }
  if (accion === 'partir') {
    if (!idNuevo || fases.length >= 6 || fases.some(f => f.id === idNuevo)) return fases;
    const corte = Math.ceil((fase.pasos?.length ?? 0) / 2);
    lista[i] = { ...fase, pasos: fase.pasos?.slice(0, corte), motivo_fase_unica: undefined };
    lista.splice(i + 1, 0, {
      ...fase, id: idNuevo, titulo: fase.titulo + ' · continuación', pasos: fase.pasos?.slice(corte),
      depende_de: unir([fase.id], fase.depende_de), motivo_fase_unica: undefined,
    });
    return lista.map(f => f.id === idNuevo ? f : { ...f, depende_de: f.depende_de?.map(d => d === fase.id ? idNuevo : d) });
  }
  const siguiente = fases[i + 1];
  if (fases.length <= 2 || !siguiente || siguiente.area !== fase.area) return fases;
  lista.splice(i, 2, {
    ...fase, titulo: [fase.titulo, siguiente.titulo].join(' / '),
    objetivo: [fase.objetivo, siguiente.objetivo].filter(Boolean).join('\n'),
    detalle: [fase.detalle, siguiente.detalle].join('\n'),
    archivos: unir(fase.archivos, siguiente.archivos),
    pasos: unir(fase.pasos, siguiente.pasos),
    criterios: unir(fase.criterios, siguiente.criterios),
    pruebas: unir(fase.pruebas, siguiente.pruebas),
    endpoints: unir(fase.endpoints, siguiente.endpoints),
    ruta_captura: fase.ruta_captura ?? siguiente.ruta_captura,
    depende_de: unir(fase.depende_de, siguiente.depende_de).filter(d => d !== fase.id && d !== siguiente.id),
  });
  return lista.map(f => ({ ...f, depende_de: unir(f.depende_de?.map(d => d === siguiente.id ? fase.id : d)) }));
}
