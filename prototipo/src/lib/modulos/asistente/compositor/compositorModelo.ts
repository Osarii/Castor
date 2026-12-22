import type { NombreIcono } from '$lib/iconos';
import type { Proveedor } from '../modelo';

export const NOTA_PRIVACIDAD =
  'Al enviar, el proveedor recibe tu mensaje, los últimos de esta conversación y los nombres y estados de los proyectos y tareas visibles, con el avance de sus fases.';

export type SugerenciaReal = {
  texto: string;
  proyecto?: string;
};

export type AccionPortada = 'buscar' | 'resumir' | 'borrador';

export type ChipPortada =
  | { tipo: 'sugerencia'; texto: string; icono: NombreIcono; proyecto?: string }
  | { tipo: 'accion'; accion: AccionPortada; texto: string; icono: NombreIcono };

export type EstadoAvisoSesion = {
  texto: string;
  mostrarBoton: boolean;
  esProblema: boolean;
};

export function etiquetaProveedor(proveedor: Proveedor, version: string): string {
  return proveedor === 'claude' ? `Claude Code ${version}`.trim() : 'Codex';
}

export function etiquetaSelectorProveedor(
  proveedor: Proveedor | '',
  proveedores: readonly Proveedor[],
  version: string,
  comprobando: boolean,
  cuenta = '',
): string {
  if (comprobando && !proveedores.length) return 'Comprobando…';
  if (!proveedores.length || !proveedor) return 'Sin sesión de IA';
  const etiqueta = etiquetaProveedor(proveedor, version);
  return proveedor === 'claude' && cuenta ? `${etiqueta} · ${cuenta}` : etiqueta;
}

export function etiquetaCortaProveedor(
  proveedor: Proveedor | '',
  proveedores: readonly Proveedor[],
  comprobando: boolean,
  cuenta = '',
): string {
  if (comprobando && !proveedores.length) return 'Comprobando…';
  if (!proveedores.length || !proveedor) return 'Sin sesión de IA';
  const base = proveedor === 'claude' ? 'Claude Code' : 'Codex';
  return proveedor === 'claude' && cuenta ? `${base} · ${cuenta}` : base;
}

export function esErrorSesion(error: string): boolean {
  return /sesi[oó]n|autentic|inicia sesi[oó]n|proveedor/i.test(error);
}

export function estadoAvisoSesion(estado: {
  comprobando: boolean;
  ocupado: boolean;
  hayProveedor: boolean;
  error: string;
  avisoFoco: boolean;
}): EstadoAvisoSesion | null {
  if (estado.comprobando && !estado.ocupado) {
    return { texto: 'Comprobando sesión de IA…', mostrarBoton: false, esProblema: false };
  }
  if (estado.avisoFoco) {
    return { texto: 'Vuelve a Quimera para comprobar la sesión.', mostrarBoton: true, esProblema: true };
  }
  if (!estado.hayProveedor || esErrorSesion(estado.error)) {
    return { texto: 'No hay una sesión de IA disponible.', mostrarBoton: true, esProblema: true };
  }
  return null;
}

export function chipsPortada(
  sugerencias: readonly SugerenciaReal[],
  hayProyectos: boolean,
): ChipPortada[] {
  const reales: ChipPortada[] = sugerencias.slice(0, 4).map(sugerencia => ({
    tipo: 'sugerencia',
    texto: sugerencia.texto,
    icono: sugerencia.proyecto ? 'maletin' : 'onda',
    proyecto: sugerencia.proyecto,
  }));

  const acciones: ChipPortada[] = [
    { tipo: 'accion', accion: 'buscar', texto: 'Buscar proyectos y tareas', icono: 'buscar' },
    ...(hayProyectos
      ? [
          { tipo: 'accion' as const, accion: 'resumir' as const, texto: 'Resumir el trabajo visible', icono: 'onda' as const },
          { tipo: 'accion' as const, accion: 'borrador' as const, texto: 'Preparar una tarea', icono: 'notas' as const },
        ]
      : []),
  ];

  return [...reales, ...acciones].slice(0, 6);
}
