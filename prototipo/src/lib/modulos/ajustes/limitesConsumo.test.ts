import { describe, expect, test } from 'bun:test';
import { consultarLimitesConfirmados, presentarVentana, type ConsultaLimites, type LimitesCodex } from './limitesConsumo';

const ahora = Date.UTC(2026, 10, 29, 12);
const estadoInicial = (): ConsultaLimites => ({ cargando: false, error: '', lectura: null });

describe('ventanas de suscripción', () => {
  test.each([0, 100, 37.5])('conserva %s usado y calcula su restante', (usado) => {
    const vista = presentarVentana({ usedPercent: usado }, ahora);
    expect(vista.usado).toBe(usado);
    expect(vista.restante).toBe(100 - usado);
  });

  test.each([undefined, null, -1, 101, NaN, Infinity, -Infinity])('no fabrica saldo con %s', (usado) => {
    const vista = presentarVentana({ usedPercent: usado }, ahora);
    expect(vista.usado).toBeNull();
    expect(vista.restante).toBeNull();
  });

  test('ventana y duración ausentes no inventan sesión ni semana', () => {
    expect(presentarVentana(null, ahora).restante).toBeNull();
    expect(presentarVentana(undefined, ahora).duracion).toBe('Sin dato');
    expect(presentarVentana({ windowDurationMins: 300 }, ahora).duracion).toBe('300 min');
    expect(presentarVentana({ windowDurationMins: 10080 }, ahora).duracion).toBe('10.080 min');
    for (const duracion of [null, 0, -1, NaN, Infinity]) {
      expect(presentarVentana({ windowDurationMins: duracion }, ahora).duracion).toBe('Sin dato');
    }
  });

  test('convierte segundos a fecha local sin tratarlos como milisegundos', () => {
    const segundos = ahora / 1000 + 3600;
    const vista = presentarVentana({ resetsAt: segundos }, ahora);
    expect(vista.reinicio).toBe(new Date(segundos * 1000).toLocaleString('es'));
    expect(vista.reinicio).not.toBe(new Date(segundos).toLocaleString('es'));
    expect(vista.reinicioPasado).toBe(false);
  });

  test('un reinicio pasado o justo ahora no modifica el saldo', () => {
    for (const segundos of [ahora / 1000 - 1, ahora / 1000, 0]) {
      const vista = presentarVentana({ usedPercent: 100, resetsAt: segundos }, ahora);
      expect(vista.reinicioPasado).toBe(true);
      expect(vista.restante).toBe(0);
    }
  });

  test.each([undefined, null, NaN, Infinity, -1, 8.64e12 + 1, Number.MAX_VALUE])('rechaza fecha ausente o inválida: %s', (segundos) => {
    const vista = presentarVentana({ resetsAt: segundos }, ahora);
    expect(vista.reinicio).toBe('Sin dato');
    expect(vista.reinicioPasado).toBe(false);
  });
});

describe('consulta explícita con dobles aislados', () => {
  test('cancelar conserva la lectura y el error, sin invocar ni tomar hora', async () => {
    const estado = estadoInicial();
    estado.lectura = { datos: { planType: 'plan informado' }, consultadoEn: ahora };
    estado.error = 'Fallo anterior';
    const anterior = estado.lectura;
    let invocaciones = 0;
    let relojes = 0;
    await consultarLimitesConfirmados(estado, (mensaje) => {
      expect(mensaje).toContain('abrirá el CLI');
      expect(mensaje).toContain('proveedor OpenAI');
      return false;
    }, async () => { invocaciones++; return {}; }, () => { relojes++; return ahora; });
    expect(invocaciones).toBe(0);
    expect(relojes).toBe(0);
    expect(estado.lectura).toBe(anterior);
    expect(estado.error).toBe('Fallo anterior');
    expect(estado.cargando).toBe(false);
  });

  test('doble clic consulta una sola vez y captura la hora al recibir éxito', async () => {
    const estado = estadoInicial();
    let resolver!: (datos: LimitesCodex) => void;
    const pendiente = new Promise<LimitesCodex>((res) => { resolver = res; });
    let invocaciones = 0;
    let confirmaciones = 0;
    let hora = ahora;
    const confirmar = () => { confirmaciones++; return true; };
    const invocar = () => { invocaciones++; return pendiente; };
    const primera = consultarLimitesConfirmados(estado, confirmar, invocar, () => hora);
    expect(estado.cargando).toBe(true);
    expect(estado.lectura).toBeNull();
    await consultarLimitesConfirmados(estado, confirmar, invocar);
    expect(invocaciones).toBe(1);
    expect(confirmaciones).toBe(1);
    hora += 5000;
    resolver({ primary: { usedPercent: 0 } });
    await primera;
    expect(estado.cargando).toBe(false);
    expect(estado.lectura?.consultadoEn).toBe(hora);
    expect(estado.lectura?.datos.primary?.usedPercent).toBe(0);
  });

  test('el error conserva la lectura anterior sin cambiar su hora y permite reintentar', async () => {
    const estado = estadoInicial();
    await consultarLimitesConfirmados(estado, () => true, async () => ({ primary: { usedPercent: 20 } }), () => ahora);
    const anterior = estado.lectura;
    let relojes = 0;
    await consultarLimitesConfirmados(estado, () => true, async () => { throw new Error('sin conexión'); }, () => { relojes++; return ahora + 5000; });
    expect(estado.lectura).toBe(anterior);
    expect(estado.lectura?.consultadoEn).toBe(ahora);
    expect(estado.error).toContain('sin conexión');
    expect(relojes).toBe(0);
    expect(estado.cargando).toBe(false);
    await consultarLimitesConfirmados(estado, () => true, async () => ({}), () => ahora + 10000);
    expect(estado.error).toBe('');
    expect(estado.lectura?.consultadoEn).toBe(ahora + 10000);
  });

  test('un primer fallo no crea una lectura', async () => {
    const estado = estadoInicial();
    await consultarLimitesConfirmados(estado, () => true, async () => { throw 'CLI no disponible'; });
    expect(estado.lectura).toBeNull();
    expect(estado.error).toContain('CLI no disponible');
    expect(estado.cargando).toBe(false);
  });
});
