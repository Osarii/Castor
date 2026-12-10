import { expect, test } from 'bun:test';

const fuente = await Bun.file(new URL('./VistaChat.svelte', import.meta.url)).text();
const transpilar = new Bun.Transpiler({ loader: 'ts' });
const envio = fuente.slice(fuente.indexOf('  async function manejarEnvioMensaje'), fuente.indexOf('  async function manejarEnviarPlan'));
const cancelacion = fuente.slice(fuente.indexOf('  async function manejarConfirmarAccion'), fuente.indexOf('  function manejarDescartarAccion'));

test('los errores de validación, rechazo tardío y cancelación permanecen en la tarea capturada', async () => {
  const mensajes: { rol: string; texto: string; objetivoId?: string }[] = [];
  const nav = { tarea: 'A' };
  const validacion = { ok: false, mensaje: 'Falta alcance', contexto: {} };
  let rechazar!: (error: Error) => void;
  const deps = {
    proyecto: { id: 'proyecto' }, nav, validacionBase: validacion, validacionConstruir: validacion,
    esMensajeControl: () => true, conversacion: {},
    agregarMensajeChat: (_: string, m: typeof mensajes[number]) => mensajes.push(m),
    servicioChatQuimera: { enviar: () => new Promise((_, reject) => { rechazar = reject; }) },
    servicioObjetivos: { cancelar: async () => { throw Error('Sin conexión'); } },
    actualizarMensajeChat: () => {},
  };
  const handlers = new Function(...Object.keys(deps), transpilar.transformSync(`let enviando = false, editandoContexto = false;
    ${envio}
${cancelacion}
return { enviar: manejarEnvioMensaje, cancelar: manejarConfirmarAccion };`))(...Object.values(deps));
  expect(await handlers.enviar('estado')).toBe(false);
  validacion.ok = true;
  const pendiente = handlers.enviar('estado');
  nav.tarea = 'B';
  rechazar(Error('Rechazo local'));
  expect(await pendiente).toBe(false);
  await handlers.cancelar('mensaje', 'A', 'cancelar');
  const filtro = fuente.match(/\.filter\(\(m\) => (m\.objetivoId[^\n]+?)\) :/)![1];
  const visibles = new Function('m', 'nav', `return ${filtro}`);
  const recibidos = mensajes.filter(m => visibles(m, { tarea: 'A' }));
  expect(recibidos.filter(m => m.rol === 'sistema').map(m => m.texto)).toEqual([
    'Falta alcance', 'No se pudo completar la consulta: Rechazo local', 'No se pudo cancelar el objetivo. Sin conexión',
  ]);
  expect(mensajes.every(m => m.objetivoId === 'A')).toBe(true);
});

test('la confirmación de un aviso previo de Chat reanuda el objetivo y actualiza el estado', async () => {
  const acciones: unknown[][] = [];
  const deps = {
    proyecto: { id: 'proyecto' },
    servicioObjetivos: { continuar: async (...args: unknown[]) => { acciones.push(['continuar', ...args]); } },
    cargarTareas: async (forzar: boolean) => { acciones.push(['cargar', forzar]); },
    actualizarMensajeChat: () => {},
    agregarMensajeChat: () => {},
  };
  const confirmar = new Function(...Object.keys(deps),
    transpilar.transformSync(`${cancelacion}
return manejarConfirmarAccion;`))(...Object.values(deps));
  await confirmar('mensaje', 'objetivo', 'continuar');
  expect(acciones).toEqual([['continuar', 'objetivo', true], ['cargar', true]]);
});
