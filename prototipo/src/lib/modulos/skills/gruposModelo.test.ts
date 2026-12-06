import { describe, expect, test } from 'bun:test';
import type { ResumenElemento } from './catalogoModelo';
import {
  GRUPOS_CATALOGO,
  agruparPorSecciones,
  contarPorGrupo,
  filtrarElementosCatalogo,
  grupoDe,
  infoGrupo,
  resumenDe,
  type MapaResumenes,
} from './gruposModelo';

function crearElemento(parcial: Partial<ResumenElemento> = {}): ResumenElemento {
  return {
    id: parcial.id ?? 'skills/development/ejemplo',
    tipo: parcial.tipo ?? 'skills',
    name: parcial.name ?? 'Ejemplo',
    path: parcial.path ?? 'development/ejemplo',
    category: parcial.category ?? 'development',
    descriptionCorta: parcial.descriptionCorta ?? 'Original English description.',
    author: parcial.author ?? null,
    license: parcial.license ?? null,
    downloads: parcial.downloads ?? 10,
    skillspector: parcial.skillspector ?? null,
    politica: parcial.politica ?? 'inspeccionable_texto',
    archivosCantidad: parcial.archivosCantidad ?? 1,
  };
}

describe('GRUPOS_CATALOGO', () => {
  test('define los 10 grupos esperados en español con ícono y descripción', () => {
    expect(GRUPOS_CATALOGO).toHaveLength(10);
    expect(GRUPOS_CATALOGO.map(g => g.id)).toEqual([
      'desarrollo',
      'web-diseno',
      'datos',
      'ia',
      'ciencia',
      'seguridad',
      'infraestructura',
      'productividad',
      'negocios',
      'otros',
    ]);
    expect(GRUPOS_CATALOGO.map(g => g.nombre)).toEqual([
      'Desarrollo',
      'Web y diseño',
      'Datos',
      'IA y agentes',
      'Ciencia',
      'Seguridad',
      'Infraestructura',
      'Productividad',
      'Negocios y marketing',
      'Otros',
    ]);
    for (const g of GRUPOS_CATALOGO) {
      expect(g.icono.length).toBeGreaterThan(0);
      expect(g.descripcion.length).toBeGreaterThan(10);
      expect(infoGrupo(g.id)).toEqual(g);
    }
  });
});

describe('grupoDe', () => {
  const resumenes: MapaResumenes = {
    'skills/ai-research/data-engineer': {
      grupo: 'datos',
      resumen: 'Construye tuberías de datos escalables.',
    },
  };

  test('prioriza el grupo del mapa de resúmenes sobre la categoría cruda', () => {
    const el = crearElemento({
      id: 'skills/ai-research/data-engineer',
      category: 'ai-research',
    });
    expect(grupoDe(el, resumenes)).toBe('datos');
  });

  test('usa el mapa de respaldo por categoría cruda si no hay resumen', () => {
    expect(grupoDe({ id: 'skills/x/a', category: 'creative-design' }, resumenes)).toBe('web-diseno');
    expect(grupoDe({ id: 'skills/x/b', category: 'open-banking-io' }, resumenes)).toBe('negocios');
    expect(grupoDe({ id: 'skills/x/c', category: 'soft-eng-skills' }, resumenes)).toBe('desarrollo');
    expect(grupoDe({ id: 'skills/x/d', category: 'security' }, resumenes)).toBe('seguridad');
  });

  test('devuelve otros cuando no coincide ni en resúmenes ni en el mapa de respaldo', () => {
    expect(grupoDe({ id: 'skills/x/desconocido', category: 'etiqueta-nueva' }, resumenes)).toBe('otros');
    expect(grupoDe({ id: null, category: '' }, resumenes)).toBe('otros');
  });
});

describe('resumenDe', () => {
  const resumenes: MapaResumenes = {
    'skills/dev/a': {
      grupo: 'desarrollo',
      resumen: 'Automatiza pruebas en proyectos TypeScript.',
    },
  };

  test('usa el resumen en español si existe', () => {
    const el = crearElemento({ id: 'skills/dev/a', descriptionCorta: 'English text' });
    expect(resumenDe(el, resumenes)).toBe('Automatiza pruebas en proyectos TypeScript.');
  });

  test('cae a la descripción original cuando no hay resumen', () => {
    const el = crearElemento({ id: 'skills/dev/b', descriptionCorta: 'Original short text' });
    expect(resumenDe(el, resumenes)).toBe('Original short text');
    expect(resumenDe({ id: 'skills/dev/c', description: 'Detalle completo' }, resumenes)).toBe('Detalle completo');
  });
});

describe('filtrarElementosCatalogo y agruparPorSecciones', () => {
  const resumenes: MapaResumenes = {
    'skills/a': { grupo: 'desarrollo', resumen: 'Diseña arquitecturas limpias en TypeScript.' },
    'skills/b': { grupo: 'seguridad', resumen: 'Audita vulnerabilidades de inyección SQL.' },
    'skills/c': { grupo: 'desarrollo', resumen: 'Ejecuta pruebas automáticas de interfaz.' },
  };
  const items: ResumenElemento[] = [
    crearElemento({ id: 'skills/a', name: 'Arch', tipo: 'skills' }),
    crearElemento({
      id: 'skills/b',
      name: 'SqlGuard',
      tipo: 'agents',
      skillspector: { score: 65, severity: 'medium', recommendation: 'CAUTION', issueCount: 2 },
    }),
    crearElemento({ id: 'skills/c', name: 'TestUI', tipo: 'skills' }),
  ];

  test('busca también en el resumen en español ignorando tildes', () => {
    const res = filtrarElementosCatalogo(items, { texto: 'inyeccion vulnerabilidades' }, resumenes);
    expect(res.map(i => i.id)).toEqual(['skills/b']);

    const res2 = filtrarElementosCatalogo(items, { texto: 'automaticas' }, resumenes);
    expect(res2.map(i => i.id)).toEqual(['skills/c']);
  });

  test('filtra por grupo, tipo y seguridad', () => {
    expect(filtrarElementosCatalogo(items, { grupo: 'desarrollo' }, resumenes).map(i => i.id)).toEqual([
      'skills/a',
      'skills/c',
    ]);
    expect(filtrarElementosCatalogo(items, { seguridad: 'CAUTION' }, resumenes).map(i => i.id)).toEqual([
      'skills/b',
    ]);
    expect(filtrarElementosCatalogo(items, { tipo: 'agents' }, resumenes).map(i => i.id)).toEqual([
      'skills/b',
    ]);
  });

  test('cuenta por grupo y agrupa secciones ordenadas de mayor a menor con límite por sección', () => {
    const conteos = contarPorGrupo(items, resumenes);
    expect(conteos.desarrollo).toBe(2);
    expect(conteos.seguridad).toBe(1);
    expect(conteos.otros).toBe(0);

    const secciones = agruparPorSecciones(items, resumenes, 1);
    expect(secciones.map(s => [s.grupo.id, s.total, s.visibles.length])).toEqual([
      ['desarrollo', 2, 1],
      ['seguridad', 1, 1],
    ]);
  });
});
