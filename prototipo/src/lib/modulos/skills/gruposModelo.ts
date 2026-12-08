import type { NombreIcono } from '$lib/iconos';

export type ClaveGrupo =
  | 'desarrollo'
  | 'web-diseno'
  | 'datos'
  | 'ia'
  | 'ciencia'
  | 'seguridad'
  | 'infraestructura'
  | 'productividad'
  | 'negocios'
  | 'otros';

export type FiltroGrupo = 'todas' | ClaveGrupo;

export type InfoGrupo = {
  id: ClaveGrupo;
  nombre: string;
  icono: NombreIcono;
  descripcion: string;
};

export const GRUPOS_CATALOGO: readonly InfoGrupo[] = [
  {
    id: 'desarrollo',
    nombre: 'Desarrollo',
    icono: 'codigo',
    descripcion: 'Programación, arquitectura, pruebas, Git y herramientas de código.',
  },
  {
    id: 'web-diseno',
    nombre: 'Web y diseño',
    icono: 'imagen',
    descripcion: 'Interfaces, accesibilidad, Figma, estilos, animación y desarrollo frontend.',
  },
  {
    id: 'datos',
    nombre: 'Datos',
    icono: 'mosaico',
    descripcion: 'Bases de datos, SQL, extracción web, analítica y tuberías de datos.',
  },
  {
    id: 'ia',
    nombre: 'IA y agentes',
    icono: 'agente',
    descripcion: 'Modelos de lenguaje, prompts, memoria, RAG, MCP y flujos con agentes.',
  },
  {
    id: 'ciencia',
    nombre: 'Ciencia',
    icono: 'libro',
    descripcion: 'Investigación académica, bioinformática, artículos científicos y matemáticas.',
  },
  {
    id: 'seguridad',
    nombre: 'Seguridad',
    icono: 'escudo',
    descripcion: 'Auditorías, permisos, cumplimiento normativo, privacidad y protección.',
  },
  {
    id: 'infraestructura',
    nombre: 'Infraestructura',
    icono: 'nodo',
    descripcion: 'Nube, despliegues, contenedores, monitoreo, CI/CD y servidores.',
  },
  {
    id: 'productividad',
    nombre: 'Productividad',
    icono: 'notas',
    descripcion: 'Documentos, planificación, automatización de tareas, notas y colaboración.',
  },
  {
    id: 'negocios',
    nombre: 'Negocios y marketing',
    icono: 'maletin',
    descripcion: 'Producto, SEO, ventas, finanzas, comunicación empresarial y carrera.',
  },
  {
    id: 'otros',
    nombre: 'Otros',
    icono: 'herramienta',
    descripcion: 'Utilidades varias, viajes, entretenimiento y herramientas especializadas.',
  },
];

export function esClaveGrupo(valor: unknown): valor is ClaveGrupo {
  return GRUPOS_CATALOGO.some(grupo => grupo.id === valor);
}

export function infoGrupo(clave: ClaveGrupo): InfoGrupo {
  return GRUPOS_CATALOGO.find(grupo => grupo.id === clave) ?? GRUPOS_CATALOGO[GRUPOS_CATALOGO.length - 1];
}
