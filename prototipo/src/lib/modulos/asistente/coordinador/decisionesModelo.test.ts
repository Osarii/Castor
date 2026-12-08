import { expect, test } from 'bun:test';
import { ajustarSkillsPorFase, aplicarDecisiones, detectarStack, leerDecisiones, ordenarSkills, terminosSkills, validarDecisionesAprobadas, type SkillDisponible } from './decisionesModelo';
import { mensajePlanificacion, type ContextoCoordinador } from './modelo';
import type { FasePrevista } from '$lib/servicios/vistaFases';

const contexto: ContextoCoordinador = {
  proyecto_id: 'proyecto', repo: '/repo', base_commit: 'a'.repeat(40),
  archivos_codigo: ['src/app.ts'], archivos_pruebas: ['src/app.test.ts'], test_command: '',
};
const frontend: SkillDisponible = { id: 'skills/diseno/frontend', nombre: 'Diseño frontend', descripcion: 'Svelte y accesibilidad', tipo: 'skills', estado: 'instalada' };
const datos: SkillDisponible = { id: 'skills/datos/sql', nombre: 'SQL', descripcion: 'Migraciones', tipo: 'skills', estado: 'disponible' };
const fases: FasePrevista[] = [
  { id: 'ui', titulo: 'Interfaz', area: 'frontend', detalle: 'Disponible con teclado', archivos: ['src/app.ts'] },
  { id: 'db', titulo: 'Base de datos', area: 'datos', detalle: 'Migración reversible', archivos: ['schema.sql'] },
];

test('cabe el formato de decisiones, las fuentes del stack y las skills más relevantes en 4000 bytes UTF-8', () => {
  const extras = Array.from({ length: 80 }, (_, i) => ({ ...datos, id: datos.id + i, descripcion: 'Migración '.repeat(15) }));
  const incluidas: SkillDisponible[] = [];
  const stack = { archivos: ['package.json'], lenguaje: 'TypeScript', stack: 'Svelte' };
  const mensaje = mensajePlanificacion('Frontend accesible en Svelte. ' + 'á'.repeat(700), contexto,
    { detallado: true, stack, skills: [...extras, frontend], incluidas });
  const [instrucciones, json] = mensaje.split('\n');
  expect(instrucciones).toContain('"decisiones":{"lenguaje"');
  expect(instrucciones).toContain('{"pregunta":');
  const datosContexto = JSON.parse(json);
  expect(datosContexto.stack_detectado).toEqual(stack);
  expect(datosContexto.archivos).toContain('src/app.test.ts');
  expect(datosContexto.skills[0].id).toBe(frontend.id);
  expect(datosContexto.skills.map((s: { id: string }) => s.id)).toEqual(incluidas.map(s => s.id));
  expect(incluidas.length).toBeLessThan(extras.length);
  expect(new TextEncoder().encode(mensaje).length).toBeLessThanOrEqual(4000);
  expect(ordenarSkills([datos, frontend], 'Diseño frontend')[0]).toBe(frontend);
  expect(terminosSkills('Crear una interfaz para el proyecto', stack)).toEqual(['typescript', 'svelte', 'interfaz']);
});

test('descarta IDs que no salieron en la consulta, elimina duplicados y muestra decisiones vacías', () => {
  const { decisiones, aviso } = leerDecisiones({
    lenguaje: ' ', stack: null, skills: [
      { id: 'inventada', motivo: 'No corresponde' }, { id: frontend.id, motivo: 'Revisar foco', fases: ['ui', 'ajena'] },
      { id: frontend.id, motivo: 'Duplicada' },
    ], otras: [{ tema: 'Accesibilidad', eleccion: 'Operación con teclado', motivo: 'Requisito' }, { tema: 'Sin elección' }],
  }, [frontend], undefined, fases);
  expect(decisiones).toMatchObject({ lenguaje: 'Sin decidir', stack: 'Sin decidir',
    skills: [{ id: frontend.id, motivo: 'Revisar foco', elegida: true, fases: ['ui'] }],
    otras: [{ tema: 'Accesibilidad', eleccion: 'Operación con teclado', motivo: 'Requisito' }],
  });
  expect(decisiones.skills).toHaveLength(1);
  expect(aviso).toContain('inventada');
});

test('conserva npm y los scripts reales frente a una propuesta que impondría Bun', () => {
  const stack = detectarStack({ 'package.json': JSON.stringify({
    packageManager: 'npm@11', dependencies: { svelte: '5' }, devDependencies: { typescript: '6' },
    scripts: { start: 'node server.js', test: 'node --test' },
  }) }, ['bun.lock']);
  expect(stack).toMatchObject({ lenguaje: 'TypeScript', stack: 'Svelte + Node.js', gestor: 'npm', comando_correr: 'npm run start', test_command: 'npm run test' });
  const { decisiones } = leerDecisiones({ lenguaje: 'Rust', stack: 'Nativo', gestor: 'Bun', test_command: 'bun test' }, [], stack);
  expect(decisiones).toMatchObject({ lenguaje: 'TypeScript', stack: 'Svelte + Node.js', gestor: 'npm', test_command: 'npm run test' });
  expect(decisiones.motivo).toContain('package.json');
});

test('detecta desde Cargo, Python y Go y deja vacío un repositorio sin manifiestos', () => {
  expect(detectarStack({ 'Cargo.toml': '[package]\nname = "x"' }, ['src/main.rs']))
    .toMatchObject({ lenguaje: 'Rust', gestor: 'Cargo', comando_correr: 'cargo run', test_command: 'cargo test --offline' });
  expect(detectarStack({ 'pyproject.toml': '[tool.poetry]\n[tool.pytest.ini_options]\n[project]\ndependencies = ["fastapi"]' }, []))
    .toMatchObject({ lenguaje: 'Python', stack: 'FastAPI', gestor: 'Poetry', test_command: 'python3 -m pytest' });
  expect(detectarStack({ 'go.mod': 'module app' }, ['main.go']))
    .toMatchObject({ lenguaje: 'Go', gestor: 'Go Modules', comando_correr: 'go run .', test_command: 'go test ./...' });
  expect(detectarStack({ 'package.json': '{"devDependencies":{"svelte":"5"}}', 'src-tauri/Cargo.toml': '[dependencies]\ntauri = "2"' }, ['bun.lock']))
    .toMatchObject({ lenguaje: 'JavaScript + Rust', stack: 'Svelte + Bun + Tauri', gestor: 'bun + Cargo' });
  expect(detectarStack({ 'README.md': 'Rust' }, [])).toBeUndefined();
});

test('traslada el stack y solo las skills aprobadas a las fases correspondientes', () => {
  const { decisiones } = leerDecisiones({ stack: 'Svelte', test_command: 'npm run test', skills: [
    { id: frontend.id, motivo: 'Revisar foco', fases: ['ui'] }, { id: datos.id, motivo: 'Revisar esquema', fases: ['db'] },
  ] }, [frontend, datos], undefined, fases);
  expect(() => validarDecisionesAprobadas(decisiones, fases)).toThrow('Prepara «SQL»');
  decisiones.skills[1].elegida = false;
  expect(() => validarDecisionesAprobadas(decisiones, fases)).not.toThrow();
  const [ui, db] = aplicarDecisiones(fases, decisiones);
  expect(ui.detalle).toContain('Stack: Svelte');
  expect(ui.objetivo).toContain(frontend.id);
  expect(ui.objetivo).toContain('npm run test');
  expect(db.objetivo).not.toContain(frontend.id);
  expect(db.objetivo).not.toContain(datos.id);
  expect(fases[0].detalle).toBe('Disponible con teclado');
  decisiones.test_command = 'npm test && git push';
  expect(() => validarDecisionesAprobadas(decisiones, fases)).toThrow('sin operadores');
  ajustarSkillsPorFase(decisiones, 'ui', 'ui-2', 'partir');
  expect(decisiones.skills[0].fases).toEqual(['ui', 'ui-2']);
  ajustarSkillsPorFase(decisiones, 'ui-2', 'ui', 'unir');
  expect(decisiones.skills[0].fases).toEqual(['ui']);
});

test('un plugin activo solo se aprueba para fases que ejecuta Claude', () => {
  const plugin: SkillDisponible = { ...frontend, tipo: 'plugins' };
  const { decisiones } = leerDecisiones({ skills: [{ id: plugin.id, fases: ['ui'] }] }, [plugin], undefined, fases);
  expect(() => validarDecisionesAprobadas(decisiones, fases, 'codex')).toThrow('Claude');
  expect(() => validarDecisionesAprobadas(decisiones, fases, 'claude')).not.toThrow();
});
