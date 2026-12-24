// Ensayo de Ajustes con datos ficticios: ?seccion=ajustes&caso=normal|pendiente|error|sin-permiso|sin-modelo|atajo|carga|vacio
import { extras } from './hoyFixture';
const caso = new URLSearchParams(location.search).get('caso') ?? 'normal';
localStorage.setItem('quimera:atajo-global-error', caso === 'atajo' ? 'No se pudo registrar el atajo. HotKey already registered' : '');
Object.defineProperty(window, 'Notification', { value: Object.assign(function () {}, { permission: caso === 'sin-permiso' ? 'denied' : 'granted', requestPermission: async () => 'granted' }) });
let inicio = true;
Object.assign(extras, {
  'plugin:autostart|is_enabled': () => { if (caso === 'error') throw 'sin permiso'; return inicio; },
  'plugin:autostart|enable': () => { inicio = true; }, 'plugin:autostart|disable': () => { inicio = false; },
  'plugin:notification|is_permission_granted': () => caso !== 'sin-permiso',
  'plugin:notification|request_permission': () => 'granted',
  'plugin:global-shortcut|register': () => null, 'plugin:global-shortcut|unregister': () => null,
  voz_estado: (d?: Record<string, unknown>) => { if (caso === 'error') throw 'sin motor'; return { activo: d?.modelo, instalado: caso !== 'sin-modelo', bytes: 0 }; },
});
