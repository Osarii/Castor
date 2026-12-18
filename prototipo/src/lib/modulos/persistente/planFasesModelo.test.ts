import { expect, test } from 'bun:test';
import { debeReiniciarPlan, editarEstructura, explicitarDependencias, lineas, type ContextoPlanFases } from './planFasesModelo';

function plan() {
  return explicitarDependencias(['a', 'b', 'c'].map(id => ({
    id, titulo: id, detalle: id, archivos: [id], pasos: ['uno', 'dos'], area: 'backend' as const,
  })));
}

test('sube una fase conservando sus dependencias y limpia líneas vacías', () => {
  const fases = editarEstructura(plan(), 2, 'subir');
  expect(fases.map(f => f.id)).toEqual(['a', 'c', 'b']);
  expect(fases[1].depende_de).toEqual(['b']);
  expect(lineas(' a\n\n b ')).toEqual(['a', 'b']);
});

test('parte y une sin perder dependencias ni habilitar una fase única', () => {
  const fases = editarEstructura(plan(), 1, 'partir', 'd');
  expect(fases[2].depende_de).toEqual(['b', 'a']);
  expect(fases[2].pasos).toEqual(['dos']);
  expect(fases[3].depende_de).toEqual(['d']);
  const unidas = editarEstructura(fases, 1, 'unir');
  expect(unidas[2].depende_de).toEqual(['b']);
  expect(unidas[1].pasos).toEqual(['uno', 'dos']);
  expect(editarEstructura(unidas.slice(0, 2), 0, 'unir')).toHaveLength(2);
});

test('la revisión conserva los rangos al intentar dividir, unir o mover un lote', () => {
  const fases = plan().map((fase, i) => i === 0 ? fase : {
    ...fase,
    lote_datos: { serie: 'partidos', desde: i === 1 ? 1 : 9, hasta: i === 1 ? 8 : 12, total: 12, bytes_estimados: 100_000 },
  });
  expect(editarEstructura(fases, 1, 'partir', 'd')).toBe(fases);
  expect(editarEstructura(fases, 1, 'unir')).toBe(fases);
  expect(editarEstructura(fases, 0, 'unir')).toBe(fases);
  expect(editarEstructura(fases, 0, 'bajar')).toBe(fases);
  expect(editarEstructura(fases, 2, 'subir')).toBe(fases);
  expect(editarEstructura(fases, 0, 'partir', 'd')[2].lote_datos).toEqual(fases[1].lote_datos);
});

test('la revisión compartida muestra el motivo de rechazo del plan', async () => {
  const fuente = await Bun.file(new URL('./FasesPrevistas.svelte', import.meta.url)).text();
  expect(fuente).toContain('error = e instanceof Error ? e.message : String(e)');
  expect(fuente).toContain('{#if error}<p class="fp-error" role="alert">{error}</p>{/if}');
});

test('las entradas de escritorio abren la revisión compartida antes de crear', async () => {
  const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();
  const entradas = await Promise.all([
    leer('../../layout/ModalCrearProyecto.svelte'),
    leer('../../layout/NuevaTarea.svelte'),
    leer('../proyecto/Lista.svelte'),
    leer('../../shell/Principal.svelte'),
    leer('../chat/VistaChat.svelte'),
    leer('../asistente/Asistente.svelte'),
    leer('../asistente/coordinador/Coordinador.svelte'),
    leer('../apps/HerramientasApps.svelte'),
    leer('./CrearObjetivo.svelte'),
  ]);
  const [proyecto, tarea, lista, principal, chat, bot, coordinar, plantilla, persistente] = entradas;
  expect(proyecto).toContain('<NuevaTarea abierto nuevoProyecto');
  expect(tarea).toContain('onCrear={crear}');
  expect(tarea).toContain('crearObjetivoPorFases(revision.prompt');
  expect(lista).toContain('<ModalCrearProyecto');
  expect(principal).toContain("import('$lib/layout/ModalCrearProyecto.svelte')");
  expect(chat).toContain('<NuevaTarea abierto');
  expect(bot).toContain('layout/NuevaTarea.svelte');
  expect(plantilla).toContain('<NuevaTarea abierto appEscritorio');
  for (const entrada of [coordinar, persistente]) {
    expect(entrada).toContain('<FasesPrevistas');
    expect(entrada).toContain('crearObjetivoPorFases(revision.prompt');
  }
  for (const entrada of entradas) expect(entrada).not.toContain('servicioObjetivos.crear(');
});

test('debeReiniciarPlan conserva el plan al pasar de sin proyecto a proyecto creado y reinicia al cambiar proyecto o contexto', () => {
  const base: ContextoPlanFases = {
    prompt: 'Crear panel de métricas',
    repo: '/tmp/proyecto',
    proveedor: 'codex',
    proveedorPlan: 'codex',
    proyectoPlan: '',
  };
  expect(debeReiniciarPlan({ ...base, proyectoPlan: undefined }, { ...base, proyectoPlan: 'proy-1' })).toBe(false);
  expect(debeReiniciarPlan(base, { ...base, proyectoPlan: 'proy-1' })).toBe(false);
  expect(debeReiniciarPlan({ ...base, proyectoPlan: '   ' }, { ...base, proyectoPlan: 'proy-1' })).toBe(false);
  expect(debeReiniciarPlan({ ...base, proyectoPlan: 'proy-1' }, { ...base, proyectoPlan: 'proy-1' })).toBe(false);

  expect(debeReiniciarPlan({ ...base, proyectoPlan: 'proy-1' }, { ...base, proyectoPlan: 'proy-2' })).toBe(true);
  expect(debeReiniciarPlan({ ...base, proyectoPlan: 'proy-1' }, { ...base, proyectoPlan: '' })).toBe(true);
  expect(debeReiniciarPlan(base, { ...base, prompt: 'Otro pedido' })).toBe(true);
  expect(debeReiniciarPlan(base, { ...base, repo: '/tmp/otro-repo' })).toBe(true);
  expect(debeReiniciarPlan(base, { ...base, proveedor: 'claude' })).toBe(true);
  expect(debeReiniciarPlan(base, { ...base, proveedorPlan: 'claude' })).toBe(true);
});

test('FasesPrevistas no enlaza undefined a SelectorCuentaFase', async () => {
  const fuente = await Bun.file(new URL('./FasesPrevistas.svelte', import.meta.url)).text();
  expect(fuente).not.toContain('bind:cuenta={cuentasFases[fase.id]}');
  expect(fuente).toContain('bind:cuenta={() => cuentasFases[fase.id] ?? \'\'');
});

test('crear la carpeta al revisar no reinicia la autorización de cuota', async () => {
  const fuente = await Bun.file(new URL('./FasesPrevistas.svelte', import.meta.url)).text();
  expect(fuente).toContain('if (asegurandoCarpeta && ultimoContextoPlan) actual.repo = ultimoContextoPlan.repo;');
  expect(fuente).toContain('asegurandoCarpeta = true;\n        const rutaLista = await asegurarCarpeta();');
});
