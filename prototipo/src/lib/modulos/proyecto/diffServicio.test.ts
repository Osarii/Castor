import { expect, spyOn, test } from 'bun:test';
import { crearLectorDiff, leerCambiosCorrida } from './diffServicio';
import { paginaDiff } from './diffModelo';
import * as objetivos from '../../servicios/objetivos';

function trabajador() {
  const mensajes: Array<{ id: number; patch: string; limite: number }> = [];
  let terminaciones = 0;
  const worker = {
    onmessage: null as Worker['onmessage'], onerror: null as Worker['onerror'],
    postMessage: (datos: typeof mensajes[number]) => { mensajes.push(datos); },
    terminate: () => { terminaciones++; },
  };
  return { worker, mensajes, terminaciones: () => terminaciones,
    responder: (indice: number) => {
      const mensaje = mensajes[indice];
      worker.onmessage?.call(worker as unknown as Worker, { data: { id: mensaje.id, ...paginaDiff(mensaje.patch, mensaje.limite) } } as MessageEvent);
    } };
}

test('worker diferido, compartido y respuestas fuera de orden sin cruzar archivos', async () => {
  const t = trabajador();
  let creaciones = 0;
  const lector = crearLectorDiff(() => { creaciones++; return t.worker as unknown as Worker; });
  expect(creaciones).toBe(0);
  const primera = lector.leer('@@ -1 +1 @@\n+uno', 1);
  const segunda = lector.leer('@@ -2 +2 @@\n+dos', 200);
  expect(creaciones).toBe(1);
  t.responder(1); t.responder(0);
  expect(await primera).toEqual(paginaDiff('@@ -1 +1 @@\n+uno', 1));
  expect(await segunda).toEqual(paginaDiff('@@ -2 +2 @@\n+dos', 200));
  lector.cerrar();
  expect(t.terminaciones()).toBe(1);
  await expect(lector.leer('', 200)).rejects.toThrow('se cerró');
});

test('cerrar o fallar rechaza las lecturas pendientes y libera el worker', async () => {
  for (const fallo of [false, true]) {
    const t = trabajador();
    const lector = crearLectorDiff(() => t.worker as unknown as Worker);
    const lectura = lector.leer('+a', 200);
    if (fallo) t.worker.onerror?.call(t.worker as unknown as Worker, {} as ErrorEvent);
    else lector.cerrar();
    await expect(lectura).rejects.toThrow(fallo ? 'No se pudo analizar' : 'se cerró');
    expect(t.terminaciones()).toBe(1);
    lector.cerrar();
  }
});

test('el worker real analiza y pagina el parche fuera del hilo de la prueba', async () => {
  const lector = crearLectorDiff();
  const patch = `@@ -1 +1 @@\n${'+línea\n'.repeat(500)}`;
  try {
    expect(await lector.leer(patch, 200)).toEqual(paginaDiff(patch, 200));
    expect(await lector.leer(patch, 400)).toEqual(paginaDiff(patch, 400));
  } finally { lector.cerrar(); }
});

test('lectura de corrida: evidencia antigua, archivo ausente y errores recuperables', async () => {
  const leer = spyOn(objetivos, 'leerFase');
  try {
    leer.mockResolvedValue({ evidence: { file_diffs: undefined } } as objetivos.VistaEvidenciaFase);
    expect(await leerCambiosCorrida('run', 'proyecto')).toEqual({ archivos: [], sinEvidencia: false });
    expect(leer).toHaveBeenCalledWith('run', 'proyecto');
    leer.mockRejectedValue(new Error('No such file (os error 2)'));
    expect(await leerCambiosCorrida('run', 'proyecto')).toEqual({ archivos: [], sinEvidencia: true });
    leer.mockRejectedValue(new Error('Permiso denegado'));
    await expect(leerCambiosCorrida('run', 'proyecto')).rejects.toThrow('Permiso denegado');
  } finally { leer.mockRestore(); }
});
