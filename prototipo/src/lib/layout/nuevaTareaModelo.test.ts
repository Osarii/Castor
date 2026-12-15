import { expect, test } from 'bun:test';
import {
  aplicarDatosInicialesSobreBorrador,
  borradorTieneContenido,
  CLAVE_BORRADOR_NUEVA_APP,
  CLAVE_BORRADOR_NUEVO_PROYECTO,
  claveBorradorNuevaTarea,
  deserializarBorradorNuevoProyecto,
  etiquetaBotonPrincipal,
  formatearTiempoTranscurrido,
  guardarBorradorNuevoProyecto,
  leerBorradorNuevoProyecto,
  limpiarBorradorNuevoProyecto,
  nombreAgentePlan,
  pasoActualNuevaTarea,
  principalDeshabilitadoNuevaTarea,
  queFaltaNuevaTarea,
  serializarBorradorNuevoProyecto,
  textoCargaPlanificacion,
  VERSION_BORRADOR_NUEVO_PROYECTO,
  type BorradorNuevoProyecto,
  type DatosNuevaTarea,
  pasoVisibleNuevaTarea,
  pieNuevaTarea,
} from './nuevaTareaModelo';

function base(parcial: Partial<DatosNuevaTarea> = {}): DatosNuevaTarea {
  return {
    crearProyecto: true,
    proyectoId: '',
    titulo: 'Agenda de citas',
    repo: '/tmp/agenda',
    criterio: 'Crear un calendario con recordatorios locales.',
    estadoCarpeta: 'repositorio',
    deteccion: 'lista',
    faltaPlan: '',
    planListo: false,
    planificando: false,
    creando: false,
    puedePlanificar: true,
    puedeCrear: false,
    ...parcial,
  };
}

test('indica qué falta en orden claro cuando el formulario está incompleto', () => {
  expect(queFaltaNuevaTarea(base({ titulo: '   ' }))).toBe('Falta el nombre');
  expect(queFaltaNuevaTarea(base({ repo: '' }))).toBe('Falta elegir la carpeta');
  expect(queFaltaNuevaTarea(base({ estadoCarpeta: 'sin_git' }))).toBe('Falta preparar la carpeta con Git');
  expect(queFaltaNuevaTarea(base({ estadoCarpeta: 'no_existe' }))).toBe('La carpeta no existe');
  expect(queFaltaNuevaTarea(base({ criterio: '' }))).toBe('Falta describir qué debe hacer');
  expect(queFaltaNuevaTarea(base({ crearProyecto: false, proyectoId: '' }))).toBe('Falta elegir el proyecto');
  expect(queFaltaNuevaTarea(base({ deteccion: 'vacia' }))).toBe('Falta iniciar sesión en un agente');
  expect(queFaltaNuevaTarea(base({ faltaPlan: 'Falta autorizar la planificación', puedePlanificar: false }))).toBe(
    'Falta autorizar la planificación',
  );
  expect(queFaltaNuevaTarea(base())).toBe('');
  expect(queFaltaNuevaTarea(base({ carpetaAutomatica: true, repo: '', estadoCarpeta: 'no_existe' }))).toBe('');
});

test('avanza el paso y actualiza etiqueta y habilitación del botón principal', () => {
  const incompleto = base({ repo: '' });
  expect(pasoActualNuevaTarea(incompleto)).toBe(1);
  expect(etiquetaBotonPrincipal(incompleto)).toBe('Planificar');
  expect(principalDeshabilitadoNuevaTarea(incompleto)).toBe(true);

  const listoParaPlanificar = base();
  expect(pasoActualNuevaTarea(listoParaPlanificar)).toBe(2);
  expect(etiquetaBotonPrincipal(listoParaPlanificar)).toBe('Planificar');
  expect(principalDeshabilitadoNuevaTarea(listoParaPlanificar)).toBe(false);

  const planificando = base({ planificando: true, puedePlanificar: false });
  expect(etiquetaBotonPrincipal(planificando)).toBe('Planificando…');
  expect(principalDeshabilitadoNuevaTarea(planificando)).toBe(true);
  expect(queFaltaNuevaTarea(planificando)).toBe('');

  const planListoProyecto = base({ planListo: true, puedeCrear: true });
  expect(pasoActualNuevaTarea(planListoProyecto)).toBe(3);
  expect(etiquetaBotonPrincipal(planListoProyecto)).toBe('Crear proyecto');
  expect(principalDeshabilitadoNuevaTarea(planListoProyecto)).toBe(false);

  const planListoTarea = base({ crearProyecto: false, proyectoId: 'p1', criterio: '', planListo: true, puedeCrear: true });
  expect(pasoActualNuevaTarea(planListoTarea)).toBe(3);
  expect(etiquetaBotonPrincipal(planListoTarea)).toBe('Crear tarea');
  expect(principalDeshabilitadoNuevaTarea(planListoTarea)).toBe(false);
});

function crearAlmacenMemoria() {
  const mapa = new Map<string, string>();
  return {
    mapa,
    getItem: (clave: string) => mapa.get(clave) ?? null,
    setItem: (clave: string, valor: string) => { mapa.set(clave, valor); },
    removeItem: (clave: string) => { mapa.delete(clave); },
  };
}

test('serializa y recupera un borrador completo de ida y vuelta', () => {
  const entrada: Omit<BorradorNuevoProyecto, 'version'> = {
    proyectoCreadoId: 'mini-tickets-existente',
    titulo: 'Panel de campañas',
    repo: '/Users/jared/proyectos/campanas',
    criterio: 'Crear API y pantalla de seguimiento.',
    permisos: 'completo',
    base: 'main',
    archivos: 'src/**\ntests/**',
    pruebas: 'tests/api.test.ts',
    comando: 'bun test',
    roles: {
      supervisor: { agente: 'claude', modelo: 'claude-sonnet-4-6', esfuerzo: 'medium' },
      implementador: { agente: 'codex', modelo: 'gpt-5.4', esfuerzo: 'high' },
      auditor: { agente: 'deepseek', modelo: 'deepseek-reasoner', esfuerzo: 'high' },
    },
    cuentaCodex: 'personal',
    cuentaClaude: 'trabajo',
    cuentaAgy: 'principal',
    proveedorPlan: 'codex',
    cuentaPlanificacion: 'personal',
    modeloPlan: '',
    pedidoOriginal: 'Crear API y pantalla de seguimiento.',
    especificacion: '1. API REST de campañas.\n2. Vista de listado.',
    autorizado: true,
  };

  const serializado = serializarBorradorNuevoProyecto(entrada);
  const recuperado = deserializarBorradorNuevoProyecto(serializado);
  expect(recuperado).toEqual({ version: VERSION_BORRADOR_NUEVO_PROYECTO, ...entrada });
});

test('lee borradores anteriores sin id y descarta el id si se elige otra carpeta', () => {
  const anterior = deserializarBorradorNuevoProyecto(serializarBorradorNuevoProyecto({ titulo: 'App', repo: '/apps/uno' }))!;
  expect(anterior.proyectoCreadoId).toBeUndefined();
  const borrador = { ...anterior, proyectoCreadoId: 'p-guardado' };
  expect(aplicarDatosInicialesSobreBorrador(borrador, { repoInicial: '/apps/uno' }).proyectoCreadoId).toBe('p-guardado');
  expect(aplicarDatosInicialesSobreBorrador(borrador, { repoInicial: '/apps/dos' }).proyectoCreadoId).toBeUndefined();
});

test('ignora borradores corruptos, sin versión o de otra versión', () => {
  expect(deserializarBorradorNuevoProyecto(null)).toBeNull();
  expect(deserializarBorradorNuevoProyecto('')).toBeNull();
  expect(deserializarBorradorNuevoProyecto('{no-json')).toBeNull();
  expect(deserializarBorradorNuevoProyecto('[]')).toBeNull();
  expect(deserializarBorradorNuevoProyecto(JSON.stringify({ version: 99, titulo: 'Otro', permisos: 'medio' }))).toBeNull();
  expect(deserializarBorradorNuevoProyecto(JSON.stringify({ titulo: 'Sin versión', permisos: 'medio' }))).toBeNull();
  expect(
    deserializarBorradorNuevoProyecto(
      JSON.stringify({ version: VERSION_BORRADOR_NUEVO_PROYECTO, titulo: 'Malo', permisos: 'invalido' }),
    ),
  ).toBeNull();
});

test('nunca incluye campos secretos ni el plan de fases completo', () => {
  const contaminado = {
    titulo: 'Proyecto seguro',
    repo: '/tmp/seguro',
    criterio: 'Solo datos seguros',
    permisos: 'medio' as const,
    token: 'sk-secreto-123',
    apiKey: 'AIza-secreto',
    api_key: 'otra-llave',
    llave: 'privada',
    secret: 'top-secret',
    password: 'clave',
    fases: [{ id: 'api', titulo: 'API' }],
    fasesEditadas: [{ id: 'ui', titulo: 'UI' }],
  };

  const json = serializarBorradorNuevoProyecto(contaminado as unknown as Partial<Omit<BorradorNuevoProyecto, 'version'>>);
  for (const prohibido of ['sk-secreto-123', 'AIza-secreto', 'otra-llave', 'top-secret', 'token', 'apiKey', 'api_key', 'llave', 'secret', 'password', 'fases', 'fasesEditadas']) {
    expect(json).not.toContain(prohibido);
  }

  const desdeCrudo = deserializarBorradorNuevoProyecto(
    JSON.stringify({
      version: VERSION_BORRADOR_NUEVO_PROYECTO,
      ...contaminado,
    }),
  );
  expect(desdeCrudo).not.toBeNull();
  expect(Object.keys(desdeCrudo!)).not.toContain('token');
  expect(Object.keys(desdeCrudo!)).not.toContain('apiKey');
  expect(Object.keys(desdeCrudo!)).not.toContain('fases');
});

test('los datos iniciales mandan sobre el borrador y el almacenamiento ignora borradores vacíos', () => {
  const almacen = crearAlmacenMemoria();
  guardarBorradorNuevoProyecto({ titulo: '', repo: '', criterio: '', permisos: 'medio', base: 'HEAD' }, almacen);
  expect(almacen.mapa.has(CLAVE_BORRADOR_NUEVO_PROYECTO)).toBe(false);
  expect(leerBorradorNuevoProyecto(almacen)).toBeNull();

  guardarBorradorNuevoProyecto(
    {
      titulo: 'Borrador previo',
      repo: '/tmp/anterior',
      criterio: 'Pedido previo',
      permisos: 'estricto',
      pedidoOriginal: 'Pedido previo',
      especificacion: 'Especificación previa',
      autorizado: true,
    },
    almacen,
  );
  expect(almacen.mapa.has(CLAVE_BORRADOR_NUEVO_PROYECTO)).toBe(true);
  const leido = leerBorradorNuevoProyecto(almacen)!;
  expect(borradorTieneContenido(leido)).toBe(true);

  const mezclado = aplicarDatosInicialesSobreBorrador(leido, {
    repoInicial: '/tmp/plantilla',
    criterioInicial: 'Nuevo criterio desde otra pantalla',
  });
  expect(mezclado.titulo).toBe('Borrador previo');
  expect(mezclado.repo).toBe('/tmp/plantilla');
  expect(mezclado.criterio).toBe('Nuevo criterio desde otra pantalla');
  expect(mezclado.pedidoOriginal).toBe('');
  expect(mezclado.especificacion).toBe('');
  expect(mezclado.autorizado).toBe(false);

  limpiarBorradorNuevoProyecto(almacen);
  expect(leerBorradorNuevoProyecto(almacen)).toBeNull();
});

test('Nueva app usa su propia clave de borrador y conserva los borradores previos de Nuevo proyecto', () => {
  const almacen = crearAlmacenMemoria();
  expect(claveBorradorNuevaTarea(false)).toBe(CLAVE_BORRADOR_NUEVO_PROYECTO);
  expect(claveBorradorNuevaTarea(true)).toBe(CLAVE_BORRADOR_NUEVA_APP);

  guardarBorradorNuevoProyecto(
    { titulo: 'Proyecto viejo', repo: '/tmp/proyecto-viejo', criterio: 'Texto de proyecto', permisos: 'medio' },
    almacen,
  );
  expect(leerBorradorNuevoProyecto(almacen, CLAVE_BORRADOR_NUEVA_APP)).toBeNull();
  expect(leerBorradorNuevoProyecto(almacen)?.repo).toBe('/tmp/proyecto-viejo');

  guardarBorradorNuevoProyecto(
    { titulo: 'Mi App', repo: '', criterio: 'Una app de gastos', permisos: 'medio' },
    almacen,
    CLAVE_BORRADOR_NUEVA_APP,
  );
  expect(leerBorradorNuevoProyecto(almacen, CLAVE_BORRADOR_NUEVA_APP)?.titulo).toBe('Mi App');
  expect(leerBorradorNuevoProyecto(almacen)?.titulo).toBe('Proyecto viejo');

  limpiarBorradorNuevoProyecto(almacen, CLAVE_BORRADOR_NUEVA_APP);
  expect(leerBorradorNuevoProyecto(almacen, CLAVE_BORRADOR_NUEVA_APP)).toBeNull();
  expect(leerBorradorNuevoProyecto(almacen)?.titulo).toBe('Proyecto viejo');
});

test('formatea tiempo transcurrido y texto de carga según agente, etapa y reintento', () => {
  expect(formatearTiempoTranscurrido(0)).toBe('0:00');
  expect(formatearTiempoTranscurrido(5)).toBe('0:05');
  expect(formatearTiempoTranscurrido(42.9)).toBe('0:42');
  expect(formatearTiempoTranscurrido(65)).toBe('1:05');
  expect(formatearTiempoTranscurrido(-3)).toBe('0:00');
  expect(formatearTiempoTranscurrido(Number.NaN)).toBe('0:00');

  expect(nombreAgentePlan('codex')).toBe('Codex');
  expect(nombreAgentePlan('claude')).toBe('Claude Code');
  expect(nombreAgentePlan('agy')).toBe('Gravity');
  expect(nombreAgentePlan('antigravity')).toBe('Gravity');
  expect(nombreAgentePlan('ollama')).toBe('Ollama');
  expect(nombreAgentePlan('')).toBe('');

  expect(textoCargaPlanificacion({ etapa: 'revisando', agente: 'codex', segundos: 12 })).toEqual({
    mensaje: 'Revisando tu pedido con Codex…',
    tiempo: '0:12',
    etiquetaBarra: 'Revisando tu pedido con Codex…',
  });

  expect(textoCargaPlanificacion({ etapa: 'planificando', agente: 'codex', segundos: 42 })).toEqual({
    mensaje: 'Codex está armando las fases…',
    tiempo: '0:42',
    etiquetaBarra: 'Codex está armando las fases…',
  });

  expect(
    textoCargaPlanificacion({ etapa: 'planificando', agente: 'claude', reintentando: true, segundos: 75 }),
  ).toEqual({
    mensaje: 'Claude Code está armando las fases (reintentando)…',
    tiempo: '1:15',
    etiquetaBarra: 'Claude Code está armando las fases (reintentando)…',
  });

  expect(
    textoCargaPlanificacion({ etapa: 'revisando', agente: 'agy', reintentando: true, segundos: 8 }),
  ).toEqual({
    mensaje: 'Revisando tu pedido con Gravity (reintentando)…',
    tiempo: '0:08',
    etiquetaBarra: 'Revisando tu pedido con Gravity (reintentando)…',
  });

  expect(textoCargaPlanificacion({ etapa: 'planificando', agente: '', segundos: 0 })).toEqual({
    mensaje: 'El agente está armando las fases…',
    tiempo: '0:00',
    etiquetaBarra: 'El agente está armando las fases…',
  });

  expect(textoCargaPlanificacion({ etapa: 'redactando_skill', agente: 'codex', segundos: 9 })).toEqual({
    mensaje: 'Codex está redactando la skill…',
    tiempo: '0:09',
    etiquetaBarra: 'Codex está redactando la skill…',
  });
});

test('el borrador conserva stack editado y skills marcadas', () => {
  const serializado = serializarBorradorNuevoProyecto({
    titulo: 'CRM Ventas',
    repo: '/tmp/crm',
    criterio: 'CRM con pipeline de clientes',
    permisos: 'medio',
    tipoProyecto: 'crm',
    stackEditado: [{ capa: 'frontend', tecnologia: 'Svelte 5', motivo: 'Rápido' }],
    palabrasSkills: ['crm', 'clientes'],
    skillsMarcadas: ['crm-tablas'],
  });
  const recuperado = deserializarBorradorNuevoProyecto(serializado)!;
  expect(recuperado.tipoProyecto).toBe('crm');
  expect(recuperado.stackEditado).toEqual([{ capa: 'frontend', tecnologia: 'Svelte 5', motivo: 'Rápido' }]);
  expect(recuperado.palabrasSkills).toEqual(['crm', 'clientes']);
  expect(recuperado.skillsMarcadas).toEqual(['crm-tablas']);
});

test('Nueva app conserva la decisión sobre instalar dependencias al recuperar el borrador', () => {
  const borrador = serializarBorradorNuevoProyecto({ titulo: 'Mi app', permitirDependencias: false });
  expect(deserializarBorradorNuevoProyecto(borrador)?.permitirDependencias).toBe(false);
});

test('cada pantalla se limita a lo que permiten los datos y el plan', () => {
  const datos: Parameters<typeof pasoVisibleNuevaTarea>[1] = {
    crearProyecto: true, carpetaAutomatica: true, proyectoId: '', titulo: 'radar', repo: '', criterio: 'ver el wifi',
    estadoCarpeta: '', deteccion: 'lista', faltaPlan: 'Falta autorizar la planificación', planListo: false,
    planificando: false, creando: false, puedePlanificar: false, puedeCrear: false,
  };
  expect(pasoVisibleNuevaTarea(1, datos)).toBe(1);
  expect(pasoVisibleNuevaTarea(3, datos)).toBe(2);
  expect(pasoVisibleNuevaTarea(3, { ...datos, planListo: true })).toBe(3);
  expect(pasoVisibleNuevaTarea(2, { ...datos, titulo: '' })).toBe(1);
  expect(pieNuevaTarea(1, datos)).toEqual({ falta: '', etiqueta: 'Siguiente', deshabilitado: false });
  expect(pieNuevaTarea(1, { ...datos, titulo: '' })).toEqual({ falta: 'Falta el nombre', etiqueta: 'Siguiente', deshabilitado: true });
  expect(pieNuevaTarea(2, datos)).toEqual({ falta: 'Falta autorizar la planificación', etiqueta: 'Planificar', deshabilitado: true });
  expect(pieNuevaTarea(2, { ...datos, planListo: true })).toEqual({ falta: '', etiqueta: 'Ver fases', deshabilitado: false });
  expect(pieNuevaTarea(3, { ...datos, planListo: true, puedeCrear: true }).etiqueta).toBe('Crear proyecto');
});
