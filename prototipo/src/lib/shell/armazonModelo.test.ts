import { expect, test } from 'bun:test';
import { actividadDeFases, agentesVisibles, agruparActividad, aliasAgente, anchoInspector, comandoTeclado, comandosEscritorio, estadoAgente, modeloDeFase, motivoCuotaAgotada, motivosAgentes, proyectoVisible, rutaArchivo, textoReinicio, type EstadoLlave } from './armazonModelo';
import { actualizarAgentes } from '$lib/modulos/hoy/hoyModelo';
import type { Lectura } from '$lib/modulos/cuotas/modelo';

test('el menú y los atajos comparten identificadores únicos y el modificador de la plataforma', () => {
  expect(new Set(comandosEscritorio.map(c => c.id)).size).toBe(comandosEscritorio.length);
  const base = { code: 'Digit1', key: '1', metaKey: true, ctrlKey: false, shiftKey: false, altKey: false };
  expect(comandoTeclado(base, true)).toBe('hoy');
  expect(comandoTeclado(base, false)).toBeUndefined();
  expect(comandoTeclado({ ...base, code: 'BracketLeft', key: '[' }, true)).toBe('atras');
  expect(comandoTeclado({ ...base, ctrlKey: true, metaKey: false }, false)).toBe('hoy');
  expect(comandoTeclado({ ...base, code: 'Digit0', key: 'º', altKey: true }, true)).toBe('panel-inspector');
  expect(comandoTeclado({ ...base, code: 'KeyN', key: 'n' }, true)).toBe('agregar-proyecto');
  expect(comandoTeclado({ ...base, code: 'KeyN', key: 'Dead', altKey: true }, true)).toBe('nueva-conversacion');
  expect(comandoTeclado({ ...base, code: 'KeyN', key: 'n', metaKey: false, ctrlKey: true, altKey: true }, false)).toBe('nueva-conversacion');
});

test('la lista conserva proyectos fijados y usa los estados de tarea', () => {
  expect(proyectoVisible('ok', [], false)).toBe(false);
  expect(proyectoVisible('ok', [], true)).toBe(true);
  expect(proyectoVisible('borr', [{ estado: 'necesita' }], false)).toBe(true);
  expect(anchoInspector(Infinity)).toBe(300);
  expect(anchoInspector(500)).toBe(420);
});

test('Coordinar usa Mayús+2 y respeta los cinco atajos de navegación', () => {
  expect(comandosEscritorio.find(c => c.id === 'coordinar')).toEqual({
    id: 'coordinar', menu: 'Ir', nombre: 'Coordinar un proyecto nuevo', atajo: 'CmdOrCtrl+Shift+2',
  });
  const base = { code: 'Digit2', key: '2', metaKey: true, ctrlKey: false, shiftKey: false, altKey: false };
  const destinos = ['hoy', 'bot-quimera', 'proyectos', 'agentes', 'skills'];
  for (const [indice, destino] of destinos.entries()) {
    const digito = String(indice + 1);
    expect(comandoTeclado({ ...base, code: `Digit${digito}`, key: digito }, true)).toBe(destino);
  }
  const mayus = { ...base, key: '"', shiftKey: true };
  expect(comandoTeclado(mayus, true)).toBe('coordinar');
  expect(comandoTeclado({ ...mayus, metaKey: false, ctrlKey: true }, false)).toBe('coordinar');
  expect(comandoTeclado({ ...mayus, altKey: true }, true)).toBeUndefined();
});

const agente = { id: 'claude', nombre: 'Claude Code', instalado: true, estado_sesion: 'sesion_activa', lee: true, escribe: true, sandbox: true, recibos: true, planifica: true, api: false };

test('las fuentes solo muestran agentes trabajando o que requieren atención', () => {
  const registro = ['Trabajando', 'En reposo', 'Sin dato', 'Requiere atención', 'Falta llave', 'Sin sesión']
    .map((estado, id) => ({ estado, id }));
  expect(agentesVisibles(registro)).toEqual([registro[0], registro[3]]);
  expect(agentesVisibles(registro.slice(1, 3))).toEqual([]);
  expect(agentesVisibles([])).toEqual([]);
});

test('el reposo de CLI requiere una sesión comprobada y actividad actualizada', () => {
  expect(estadoAgente(agente, new Map(), new Map(), true).estado).toBe('En reposo');
  expect(estadoAgente(agente, new Map(), new Map(), false).estado).toBe('Sin dato');
  expect(estadoAgente(agente, new Map(), new Map(), true, undefined, undefined, false).estado).toBe('Sin dato');
  for (const id of ['codex', 'agy', 'gemini']) {
    expect(estadoAgente({ ...agente, id, estado_sesion: 'no_comprobable' }, new Map(), new Map(), true).estado).toBe('Sin dato');
  }
  expect(aliasAgente('Gemini CLI')).toBe('gemini');
});

const fases = [
  { id: 'a', estado: 'verificada', criterio: 'Preparar repositorio', mision: 'm-a' },
  { id: 'b', estado: 'en_curso', criterio: 'Criterios de la API', mision: 'm-b',
    plan_fase: { id: 'b', titulo: 'API REST y generación de anuncios', area: 'backend', detalle: '', archivos: [] } },
  { id: 'c', estado: 'en_curso', criterio: 'Revisar la interfaz', mision: 'm-c' },
  { id: 'd', estado: 'pendiente', criterio: 'Publicar' },
] as const satisfies Parameters<typeof actividadDeFases>[0][number]['objetivo']['tareas'];
const tarea = { id: 'objetivo-1', titulo: 'Generar anuncios', proyecto: { id: 'proyecto-1', nombre: 'Generador de publicidad' },
  objetivo: { tareas: fases } };
const agentesEnPaso = (rol: string | null, agente = 'claude') =>
  actualizarAgentes(new Map(), [], { tipo: 'agente', inicio_ms: 10, agente, rol });

test('muestra el objetivo, el número, el título y la etapa que informa la traza', () => {
  for (const [rol, etapa] of [['supervisor', 'Planificar'], ['implementer', 'Implementar'], ['auditor', 'Auditar'], [null, undefined]] as const) {
    const activos = actividadDeFases([tarea], new Map([['m-a', agentesEnPaso(rol)], ['m-b', agentesEnPaso(rol)]]));
    expect(activos).toHaveLength(1);
    expect(activos[0]).toMatchObject({ proyecto: 'Generador de publicidad', objetivo: 'Generar anuncios',
      etapa, fase: { numero: 2, texto: 'Fase 2 de 4 · API REST y generación de anuncios' } });
    const estado = estadoAgente(agente, agruparActividad(activos), new Map(), true);
    expect(estado.subtitulo).toBe('Generador de publicidad · Fase 2');
  }
});

test('sin fase ni objetivo registrados muestra solo el proyecto', () => {
  const activo = { nombre: 'Claude', proyecto: 'Repositorio' };
  expect(estadoAgente(agente, agruparActividad([activo]), new Map(), false)).toEqual({
    estado: 'Trabajando', actividad: [activo], subtitulo: 'Repositorio', modelo: undefined,
  });
});

test('un agente con dos fases simultáneas cuenta una vez y conserva ambas', () => {
  const activos = actividadDeFases([tarea], new Map([['m-b', agentesEnPaso('implementer')], ['m-c', agentesEnPaso('auditor', 'Claude Code')]]));
  const actividad = agruparActividad(activos);
  expect(actividad.size).toBe(1);
  const estado = estadoAgente(agente, actividad, new Map(), true);
  expect(estado.actividad?.map(a => [a.fase?.texto, a.etapa])).toEqual([
    ['Fase 2 de 4 · API REST y generación de anuncios', 'Implementar'], ['Fase 3 de 4 · Revisar la interfaz', 'Auditar'],
  ]);
});

test('Ir a la fase abre el proyecto y selecciona la fase dentro de su tarea', async () => {
  const otraTarea = { ...tarea, id: 'objetivo-2', proyecto: { id: 'proyecto-2', nombre: 'Otro proyecto' },
    objetivo: { tareas: [{ ...fases[1], id: 'fase-propia', mision: 'm-otra' }] } };
  const activos = actividadDeFases([tarea, otraTarea], new Map([['m-b', agentesEnPaso('implementer')], ['m-otra', agentesEnPaso('auditor')]]));
  if (typeof globalThis.$state === 'undefined') Object.assign(globalThis, { $state: (valor: unknown) => valor });
  const { nav } = await import('$lib/estado/navegacion.svelte');
  const { abrirTareaTablero } = await import('./accionesSeccion');
  const fase = activos[1].fase!;
  abrirTareaTablero(...fase.destino);
  expect(nav).toMatchObject({ proyecto: 'proyecto-2', tarea: 'objetivo-2', pestana: 'fases', fase: 'fase-propia' });
});

test('la atención por sesión, error, fase y cuota incluye el motivo accionable', () => {
  for (const [estado_sesion, motivo] of [['sin_sesion', 'Inicia sesión'], ['error_de_ejecucion', 'Revisa los permisos']]) {
    expect(estadoAgente({ ...agente, estado_sesion }, new Map(), new Map(), true)).toMatchObject({
      estado: estado_sesion === 'sin_sesion' ? 'Sin sesión' : 'Requiere atención', motivo: expect.stringContaining(motivo),
    });
  }
  const motivo = 'Fase bloqueada. Revisa el acceso al repositorio.';
  expect(estadoAgente(agente, new Map(), new Map([['claude', motivo]]), true)).toEqual({ estado: 'Requiere atención', motivo });
  const cuota = 'Cuota de sesión agotada · reinicia a las 15:54.';
  expect(estadoAgente(agente, new Map(), new Map(), true, undefined, cuota)).toEqual({ estado: 'Requiere atención', motivo: cuota });
});

test('los servicios API toman su estado del llavero y distinguen ausencia, validación e incertidumbre', () => {
  const api = { ...agente, id: 'openrouter', api: true, instalado: false, estado_sesion: 'sin_sesion' };
  const ver = (llave?: EstadoLlave) => estadoAgente(api, new Map(), new Map(), true,
    llave ? new Map([[api.id, llave]]) : new Map());
  expect(ver().estado).toBe('Falta llave');
  expect(ver('valida').estado).toBe('En reposo');
  expect(ver('invalida')).toMatchObject({ estado: 'Requiere atención', motivo: expect.stringContaining('Reemplaza') });
  expect(ver('sin_probar').estado).toBe('Sin dato');
  expect(estadoAgente(api, new Map(), new Map(), true).estado).toBe('Sin dato');
  expect(aliasAgente('DeepSeek API')).toBe('deepseek');
});

test('el reinicio usa fecha local corta y omite segundos y marcas caducadas', () => {
  const marca = (dia: number, hora: number, minuto: number) => new Date(2026, 11, dia, hora, minuto).getTime();
  const ahora = marca(7, 9, 0);
  expect(textoReinicio(marca(7, 15, 54), ahora)).toBe('reinicia a las 15:54');
  expect(textoReinicio(marca(10, 8, 29), ahora)).toBe('reinicia el jueves 08:29');
  expect(textoReinicio(marca(17, 8, 29), ahora)).toBe('reinicia el 17 dic 08:29');
  expect(textoReinicio(marca(7, 8, 29), ahora)).toBe('sin hora de reinicio');
  expect(textoReinicio(null, ahora)).toBe('sin hora de reinicio');
});

test('atribuye la cuota agotada solo a la sesión con datos del perfil que muestra el registro', () => {
  const ahora = new Date(2026, 11, 7, 9).getTime();
  const lectura: Lectura = { proveedor: 'codex', cuenta: 'predeterminada', recibidoEn: ahora, motivo: null,
    datos: { primary: { usedPercent: 100, windowDurationMins: 300, resetsAt: ahora / 1000 + 3600 } } };
  expect(motivoCuotaAgotada(lectura, ahora)).toBe('Cuota de sesión agotada · reinicia a las 10:00.');
  expect(motivoCuotaAgotada(lectura, ahora + 3_600_000)).toBeUndefined();
  expect(motivoCuotaAgotada({ ...lectura, cuenta: 'otra' }, ahora)).toBeUndefined();
});

test('un bloqueo con evidencia se atribuye al último agente registrado y conserva el diagnóstico', () => {
  const fase = { estado: 'bloqueada' as const, motivo: 'El agente perdió acceso al repositorio.',
    uso_intentos: [{ mision: 'm', agente: 'Codex', reservadas: 1 }] };
  const tareas = [{ titulo: 'Revisar cambios', objetivo: { tareas: [
    { ...fase, estado: 'auditoria_incompleta' as const }, { ...fase, motivo: ' ' }, fase,
  ] } }];
  expect([...motivosAgentes(tareas)]).toEqual([['codex', 'Revisar cambios · fase 3. El agente perdió acceso al repositorio.']]);
});

test('lee los modelos del rol configurado y no asigna un modelo sin evidencia', () => {
  const fase = { variantes: [{ agente: 'codex', manifiesto: {
    assignments: [{ agent: 'codex', config: { modelo: 'modelo-implementador' } }],
    auditor_config: { modelo: 'modelo-auditor' },
  } }] };
  expect(modeloDeFase(fase)).toBe('modelo-implementador');
  expect(modeloDeFase(fase, { nombre: 'Claude', rol: 'auditor' })).toBe('modelo-auditor');
  expect(modeloDeFase(fase, { nombre: 'Claude', rol: 'implementador' })).toBeUndefined();
});

test('una ruta de archivo del diff permanece bajo el worktree', () => {
  expect(rutaArchivo('/copia', 'src/archivo.ts')).toBe('/copia/src/archivo.ts');
  expect(rutaArchivo('/copia', '../archivo.ts')).toBeUndefined();
  expect(rutaArchivo('/copia', '/archivo.ts')).toBeUndefined();
  expect(rutaArchivo('/copia', 'D:/archivo.ts')).toBeUndefined();
});
