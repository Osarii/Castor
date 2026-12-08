import type { Caso, Proyecto } from '$lib/tipos';

import type { CasoMemoria } from '$lib/servicios/objetivos';

export type Coleccion = 'todos' | 'proyecto' | 'caso';
export type FichaBiblioteca = {
  id: string;
  tipo: Exclude<Coleccion, 'todos'>;
  titulo: string;
  metadatos: string;
  detalle?: string;
  fecha?: string;
  similitud?: number;
  proyecto?: string;
};

export function fichasRegistradas(proyectos: readonly Proyecto[], casos: readonly CasoMemoria[], proyectoCasos?: string): FichaBiblioteca[] {
  return [
    ...proyectos.map((p): FichaBiblioteca => ({
      id: `proyecto:${p.id}`, tipo: 'proyecto', titulo: p.nombre, metadatos: p.estadoTexto,
      detalle: p.resumen.texto, proyecto: p.id,
    })),
    ...casos.map((caso, i): FichaBiblioteca => ({
      id: `caso:${proyectoCasos}:${caso.mision}:${i}`, tipo: 'caso', titulo: caso.objetivo,
      metadatos: caso.mision, detalle: caso.criterio, proyecto: proyectoCasos,
    })),
  ];
}

export function fichasDeBusqueda(casos: readonly Caso[]): FichaBiblioteca[] {
  return casos.filter(caso => !caso.k.startsWith('sesion:')).map((caso, indice) => {
    const tipo = caso.k.startsWith('proyecto:') ? 'proyecto' : 'caso';
    return {
      id: `${caso.k}:${indice}`, tipo, titulo: caso.titulo, metadatos: caso.meta, similitud: caso.sim,
      proyecto: tipo === 'proyecto' ? caso.k.slice('proyecto:'.length) : undefined,
    };
  });
}

export function filtrarColeccion(fichas: readonly FichaBiblioteca[], coleccion: Coleccion) {
  return coleccion === 'todos' ? fichas : fichas.filter(ficha => ficha.tipo === coleccion);
}
