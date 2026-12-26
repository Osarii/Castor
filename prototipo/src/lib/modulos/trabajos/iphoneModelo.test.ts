import { expect, test } from 'bun:test';
import { crearServicioIphone, type EstadoIphone } from '$lib/servicios/iphone';
import { pasoIphone, tiempoRestante, ultimaVez } from './iphoneModelo';

const base: EstadoIphone = { direccion: '100.64.0.1', abierta: true, error: null, segundos_codigo: null, solicitud: null, telefonos: [], acceso_github: true };
const telefono = { id: 't', nombre: 'iPhone', vinculado_en: 0, visto_en: 0 };

test('muestra un solo paso y la aprobación tiene prioridad', () => {
  expect(pasoIphone(base, false)).toBe('inicio');
  expect(pasoIphone({ ...base, direccion: null }, false)).toBe('sin_tailscale');
  expect(pasoIphone({ ...base, segundos_codigo: 90 }, true)).toBe('codigo');
  // Un código vencido, o creado en otra ventana, no deja un QR muerto en pantalla.
  expect(pasoIphone(base, true)).toBe('inicio');
  expect(pasoIphone({ ...base, segundos_codigo: 90 }, false)).toBe('inicio');
  expect(pasoIphone({ ...base, telefonos: [telefono] }, false)).toBe('vinculado');
  expect(pasoIphone({ ...base, direccion: null, solicitud: { id: 's', nombre: 'x', comprobacion: '0042' } }, false)).toBe('aprobar');
});

test('los tiempos se leen en minutos, horas o fecha', () => {
  expect(tiempoRestante(179.6)).toBe('2:59');
  expect(tiempoRestante(-3)).toBe('0:00');
  expect(ultimaVez(1000, 1030)).toBe('Conectado ahora');
  expect(ultimaVez(1000, 1000 + 600)).toBe('Visto hace 10 min');
  expect(ultimaVez(1000, 1000 + 7300)).toBe('Visto hace 2 h');
});

test('el servicio llama solo a los comandos del teléfono', async () => {
  const llamadas: unknown[] = [];
  const s = crearServicioIphone((async (...a: unknown[]) => { llamadas.push(a); }) as never);
  await s.estado(); await s.codigo(); await s.olvidarCodigo(); await s.responder('a', true); await s.quitar('b'); await s.accesoGithub(false);
  expect(llamadas).toEqual([['telefono_estado'], ['telefono_codigo'], ['telefono_olvidar_codigo'],
    ['telefono_responder', { id: 'a', aprobar: true }], ['telefono_quitar', { id: 'b' }],
    ['telefono_acceso_github', { activo: false }]]);
});
