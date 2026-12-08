import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { construirSolicitud } from './crearModelo';
import {
  parsearHoraUtc, presentarVentanas, presentarVencimiento,
  validarHorarioFormulario, vencimientoLocalAUtc,
} from './horarioPresentacion';

describe('horas y días UTC', () => {
  test('admite los extremos sin convertir entradas incompletas a cero', () => {
    expect(parsearHoraUtc('00:00')).toBe(0);
    expect(parsearHoraUtc('23:59')).toBe(1439);
    for (const valor of ['', ' ', '08', '08:', ':30', '8:00', '24:00', '12:60', '12:00:00', 'xx:yy']) {
      expect(() => parsearHoraUtc(valor)).toThrow('horas válidas');
    }
  });

  test('acepta cruce de medianoche, todos los días y días ISO', () => {
    for (const dias of [[], [1, 7], [1, 2, 3, 4, 5, 6, 7]]) {
      expect(validarHorarioFormulario(true, '22:00', '02:00', dias, '').ventanas_utc)
        .toEqual([{ inicio: 1320, fin: 120, dias }]);
    }
    expect(() => validarHorarioFormulario(true, '08:00', '08:00', [], '')).toThrow('distinta');
    for (const dias of [[0], [8], [1.5], [NaN], [1, 1]]) {
      expect(() => validarHorarioFormulario(true, '08:00', '18:00', dias, '')).toThrow('días ISO');
    }
    expect(validarHorarioFormulario(false, '', '', [], '').ventanas_utc).toEqual([]);
  });
});

describe('presentación de datos persistidos sin mutarlos', () => {
  test('sin ventanas y múltiples ventanas con días de inicio', () => {
    expect(presentarVentanas(undefined)).toEqual(['Sin restricción horaria']);
    expect(presentarVentanas([])).toEqual(['Sin restricción horaria']);
    const ventanas = [
      { inicio: 0, fin: 1439, dias: [] },
      { inicio: 1320, fin: 120, dias: [1, 7] },
    ];
    const antes = structuredClone(ventanas);
    expect(presentarVentanas(ventanas)).toEqual([
      'Todos los días: 00:00–23:59 UTC',
      'lunes, domingo: 22:00–02:00 UTC (termina al día siguiente; corresponde al día de inicio)',
    ]);
    expect(ventanas).toEqual(antes);
  });

  test('datos inválidos no parecen horarios utilizables', () => {
    for (const ventana of [null, {}, { inicio: NaN, fin: 1, dias: [] },
      { inicio: 1, fin: 1, dias: [] }, { inicio: 0, fin: 1440, dias: [] },
      { inicio: 0, fin: 1, dias: [9] }, { inicio: 0, fin: 1, dias: null },
      { inicio: 0, fin: 1, dias: [1, 1] }]) {
      expect(presentarVentanas([ventana])[0]).toContain('inválida');
    }
    expect(presentarVentanas(null)[0]).toContain('inválido');
    expect(presentarVentanas([{ inicio: 0, fin: 1, dias: [] }, {}])).toHaveLength(2);
  });
});

describe('vencimiento local y UTC', () => {
  test('rechaza fechas inválidas, incompletas y normalizadas', () => {
    expect(vencimientoLocalAUtc('')).toBeUndefined();
    for (const valor of ['sin fecha', '2026-01-01', '2026-01-01T', '2026-02-30T12:00', '2026-01-01T24:00']) {
      expect(() => vencimientoLocalAUtc(valor)).toThrow('fecha y hora local');
    }
    for (const valor of ['', null, 'no', '2026-02-30T12:00:00Z', '2026-01-01T12:00']) {
      expect(presentarVencimiento(valor)).toBeNull();
    }
  });

  test('convierte la entrada local conservando su instante', () => {
    const local = '2026-05-20T13:45';
    const iso = vencimientoLocalAUtc(local)!;
    expect(new Date(iso).getTime()).toBe(new Date(local).getTime());
    expect(iso).toBe(new Date(2026, 4, 20, 13, 45).toISOString());
  });

  test('presenta el mismo instante con offsets explícitos, incluido vencimiento pasado', () => {
    const pasado = '2000-01-01T06:30:00+05:30';
    const equivalente = '1999-12-31T19:00:00-06:00';
    const esperado = new Intl.DateTimeFormat('es-CR', { dateStyle: 'long', timeStyle: 'long' })
      .format(new Date('2000-01-01T01:00:00Z'));
    expect(presentarVencimiento(pasado)).toEqual({ local: esperado, utc: '2000-01-01T01:00:00.000Z' });
    expect(presentarVencimiento(pasado)).toEqual(presentarVencimiento(equivalente));
    expect(pasado).toBe('2000-01-01T06:30:00+05:30');
  });
});

// Ejecuta las funciones reales del formulario con servicios aislados, sin montar Tauri ni lanzar trabajo.
const fuente = readFileSync(new URL('./CrearObjetivo.svelte', import.meta.url), 'utf8');
const funciones = fuente.slice(fuente.indexOf('  function construirSolicitud()'), fuente.indexOf('</script>'));
const ejecutable = new Bun.Transpiler({ loader: 'ts' }).transformSync(funciones);
const crearFormulario = new Function('construirEntrada', 'servicioObjetivos', 'datos', `
  let { habilitarVentana, horaInicio, horaFin, diasVentana, venceEn } = datos;
  const repoPath = '/repositorio';
  const crearObjetivoPorFases = (_prompt, _repo, solicitud) => servicioObjetivos.crear(solicitud);
  let error = null, vistaPrevia = null, validando = false, guardando = false;
  const modoAvanzadoJson = true, planJson = '[{"id":"t1","variantes":[]}]';
  const solicitudId = 'aislado', titulo = 'Borrador', cuentaCodex = '', cuentaClaude = '', cuentaAgy = '';
  const permisos = 'medio', modo = 'supervisado', intentosAgente = 3, intentosTotales = 6, estancamiento = 2;
  const maxInvocaciones = undefined, maxFasesPorCorrida = undefined, concurrenciaFases = 1, repartirCuentas = false;
  const roles = {}, manifiestoJson = '', agentePrimario = 'codex', incluirReemplazo = false;
  const manifiestoReemplazoJson = '', agenteReemplazo = 'antigravity', dependenciasTexto = '', archivosAceptacionTexto = '';
  const tareaId = 't1', criterio = '', revisionManual = false, cuentaFase = '';
  let cierres = 0;
  const alCrear = () => {}, alCerrar = () => { cierres++; };
  ${ejecutable}
  return { previsualizar, guardar, estado: () => ({
    error, cierres, validando, guardando, titulo, planJson,
    habilitarVentana, horaInicio, horaFin, diasVentana, venceEn
  }) };
`);

describe('rutas del formulario antes del servicio', () => {
  const datosValidos = { habilitarVentana: true, horaInicio: '22:00', horaFin: '02:00', diasVentana: [1], venceEn: '2026-05-20T13:45' };
  for (const ruta of ['previsualizar', 'guardar'] as const) {
    test(`${ruta}: rechaza errores horarios conservando el formulario y sin invocaciones`, async () => {
      for (const cambio of [{ horaInicio: '' }, { horaFin: '02:' }, { horaFin: '22:00' }, { diasVentana: [8] }, { venceEn: 'inválida' }]) {
        const datos = { ...datosValidos, ...cambio };
        let invocaciones = 0;
        const servicio = { previsualizar: async () => { invocaciones++; }, crear: async () => { invocaciones++; } };
        const formulario = crearFormulario(construirSolicitud, servicio, datos);
        const antes = formulario.estado();
        await formulario[ruta]({ prompt: 'Pedido revisado', fasesEditadas: [] });
        expect(invocaciones).toBe(0);
        expect(formulario.estado()).toEqual({ ...antes, error: expect.any(String) });
        expect(datos).toEqual({ ...datosValidos, ...cambio });
      }
    });

    test(`${ruta}: envía el horario validado y conserva los errores reales del servicio`, async () => {
      const solicitudes: any[] = [];
      const recibir = async (solicitud: unknown) => { solicitudes.push(solicitud); throw new Error('Mensaje real del motor'); };
      const formulario = crearFormulario(construirSolicitud, { previsualizar: recibir, crear: recibir }, datosValidos);
      await formulario[ruta]({ prompt: 'Pedido revisado', fasesEditadas: [] });
      expect(solicitudes).toHaveLength(1);
      expect(solicitudes[0].politica.ventanas_utc).toEqual([{ inicio: 1320, fin: 120, dias: [1] }]);
      expect(solicitudes[0].politica.vence_en).toBe(vencimientoLocalAUtc(datosValidos.venceEn));
      expect(formulario.estado().error).toBe('Mensaje real del motor');
      expect(formulario.estado().cierres).toBe(0);
    });
  }
});
