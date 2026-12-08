import { expect, test } from 'bun:test';
import { aplicarAcciones } from './orbe';

test('aplica en orden sin pedir geometría, animación, visibilidad ni foco', async () => {
  const eventos: string[] = [];
  expect(await aplicarAcciones(['Abrir proyectos', 'Tema claro'], () => true,
    a => { eventos.push(`aplica ${a}`); },
    (a, i) => { eventos.push(`${i + 1}/2 ${a}`); })).toBe(true);
  expect(eventos).toEqual(['1/2 Abrir proyectos', 'aplica Abrir proyectos', '2/2 Tema claro', 'aplica Tema claro']);
});

test('cancelación explícita antes de aplicar y entre acciones conserva lo aplicado', async () => {
  const aplicadas: number[] = [];
  let vigente = true;
  expect(await aplicarAcciones([1, 2], () => vigente, a => { aplicadas.push(a); }, () => { vigente = false; })).toBe(false);
  expect(aplicadas).toEqual([]);
  vigente = true;
  expect(await aplicarAcciones([1, 2], () => vigente, a => { aplicadas.push(a); vigente = false; }, () => {})).toBe(false);
  expect(aplicadas).toEqual([1]);
});

test('un error real de destino detiene las acciones restantes', async () => {
  const aplicadas: number[] = [];
  await expect(aplicarAcciones([1, 2, 3], () => true, a => {
    if (a === 2) throw Error('Destino cerrado');
    aplicadas.push(a);
  }, () => {})).rejects.toThrow('Destino cerrado');
  expect(aplicadas).toEqual([1]);
});

const chat = await Bun.file(new URL('./Asistente.svelte', import.meta.url)).text();

test('ni foco ni visibilidad cancelan; solo cerrar desmonta y cancela la consulta', async () => {
  expect(chat).not.toMatch(/addEventListener\(|acomp[aá]nar|caminarAplicar|document\.hasFocus\(\).*turno/);
  expect(chat).toContain('vigente = false; cancelar();');
  const rust = await Bun.file(new URL('../../../../src-tauri/src/lib.rs', import.meta.url)).text();
  expect(rust).not.toContain('WindowEvent::Focused(false)');
});

test('el ciclo real distingue propuesta, aplicación, escritura y errores', () => {
  const expresion = chat.match(/const estado: Estado = \$derived\(([^\n]+)\);/)![1];
  const evaluar = new Function('error', 'comprobando', 'ocupado', 'aplicando', 'editando', 'mensaje', 'respuesta', 'aplicada', 'validandoSesion = false', `return ${expresion}`);
  expect(evaluar('', false, false, false, false, '', null, false)).toBe('reposo');
  expect(evaluar('', false, false, false, true, 'hola', null, false)).toBe('leyendo');
  expect(evaluar('', true, false, false, false, '', null, false)).toBe('comprobando');
  expect(evaluar('', false, true, false, false, '', null, false)).toBe('pensando');
  expect(evaluar('', false, true, false, false, '', null, false, true)).toBe('comprobando');
  expect(evaluar('', false, false, false, false, '', { acciones: [1] }, false)).toBe('esperando');
  expect(evaluar('', false, false, true, false, '', { acciones: [1] }, false)).toBe('ejecutando');
  expect(evaluar('', false, false, false, false, '', { acciones: [1] }, true)).toBe('listo');
  expect(evaluar('', false, false, false, false, '', { acciones: [] }, false)).toBe('listo');
  expect(evaluar('Sin sesión', false, false, false, false, '', null, false)).toBe('error');
  const texto = chat.match(/const etiqueta = \$derived\(([^\n]+)\);/)![1];
  const etiqueta = new Function('estado', 'respuesta', 'aplicada', 'accionActual', `const error = '', ocupado = false, aplicando = estado === 'ejecutando'; return ${texto}`);
  expect(etiqueta('leyendo', { acciones: [1] }, false, '')).toBe('Leyendo tu mensaje');
  expect(etiqueta('esperando', { acciones: [1] }, false, '')).toBe('Revisa la propuesta');
  expect(etiqueta('ejecutando', { acciones: [1] }, false, '1/1 · Abrir proyecto: Uno')).toBe('1/1 · Abrir proyecto: Uno');
  expect(etiqueta('listo', { acciones: [] }, false, '')).toBe('Respuesta lista');
  expect(etiqueta('listo', { acciones: [1] }, true, '')).toBe('Acciones aplicadas');
});
