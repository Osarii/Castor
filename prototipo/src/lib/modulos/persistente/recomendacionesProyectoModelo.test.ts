import { expect, test } from 'bun:test';
import type { ResumenElemento } from '$lib/modulos/skills/catalogoModelo';
import type { ElementoInstalado } from '$lib/modulos/skills/instalacionModelo';
import type { SkillDetectada } from '$lib/modulos/skills/skillsLocalesModelo';
import type { CapaStack, TecnologiaDetectada } from '$lib/servicios/vistaFases';
import {
  combinarStackRevision,
  detectarConflictosStack,
  editarTecnologiaStack,
  puntuarSkillRecomendada,
  quitarCapaStack,
  recomendarSkillsInstaladas,
  seleccionarSkillsCatalogo,
  stackParaEnvio,
  tituloRecomendaciones,
  hayOtrasRecomendaciones,
} from './recomendacionesProyectoModelo';

function skillLocal(name: string, description: string): SkillDetectada {
  return {
    name,
    description,
    origenes: ['Codex · ~/.codex/skills'],
    bytesTotales: 512,
    sha256Total: 'a'.repeat(64),
    conflicto: false,
  };
}

function itemCatalogo(parcial: Partial<ResumenElemento> & { id: string; name: string }): ResumenElemento {
  return {
    tipo: 'skills',
    path: `skills/${parcial.name}`,
    category: 'general',
    descriptionCorta: '',
    author: 'autor-test',
    license: 'MIT',
    downloads: 100,
    skillspector: {
      score: 95,
      severity: 'low',
      recommendation: 'SAFE',
      issueCount: 0,
      autorVerificado: true,
    },
    politica: 'inspeccionable_texto',
    archivosCantidad: 1,
    ...parcial,
  };
}

test('edita, quita y detecta conflictos del stack recomendado frente al proyecto existente', () => {
  const recomendado: CapaStack[] = [
    { capa: 'frontend', tecnologia: 'Next.js + React', motivo: 'SSR rápido' },
    { capa: 'backend', tecnologia: 'Rust', motivo: 'Rendimiento' },
    { capa: 'base_de_datos', tecnologia: 'PostgreSQL', motivo: 'Consultas relacionales' },
  ];
  const detectado: TecnologiaDetectada[] = [
    { capa: 'frontend', tecnologia: 'Svelte + TypeScript', evidencia: 'package.json' },
    { capa: 'backend', tecnologia: 'Rust (Tauri)', evidencia: 'src-tauri/Cargo.toml' },
  ];

  const conConflictos = detectarConflictosStack(recomendado, detectado);
  expect(conConflictos[0].conflicto).toBe(true);
  expect(conConflictos[0].detectado).toBe('Svelte + TypeScript');
  expect(conConflictos[1].conflicto).toBe(false);
  expect(conConflictos[2].conflicto).toBe(false);

  const editado = editarTecnologiaStack(recomendado, 'frontend', 'Svelte 5 + TypeScript');
  expect(detectarConflictosStack(editado, detectado)[0].conflicto).toBe(false);

  const sinBd = quitarCapaStack(editado, 'base_de_datos');
  expect(sinBd).toHaveLength(2);
  expect(stackParaEnvio(editarTecnologiaStack(sinBd, 'backend', '   '))).toHaveLength(1);
  expect(tituloRecomendaciones('crm')).toBe('Recomendado para este proyecto (CRM)');
  expect(tituloRecomendaciones('landing')).toBe('Recomendado para este proyecto (Landing page)');
});

test('combinarStackRevision conserva y completa solo en Nueva app; en proyecto y tarea reemplaza al volver a revisar', () => {
  const actual: CapaStack[] = [{ capa: 'frontend', tecnologia: 'Svelte 5', motivo: 'Elegido' }];
  const sugerido: CapaStack[] = [
    { capa: 'frontend', tecnologia: 'React', motivo: 'Sugerido' },
    { capa: 'backend', tecnologia: 'Rust', motivo: 'API' },
  ];

  expect(combinarStackRevision(actual, sugerido, { conservarRevision: false, esApp: false })).toEqual(sugerido);
  expect(combinarStackRevision(actual, sugerido, { conservarRevision: true, esApp: false })).toEqual(actual);
  expect(combinarStackRevision([], sugerido, { conservarRevision: true, esApp: false })).toEqual(sugerido);

  expect(combinarStackRevision(actual, sugerido, { conservarRevision: false, esApp: true })).toEqual([
    { capa: 'frontend', tecnologia: 'Svelte 5', motivo: 'Elegido' },
    { capa: 'backend', tecnologia: 'Rust', motivo: 'API' },
  ]);
  expect(combinarStackRevision(actual, sugerido, { conservarRevision: true, esApp: true })).toEqual(actual);
  expect(combinarStackRevision([], sugerido, { conservarRevision: false, esApp: true })).toEqual(sugerido);
});

test('puntúa y filtra skills instaladas según tipo de proyecto y palabras clave', () => {
  const detectadas = [
    skillLocal('crm-tablas', 'Gestión de tablas de clientes, permisos y reportes.'),
    skillLocal('frontend-design', 'Diseño visual, tipografía y animaciones para landing pages.'),
    skillLocal('recetas-cocina', 'Guía de recetas caseras sin relación con software.'),
  ];

  const paraCrm = recomendarSkillsInstaladas({
    detectadas,
    instaladas: [],
    tipoProyecto: 'crm',
    palabrasSkills: ['crm', 'clientes', 'tablas', 'permisos'],
  });
  expect(paraCrm.map(s => s.name)).toEqual(['crm-tablas']);

  const paraLanding = recomendarSkillsInstaladas({
    detectadas,
    instaladas: [],
    tipoProyecto: 'landing',
    palabrasSkills: ['landing', 'diseño', 'tipografía', 'seo'],
  });
  expect(paraLanding.map(s => s.name)).toEqual(['frontend-design']);

  expect(
    puntuarSkillRecomendada(
      { name: 'sin-relacion', description: 'Nada que ver' },
      { tipoProyecto: 'api', palabrasSkills: ['rest', 'backend', 'pruebas'] },
    ),
  ).toBe(0);
});

test('excluye bloqueadas, limita a 5 y prioriza relevancia en catálogo de Quimera', () => {
  const instaladas: ElementoInstalado[] = [
    {
      id: 'skills/pagos-stripe',
      tipo: 'skills',
      name: 'pagos-stripe',
      path: 'skills/pagos-stripe',
      category: 'negocios',
      description: 'Integración de pagos para tienda.',
      author: 'stripe',
      repo: null,
      version: null,
      license: 'MIT',
      skillspector: null,
      fuenteRepo: 'catalogo',
      commitSha: '1'.repeat(40),
      commitFecha: null,
      sha256Total: '2'.repeat(64),
      bytesTotales: 100,
      instaladoEn: 1,
      actualizadoEn: 1,
      archivos: [],
    },
  ];

  const candidatos: ResumenElemento[] = [
    itemCatalogo({ id: '1', name: 'pagos-stripe', descriptionCorta: 'Pagos y checkout para tienda.' }),
    itemCatalogo({
      id: '2',
      name: 'tienda-bloqueada',
      descriptionCorta: 'Pagos y catálogo de tienda.',
      skillspector: { score: 10, severity: 'high', recommendation: 'DO_NOT_INSTALL', issueCount: 4 },
    }),
    itemCatalogo({ id: '3', name: 'ecommerce-checkout', descriptionCorta: 'Carrito, catálogo y pagos.' }),
    itemCatalogo({ id: '4', name: 'catalogo-productos', descriptionCorta: 'Catálogo de tienda en línea.' }),
    itemCatalogo({ id: '5', name: 'pagos-suscripciones', descriptionCorta: 'Flujos de pagos y facturas.' }),
    itemCatalogo({ id: '6', name: 'carrito-compras', descriptionCorta: 'Carrito de compras.' }),
    itemCatalogo({ id: '7', name: 'seo-tienda', descriptionCorta: 'SEO para tienda y catálogo.' }),
    itemCatalogo({ id: '8', name: 'checkout-rapido', descriptionCorta: 'Checkout optimizado para pagos.' }),
  ];

  const instaladasRec = recomendarSkillsInstaladas({
    detectadas: [],
    instaladas,
    tipoProyecto: 'tienda',
    palabrasSkills: ['tienda', 'pagos', 'catalogo', 'checkout'],
  });
  expect(instaladasRec.map(s => s.name)).toEqual(['pagos-stripe']);

  const catalogoRec = seleccionarSkillsCatalogo({
    candidatos,
    excluidosNombres: new Set(instaladasRec.map(s => s.name.toLowerCase())),
    tipoProyecto: 'tienda',
    palabrasSkills: ['tienda', 'pagos', 'catalogo', 'checkout'],
  });
  expect(catalogoRec).toHaveLength(5);
  expect(catalogoRec.some(s => s.item.name === 'tienda-bloqueada')).toBe(false);
  expect(catalogoRec.some(s => s.item.name === 'pagos-stripe')).toBe(false);
});

test('actualizar solo cuenta como novedad una skill que antes no se veía', () => {
  expect(hayOtrasRecomendaciones(['a', 'b'], ['a', 'c'])).toBe(true);
  expect(hayOtrasRecomendaciones(['a', 'b'], ['a'])).toBe(false);
  expect(hayOtrasRecomendaciones([], [])).toBe(false);
});

test('las detectadas elegidas se muestran aunque no sean afines, y ninguna se marca sola', () => {
  const detectadas = [skillLocal('recetas-cocina', 'Guía de recetas caseras sin relación con software.')];
  const contexto = { detectadas, instaladas: [], tipoProyecto: 'crm' as const, palabrasSkills: ['crm'] };
  expect(recomendarSkillsInstaladas(contexto)).toEqual([]);
  const [elegida] = recomendarSkillsInstaladas({ ...contexto, elegidas: new Set(['recetas-cocina']) });
  expect(elegida.recomendada).toBe(false);
});
