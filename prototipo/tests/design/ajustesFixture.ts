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
Object.assign(extras, {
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
