import { beforeEach, describe, expect, test } from 'bun:test';
import { reiniciarAvisosEjemplo, reiniciarTrabajosEjemplo } from '$lib/servicios/ejemplo';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  atenderAviso,
  avisos,
  avisosPendientes,
  cargarAvisos,
  cerrarBannerAviso,
  conteoAvisosPendientes,
  resolverAvisoActual,
  simularAvisoNuevo,
} = await import('./avisos.svelte');

describe('estado de avisos «Necesitan tu decisión»', () => {
  beforeEach(() => {
    reiniciarTrabajosEjemplo();
    reiniciarAvisosEjemplo();
    avisos.lista = [];
    avisos.cargado = false;
    avisos.bannerActivo = null;
    avisos.error = null;
  });

  test('cargarAvisos trae los 3 casos simulados con máximo 2 acciones cada uno', async () => {
    await cargarAvisos();
    expect(avisos.cargado).toBe(true);
    expect(avisos.lista.length).toBe(3);
    expect(conteoAvisosPendientes()).toBe(3);
    expect(avisos.lista.some((a) => a.titulo.includes('3 reparaciones'))).toBe(true);
    expect(avisos.lista.some((a) => a.titulo.includes('aprobó la propuesta'))).toBe(true);
    expect(avisos.lista.some((a) => a.titulo.includes('respuesta del empresario'))).toBe(true);
    for (const a of avisos.lista) {
      expect(a.acciones.length).toBeLessThanOrEqual(2);
      expect(a.acciones.length).toBeGreaterThanOrEqual(1);
    }
  });

  test('resolverAvisoActual marca el aviso como resuelto y baja el contador', async () => {
    await cargarAvisos();
    const res = await resolverAvisoActual('aviso-reparaciones-ferreteria', 'revisar');
    expect(res?.resuelto).toBe(true);
    expect(res?.resolucion).toContain('revisión directa');
    expect(conteoAvisosPendientes()).toBe(2);
    expect(avisosPendientes().some((a) => a.id === 'aviso-reparaciones-ferreteria')).toBe(false);
  });

  test('simularAvisoNuevo agrega un aviso al inicio y abre el banner interno', async () => {
    await cargarAvisos();
    const nuevo = simularAvisoNuevo();
    expect(avisos.bannerActivo?.id).toBe(nuevo.id);
    expect(conteoAvisosPendientes()).toBe(4);

    cerrarBannerAviso();
    expect(avisos.bannerActivo).toBeNull();

    const resuelto = await atenderAviso(nuevo.id, 'reintentar');
    expect(resuelto?.resuelto).toBe(true);
    expect(conteoAvisosPendientes()).toBe(3);
  });
});
