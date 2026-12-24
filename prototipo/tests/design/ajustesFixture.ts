// Ensayo de Ajustes con datos ficticios: ?seccion=ajustes&caso=normal|pendiente|error|sin-permiso|sin-modelo|atajo|carga|vacio
import { extras } from './hoyFixture';
const caso = new URLSearchParams(location.search).get('caso') ?? 'normal';
localStorage.setItem('quimera:atajo-global-error', caso === 'atajo' ? 'No se pudo registrar el atajo. HotKey already registered' : '');
Object.defineProperty(window, 'Notification', { value: Object.assign(function () {}, { permission: caso === 'sin-permiso' ? 'denied' : 'granted', requestPermission: async () => 'granted' }) });
let inicio = true;
const manana = Math.floor(Date.now() / 1000) + 90_000, luego = Math.floor(Date.now() / 1000) + 7_000;
const cuentas = caso === 'vacio' ? [] : [['codex', 'principal', 'Principal'], ['codex', 'trabajo', 'Trabajo con un nombre largo'], ['agy', 'principal', 'Principal'], ['agy', 'personal', 'Personal'], ['claude', 'principal', 'Principal']].map(([proveedor, id, nombre]) => ({ proveedor, id, nombre }));
const uso: Record<string, [number, number]> = { 'codex:principal': [caso === 'normal' ? 100 : 29, caso === 'normal' ? 100 : 62], 'codex:trabajo': [12, 36], 'agy:principal': [8, 19], 'agy:personal': [45, 94] };
const lectura = (p: string, c: string) => ({ proveedor: p, cuenta: c, recibidoEn: Date.now(), motivo: null, datos: uso[`${p}:${c}`] ? { planType: 'plus', primary: { usedPercent: uso[`${p}:${c}`][0], windowDurationMins: 300, resetsAt: luego }, secondary: { usedPercent: uso[`${p}:${c}`][1], windowDurationMins: 10080, resetsAt: manana } } : null,
  usoLocal: p === 'claude' ? { ultimasCincoHoras: 1_200_000, ultimosSieteDias: 9_600_000, modelosCincoHoras: [], modelosSieteDias: [] } : null });
const reglas = { version: 1, dia: 1, invocaciones: 37, reservado_centavos: 640, config: { recordar: true, diario: 200, escalera: { codex: ['modelo-chico', 'modelo-mediano', 'modelo-grande', 'modelo-muy-grande'], claude: ['chico', 'grande'] }, gasto: caso === 'vacio' ? undefined : { diario_centavos: 2000, invocacion_centavos: 150, estimacion_aceptada: true } } as Record<string, unknown>,
  cuentas: caso === 'espera' ? { k: { proveedor: 'codex', bloqueo: { hasta: manana, desde_ms: 1 }, pasos: {} } } : {} };
const cerebro: Record<string, (d: any) => unknown> = {
  cupos_estado: () => { if (caso === 'error') throw 'No se pudo abrir el archivo de reglas.'; return structuredClone(reglas); },
  cupos_guardar: d => { reglas.config = d.config; return structuredClone(reglas); },
  cupos_cuenta: d => ({ clave: d.proveedor === 'codex' ? 'k' : 'otra', estado: structuredClone(reglas), lectura: null }),
  cupos_consultar: d => ({ clave: 'k', estado: structuredClone(reglas), lectura: lectura(d.proveedor, d.cuenta) }),
  cupos_confirmar: () => { reglas.cuentas = {}; return structuredClone(reglas); },
};
const cuentasAgente: Record<string, any[]> = {
  codex: [['predeterminada', 'Principal', true], ['trabajo', 'Trabajo', false]].map(([id, nombre, p]) => ({ id, nombre, ruta: `/Users/ejemplo/.codex-${id}`, predeterminada: p, elegida: p, sesion_iniciada: true, estado_sesion: 'sesion_activa', detalle: '', correo: 'jared@ejemplo.com' })),
  claude: [{ id: 'predeterminada', nombre: 'Principal', ruta: '/Users/ejemplo/.claude', predeterminada: true, elegida: true, sesion_iniciada: caso !== 'normal', estado_sesion: caso === 'normal' ? 'sin_sesion' : 'sesion_activa', detalle: '' }, { id: 'personal', nombre: 'Personal', ruta: '/Users/ejemplo/.claude-personal', predeterminada: false, elegida: false, sesion_iniciada: false, estado_sesion: 'sin_sesion', detalle: '' }],
  agy: [{ id: 'predeterminada', nombre: 'Principal', ruta: '/Users/ejemplo/.agy', predeterminada: true, elegida: true, sesion_iniciada: false, estado_sesion: 'no_comprobable', detalle: 'No se puede comprobar' }],
};
let llavesApi: any[] = caso === 'vacio' ? [] : [{ proveedor: 'anthropic', ultimos: 'a1b2', estado: 'valida', modo: 'automatico' }, { proveedor: 'deepseek', ultimos: '99zz', estado: caso === 'normal' ? 'invalida' : 'sin_probar', modo: 'api_key' }];
let fases = 3, conCodigo = 0;
Object.assign(extras, {
  cuentas_agente_listar: (d: any) => { if (caso === 'error') throw 'x'; return structuredClone(cuentasAgente[d.proveedor]); },
  cuentas_agente_estado: (d: any) => cuentasAgente[d.proveedor].find(c => c.id === d.id),
  cuentas_agente_crear: (d: any) => ({ ...cuentasAgente.claude[1], id: 'nueva', nombre: d.nombre }),
  cuentas_agente_elegir: () => null,
  agentes_registro: () => ['codex', 'claude', 'agy', 'gemini', 'ollama'].map(id => ({ id, nombre: id, instalado: id !== 'gemini' || caso !== 'normal', estado_sesion: 'sesion_activa' })),
  telefono_estado: () => { if (caso === 'error') throw 'No se pudo abrir la puerta del iPhone.'; const s = conCodigo ? Math.max(0, Math.round((conCodigo - Date.now()) / 1000)) : null;
    return { direccion: caso === 'sin-sesion' ? null : '100.0.0.1', abierta: true, error: null, segundos_codigo: s, solicitud: caso === 'pendiente' ? { id: 's', nombre: 'iPhone de Jared', comprobacion: '4821' } : null,
      telefonos: caso === 'vacio' ? [] : [{ id: 'i1', nombre: 'iPhone de Jared', vinculado_en: 1798000000, visto_en: Date.now() / 1000 - 20 }] }; },
  telefono_codigo: () => { conCodigo = Date.now() + 120_000; return 'quimera://vincular?c=ENSAYO123'; }, telefono_olvidar_codigo: () => { conCodigo = 0; }, telefono_responder: () => null, telefono_quitar: () => null,
  ajuste_rtk: () => ({ activo: true, disponible: true }), guardar_ajuste_rtk: (d: any) => ({ activo: d.activo, disponible: true }),
  llavero_antigravity: () => ({ activo: false, fijado_por_entorno: false }), guardar_llavero_antigravity: (d: any) => ({ activo: d.activo, fijado_por_entorno: false }),
  api_keys_listar: () => { if (caso === 'error') throw 'El llavero no respondió.'; return llavesApi; },
  api_key_probar: (d: any) => ({ fila: { ...llavesApi.find(f => f.proveedor === d.proveedor), estado: 'valida' } }),
  api_key_modo: (d: any) => ({ ...llavesApi.find(f => f.proveedor === d.proveedor), modo: d.modo }),
  concurrencia_fases_global: () => { if (caso === 'error') throw 'x'; return fases; }, guardar_concurrencia_fases_global: (d: any) => { fases = d.maximo; },
  ajuste_chat_nuevo: () => true, guardar_ajuste_chat_nuevo: () => null,
  escritorio_edicion: () => null,
  cuotas_cuentas: () => { if (caso === 'error') throw 'x'; return cuentas; },
  cuota_cuenta: (d: any) => lectura(d.proveedor, d.cuenta),
  cerebro: (d: any) => cerebro[d.accion]?.(d.datos),
  listar_consumo: () => ({ filas: [] }),
  'plugin:autostart|is_enabled': () => { if (caso === 'error') throw 'sin permiso'; return inicio; },
  'plugin:autostart|enable': () => { inicio = true; }, 'plugin:autostart|disable': () => { inicio = false; },
  'plugin:notification|is_permission_granted': () => caso !== 'sin-permiso',
  'plugin:notification|request_permission': () => 'granted',
  'plugin:global-shortcut|register': () => null, 'plugin:global-shortcut|unregister': () => null,
  voz_estado: (d?: Record<string, unknown>) => { if (caso === 'error') throw 'sin motor'; return { activo: d?.modelo, instalado: caso !== 'sin-modelo', bytes: 0 }; },
});
