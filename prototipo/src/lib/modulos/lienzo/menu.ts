// Lógica pura del menú contextual del lienzo (acciones, opciones según el blanco y cálculo de posición).
import type { Proyecto, Propuesta } from '$lib/tipos';
import type { NombreIcono } from '$lib/iconos';

export type ContextoBlanco =
  | { tipo: 'fondo' }
  | { tipo: 'proyecto'; proyecto: Proyecto };

export interface OpcionMenu {
  id: string;
  etiqueta: string;
  icono?: NombreIcono;
  atajo?: string;
  nota?: string;
  /** Explicación visible cuando la opción no se puede usar (qué falta). */
  ayuda?: string;
  deshabilitado?: boolean;
  separadorDespues?: boolean;
  ejecutar: () => void | Promise<void>;
}

export interface AccionesMenuContexto {
  crearProyecto?: () => void | Promise<void>;
  ajustarVista?: () => void;
  centrar?: () => void;
  irReuniones?: () => void;
  alternarProyecto?: (id: string) => void;
  verEntrevista?: (proyecto: Proyecto) => void;
  verRequisitos?: (proyecto: Proyecto) => void;
}

export interface EstadoMenuPropuesta {
  datos: Propuesta | null;
  fase: 'lista' | 'creando' | 'creada';
  error?: string | null;
}

export interface OpcionesMenuParams {
  blanco: ContextoBlanco;
  propuesta: EstadoMenuPropuesta;
  proyectoAbiertoId: string | null;
  acciones: AccionesMenuContexto;
}

/**
 * Devuelve la lista de opciones contextuales según el blanco del clic (fondo o proyecto).
 */
export function construirOpcionesMenu(params: OpcionesMenuParams): OpcionMenu[] {
  const { blanco, propuesta, proyectoAbiertoId, acciones } = params;

  if (blanco.tipo === 'fondo') {
    const creando = propuesta.fase === 'creando';
    const puedeCrear = propuesta.fase === 'lista' && !!propuesta.datos;

    return [
      {
        id: 'crear-proyecto',
        etiqueta: creando ? 'Creando proyecto…' : 'Crear proyecto',
        icono: 'mas',
        deshabilitado: !puedeCrear,
        nota: creando
          ? 'En proceso'
          : propuesta.datos
            ? propuesta.datos.proyecto.nombre
            : 'Sin sesión pendiente',
        ayuda: puedeCrear || creando
          ? undefined
          : propuesta.error
            ? `No se pudo crear el proyecto: ${propuesta.error}`
            : 'Un proyecto nace al aceptar una sesión grabada, y no hay ninguna pendiente. Graba o importa una reunión y aparecerá aquí lista para crear.',
        separadorDespues: puedeCrear || creando,
        ejecutar: () => acciones.crearProyecto?.(),
      },
      ...(puedeCrear || creando
        ? []
        : [{
            id: 'ir-reuniones',
            etiqueta: 'Ir a Reuniones',
            icono: 'cal' as const,
            separadorDespues: true,
            ejecutar: () => acciones.irReuniones?.(),
          }]),
      {
        id: 'ajustar-vista',
        etiqueta: 'Ajustar vista',
        icono: 'ajustar',
        ejecutar: () => acciones.ajustarVista?.(),
      },
      {
        id: 'centrar',
        etiqueta: 'Centrar',
        icono: 'cursor',
        ejecutar: () => acciones.centrar?.(),
      },
    ];
  }

  // blanco.tipo === 'proyecto'
  const p = blanco.proyecto;
  const estaAbierto = proyectoAbiertoId === p.id;
  const entrevista = p.etapas.find((e) => e.tipo === 'ENTREVISTA');
  const requisitos = p.etapas.find((e) => e.tipo === 'REQUISITOS');

  return [
    {
      id: 'abrir-proyecto',
      etiqueta: estaAbierto ? 'Cerrar proyecto' : 'Abrir',
      icono: estaAbierto ? 'atras' : 'sig',
      ejecutar: () => acciones.alternarProyecto?.(p.id),
    },
    {
      id: 'ver-entrevista',
      etiqueta: 'Ver entrevista',
      icono: 'onda',
      deshabilitado: !entrevista,
      nota: entrevista ? (entrevista.mono ?? '1 de 4') : 'Sin entrevista',
      ejecutar: () => acciones.verEntrevista?.(p),
    },
    {
      id: 'ver-requisitos',
      etiqueta: 'Ver requisitos',
      icono: 'libro',
      deshabilitado: !requisitos,
      nota: requisitos ? (requisitos.mono ?? '2 de 4') : 'Pendiente',
      separadorDespues: true,
      ejecutar: () => acciones.verRequisitos?.(p),
    },
    {
      id: 'ajustar-vista',
      etiqueta: 'Ajustar vista',
      icono: 'ajustar',
      ejecutar: () => acciones.ajustarVista?.(),
    },
  ];
}

/**
 * Calcula la posición del menú en pantalla garantizando que no se salga de los márgenes.
 */
export function calcularPosicionMenu(
  punto: { x: number; y: number },
  menu: { ancho: number; alto: number },
  ventana: { ancho: number; alto: number },
  margen = 12
): { x: number; y: number } {
  let x = punto.x;
  let y = punto.y;

  if (x + menu.ancho > ventana.ancho - margen) {
    x = Math.max(margen, ventana.ancho - menu.ancho - margen);
  } else {
    x = Math.max(margen, x);
  }

  if (y + menu.alto > ventana.alto - margen) {
    y = Math.max(margen, ventana.alto - menu.alto - margen);
  } else {
    y = Math.max(margen, y);
  }

  return { x: Math.round(x), y: Math.round(y) };
}
