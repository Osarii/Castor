import { expect, test } from 'bun:test';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { prepararTrabajo, ejecutarTrabajo } from './trabajos';

function origen(): ObjetivoPersistente {
  return {
    id: 'origen', titulo: 'Revisión recurrente', estado: 'verificado', cuenta_codex: 'principal', cuenta_claude: 'revision',
    politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 2, sustituciones: 0, estancamiento: 1,
      max_invocaciones: 3, max_fases_por_corrida: 1, ventanas_utc: [{ dias: [1], inicio: 600, fin: 900 }], vence_en: '2030-01-01T00:00:00Z' },
    tareas: [{ id: 'revision', criterio: 'Revisar el proyecto', depende_de: [], estado: 'verificada', intentos: 2,
      intentos_agente: 1, intentos_totales: 2, agentes: ['codex'], motivo: 'Verificada', mision: 'corrida-anterior',
      revision_manual: true, archivos_aceptacion: ['prueba.ts'], prueba_aceptacion: 'bun test prueba.ts', cuenta: 'principal',
      variantes: [{ agente: 'codex', manifiesto: { project: { repo: '/proyecto', base_commit: 'base-configurada' }, budget: { max_tokens: 100 } } }] }],
    avisos: [], creado_en: '2026-01-01T00:00:00Z', pausado: true, cancelado: false, vencido: false,
    invocaciones_reservadas: 3, revision_plan: 2,
  };
}

test('cada recurrencia crea un objetivo distinto, aun cuando el original terminó', () => {
  const o = origen(), primera = prepararTrabajo(o, 'solicitud-1'), segunda = prepararTrabajo(o, 'solicitud-2');
  expect(primera.solicitud_id).not.toBe(segunda.solicitud_id);
  expect(primera.tareas).toHaveLength(1);
  expect(primera.tareas[0]).not.toHaveProperty('estado');
  expect(primera.tareas[0]).not.toHaveProperty('intentos');
  expect(primera).not.toHaveProperty('invocaciones_reservadas');
  expect(primera.tareas[0]).not.toHaveProperty('mision');
});

test('conserva cuentas, presupuesto, horarios, aceptación, permisos y revisiones manuales', () => {
  const o = origen(), entrada = prepararTrabajo(o, 'nueva');
  expect(entrada.politica).toEqual({ ...o.politica, vence_en: undefined });
  expect(o.politica.vence_en).toBe('2030-01-01T00:00:00Z');
  expect(entrada.cuenta_codex).toBe('principal'); expect(entrada.cuenta_claude).toBe('revision');
  expect(entrada.tareas[0].cuenta).toBe('principal');
  expect(entrada.tareas[0].prueba_aceptacion).toBe('bun test prueba.ts');
  expect(entrada.tareas[0].archivos_aceptacion).toEqual(['prueba.ts']);
  expect(entrada.tareas[0].revision_manual).toBe(true);
  expect(entrada.tareas[0].variantes).toEqual(o.tareas[0].variantes!);
});

test('preparar una ejecución no modifica el objetivo original ni comparte su contrato mutable', () => {
  const o = origen(), antes = structuredClone(o), entrada = prepararTrabajo(o, 'nueva');
  entrada.politica.max_invocaciones = 1;
  entrada.tareas[0].variantes[0].manifiesto.project = {};
  expect(o).toEqual(antes);
});

test('objetivo cancelado y fase sin contrato fallan antes de crear o gastar cuota', () => {
  const o = origen(); o.cancelado = true; expect(() => prepararTrabajo(o, 'nueva')).toThrow('cancelado');
  o.cancelado = false; o.tareas[0].variantes = []; expect(() => prepararTrabajo(o, 'nueva')).toThrow('contrato reutilizable');
});

test('aprobar un trabajo crea una ejecución nueva y autoriza solo la primera fase manual', async () => {
  const o = origen(), pasos: string[] = [];
  await ejecutarTrabajo(o.id, 'nueva', {
    listar: async () => [o],
    crear: async entrada => { expect(entrada.solicitud_id).toBe('nueva'); pasos.push('crear'); return { ...o, id: 'nueva' }; },
    aprobarTarea: async (id, tarea, fuente) => { expect([id, tarea, fuente]).toEqual(['nueva', 'revision', 'boton:automatizaciones']); pasos.push('aprobar'); return o; },
    continuar: async () => { throw new Error('No debe continuar dos veces'); },
  }, () => async nueva => { expect(nueva.id).toBe('nueva'); pasos.push('vincular'); });
  expect(pasos).toEqual(['crear', 'vincular', 'aprobar']);
});

test('sin revisión manual se usa continuar con confirmación explícita y nunca el ID original', async () => {
  const o = origen();
  let llamadas = 0;
  await ejecutarTrabajo(o.id, 'nueva', {
    listar: async () => [o], crear: async () => ({ ...o, id: 'nueva', tareas: o.tareas.map(t => ({ ...t, revision_manual: false })) }),
    aprobarTarea: async () => { throw new Error('No hay revisión manual'); },
    continuar: async (id, confirmado) => { expect([id, confirmado]).toEqual(['nueva', true]); llamadas++; return o; },
  }, () => async () => {});
  expect(llamadas).toBe(1);
});

test('si falla crear no se despacha ni aprueba nada', async () => {
  const o = origen(); let envios = 0;
  await expect(ejecutarTrabajo(o.id, 'nueva', {
    listar: async () => [o], crear: async () => { throw new Error('Contrato obsoleto'); },
    aprobarTarea: async () => { envios++; return o; }, continuar: async () => { envios++; return o; },
  }, () => async () => {})).rejects.toThrow('Contrato obsoleto');
  expect(envios).toBe(0);
});

test('sin proyecto no crea; si falla el despacho conserva el vínculo creado', async () => {
  const o = origen(); let creado = false, vinculo = '';
  const motor = { listar: async () => [o], crear: async () => { creado = true; return { ...o, id: 'nueva' }; },
    aprobarTarea: async () => { throw Error('Despacho fallido'); }, continuar: async () => o };
  await expect(ejecutarTrabajo(o.id, 'solicitud', motor, () => { throw Error('Sin proyecto'); })).rejects.toThrow('Sin proyecto');
  expect(creado).toBe(false);
  await expect(ejecutarTrabajo(o.id, 'solicitud', motor, () => async n => { vinculo = n.id; })).rejects.toThrow('Despacho fallido');
  expect(vinculo).toBe('nueva');
});

test('el recorrido real registra el objetivo en el chat y tareasVisibles antes de un despacho fallido', async () => {
  if (typeof (globalThis as any).$state === 'undefined') {
    (globalThis as any).$state = Object.assign((v: unknown) => v, { snapshot: (v: unknown) => v });
  }
  const estado = await import('$lib/estado');
  const proyectosAntes = estado.proyectos.lista, objetivosAntes = estado.tareasUI.objetivos;
  const proyectoId = 'proyecto-recurrencia-prueba';
  const anterior = estado.chats.porProyecto[proyectoId];
  try {
    estado.proyectos.lista = [{ id: proyectoId, nombre: 'Prueba', iniciales: 'P', color: '', estado: 'nuevo', estadoTexto: '', subtitulo: '',
      x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] }, etapas: [], dispositivo: '', tareas: [] }];
    estado.agregarMensajeChat(proyectoId, { rol: 'sistema', texto: 'Origen', objetivoId: 'origen' });
    const fuente = await Bun.file(new URL('./estado.ts', import.meta.url)).text();
    const codigo = fuente.slice(fuente.indexOf('continuar: async'), fuente.indexOf('  avisar:')).trim().replace(/,$/, '');
    const o = origen();
    const motor = { listar: async () => [o], crear: async () => {
      const nueva = { ...o, id: 'nueva-recurrencia' }; estado.tareasUI.objetivos = [nueva]; return nueva;
    }, aprobarTarea: async () => { throw Error('Motor no disponible'); }, continuar: async () => o };
    const cargar = async (ruta: string) => ruta === './trabajos' ? { ejecutarTrabajo }
      : ruta === '$lib/estado' ? estado : { servicioObjetivos: motor };
    const accion = new Function('cargar', new Bun.Transpiler({ loader: 'ts' }).transformSync(`return ({ ${codigo.replaceAll('import(', 'cargar(')} }).continuar;`))(cargar);
    await expect(accion('origen', 'solicitud')).rejects.toThrow('Motor no disponible');
    expect(estado.idsObjetivosProyecto(proyectoId)).toContain('nueva-recurrencia');
    expect(estado.tareasVisibles().map(t => t.id)).toContain('nueva-recurrencia');
  } finally {
    estado.proyectos.lista = proyectosAntes; estado.tareasUI.objetivos = objetivosAntes;
    if (anterior) estado.chats.porProyecto[proyectoId] = anterior; else delete estado.chats.porProyecto[proyectoId];
  }
});

test('una repetición de un objetivo vencido nace sin fecha límite heredada', () => {
  const o = origen();
  o.politica.vence_en = '2020-01-01T00:00:00Z';
  o.vencido = true;
  expect(prepararTrabajo(o, 'otra').politica.vence_en).toBeUndefined();
  expect(o.politica.vence_en).toBe('2020-01-01T00:00:00Z');
});
