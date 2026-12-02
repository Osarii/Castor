import { beforeEach, describe, expect, test } from 'bun:test';
import type { SupabaseClient } from '@supabase/supabase-js';
import {
  avisosQueRequierenPersona,
  idsAvisosObsoletos,
  reiniciarAvisosRemotos,
  sincronizarAvisosRemotos,
} from './avisosRemotos';
import type { ObjetivoPersistente, TareaObjetivo } from './objetivos';

test('solo estados que necesitan decisión; texto genérico e identificador estable', () => {
  const tarea = (estado: TareaObjetivo['estado']) => ({
    id: 'fase-privada', criterio: '', estado, intentos: 2, intentos_agente: 2,
    intentos_totales: 2, mision: 'm1', depende_de: [], revision_manual: false,
    archivos_aceptacion: [], agentes: [], motivo: 'secreto: /ruta/local/codigo.ts',
  });
  const objetivo = (estado: ObjetivoPersistente['estado'], tareas: TareaObjetivo[]) => ({
    id: 'objetivo-privado', titulo: 'Cliente privado', estado, tareas,
  }) as ObjetivoPersistente;
  const filas = avisosQueRequierenPersona([
    objetivo('en_curso', [tarea('en_curso')]),
    objetivo('esperando_operador', [tarea('esperando_aprobacion')]),
    objetivo('bloqueado', []),
    objetivo('en_curso', [tarea('fallida')]),
  ], 'fde-1');
  expect(filas.map((f) => f.detalle)).toEqual([
    'Una fase espera tu aprobación.',
    'Un objetivo espera tu decisión.',
    'Una fase falló o quedó bloqueada. Revisa cómo continuar.',
  ]);
  expect(avisosQueRequierenPersona([objetivo('bloqueado', [])], 'fde-1')).toEqual([filas[1]]);
  expect(filas.every((f) => f.destinatario_id === 'fde-1' && f.trabajo_id === null && !f.resuelto)).toBe(true);
  expect(JSON.stringify(filas.map(({ titulo, detalle }) => ({ titulo, detalle })))).not.toMatch(/secreto|ruta|codigo|Cliente/);
});

test('cierra solo avisos obsoletos de objetivos conocidos por este escritorio', () => {
  const objetivos = [{ id: 'local', titulo: '', estado: 'verificado', tareas: [] } as unknown as ObjetivoPersistente];
  const avisos = [
    { id: 'fase-vieja', clave_origen: 'fase:local:tarea:esperando_aprobacion:m1:1' },
    { id: 'objetivo-viejo', clave_origen: 'objetivo:local:bloqueado' },
    { id: 'otra-computadora', clave_origen: 'fase:ajeno:tarea:fallida:m1:1' },
    { id: 'prefijo-parecido', clave_origen: 'fase:local-extra:tarea:fallida:m1:1' },
    { id: 'sin-clave', clave_origen: null },
  ];
  expect(idsAvisosObsoletos(objetivos, [], avisos)).toEqual(['fase-vieja', 'objetivo-viejo']);
  expect(idsAvisosObsoletos([], [], avisos)).toEqual([]);
});

test('conserva el aviso de una fase que todavía requiere decisión', () => {
  const objetivos = [{ id: 'local', titulo: '', estado: 'en_curso', tareas: [{
    id: 'fase', estado: 'esperando_aprobacion', mision: 'm1', intentos: 1,
  }] } as unknown as ObjetivoPersistente];
  const vigentes = avisosQueRequierenPersona(objetivos, 'fde-1');
  expect(idsAvisosObsoletos(objetivos, vigentes, [
    { id: 'vigente', clave_origen: vigentes[0].clave_origen },
    { id: 'anterior', clave_origen: 'fase:local:fase:esperando_aprobacion:m0:0' },
  ])).toEqual(['anterior']);
});

describe('sincronizarAvisosRemotos', () => {
  beforeEach(() => reiniciarAvisosRemotos());

  function crearClienteFalso(opciones: {
    remotos?: { id: string; clave_origen: string | null }[];
    fallarUpsertUnaVez?: boolean;
    esperaUpsert?: () => Promise<void>;
  } = {}) {
    const registro = {
      sesiones: 0,
      upserts: [] as unknown[][],
      selects: 0,
      updates: [] as string[][],
      enVuelo: 0,
      maxEnVuelo: 0,
    };
    let falloPendiente = Boolean(opciones.fallarUpsertUnaVez);
    const cliente = {
      auth: {
        async getSession() {
          registro.sesiones++;
          return { data: { session: { user: { id: 'fde-1' } } } };
        },
      },
      from() {
        return {
          async upsert(filas: unknown[]) {
            registro.enVuelo++;
            registro.maxEnVuelo = Math.max(registro.maxEnVuelo, registro.enVuelo);
            try {
              if (opciones.esperaUpsert) await opciones.esperaUpsert();
              if (falloPendiente) {
                falloPendiente = false;
                return { error: new Error('fallo de red') };
              }
              registro.upserts.push(filas);
              return { error: null };
            } finally {
              registro.enVuelo--;
            }
          },
          select() {
            const cadena = {
              eq: () => cadena,
              is: () => cadena,
              order: () => cadena,
              async range() {
                registro.selects++;
                return { data: opciones.remotos ?? [], error: null };
              },
            };
            return cadena;
          },
          update() {
            const cadena = {
              eq: () => cadena,
              is: () => cadena,
              async in(_col: string, ids: string[]) {
                registro.updates.push(ids);
                return { error: null };
              },
            };
            return cadena;
          },
        };
      },
    } as unknown as SupabaseClient;
    return { cliente, registro };
  }

  const obj = (id: string, tareas: Partial<TareaObjetivo>[], estado: ObjetivoPersistente['estado'] = 'en_curso') =>
    ({ id, titulo: '', estado, tareas: tareas.map((t) => ({ id: 'f1', estado: 'en_curso', intentos: 1, mision: 'm1', depende_de: [], revision_manual: false, ...t })) }) as ObjetivoPersistente;

  test('sondeos repetidos sin cambios no generan llamadas a Supabase', async () => {
    const { cliente, registro } = crearClienteFalso();
    const lista = () => [obj('o1', [{ id: 'f1', estado: 'esperando_aprobacion' }])];

    await sincronizarAvisosRemotos(lista(), cliente);
    await sincronizarAvisosRemotos(lista(), cliente);
    await sincronizarAvisosRemotos(lista(), cliente);

    expect(registro.sesiones).toBe(1);
    expect(registro.upserts).toHaveLength(1);
    expect(registro.selects).toBe(1);

    reiniciarAvisosRemotos();
    await sincronizarAvisosRemotos(lista(), cliente);
    expect(registro.sesiones).toBe(2);
  });

  test('un aviso nuevo solo inserta lo nuevo sin escanear obsoletos; resolver sí cierra obsoletos', async () => {
    const claveInicial = 'fase:o1:f1:esperando_aprobacion:m1:1';
    const { cliente, registro } = crearClienteFalso({
      remotos: [{ id: 'aviso-1', clave_origen: claveInicial }],
    });

    await sincronizarAvisosRemotos([obj('o1', [{ id: 'f1', estado: 'esperando_aprobacion' }])], cliente);
    expect(registro.upserts).toHaveLength(1);
    expect(registro.selects).toBe(1);
    expect(registro.updates).toEqual([]);

    // Aparece una segunda fase pendiente en el mismo objetivo: no hay claves removidas ni objetivos nuevos.
    await sincronizarAvisosRemotos([
      obj('o1', [
        { id: 'f1', estado: 'esperando_aprobacion' },
        { id: 'f2', estado: 'fallida' },
      ]),
    ], cliente);
    expect(registro.upserts).toHaveLength(2);
    expect(registro.upserts[1]).toHaveLength(1);
    expect(registro.selects).toBe(1);

    // Se resuelve f1: desaparece una clave, así que consulta y marca obsoleto.
    await sincronizarAvisosRemotos([
      obj('o1', [
        { id: 'f1', estado: 'verificada' },
        { id: 'f2', estado: 'fallida' },
      ]),
    ], cliente);
    expect(registro.upserts).toHaveLength(2);
    expect(registro.selects).toBe(2);
    expect(registro.updates).toEqual([['aviso-1']]);
  });

  test('evita solapamientos en vuelo y sincroniza el último estado pendiente', async () => {
    let liberar!: () => void;
    let bloqueado = true;
    const { cliente, registro } = crearClienteFalso({
      esperaUpsert: () => {
        if (!bloqueado) return Promise.resolve();
        bloqueado = false;
        return new Promise<void>((resolve) => { liberar = resolve; });
      },
    });

    const p1 = sincronizarAvisosRemotos([obj('o1', [{ id: 'f1', estado: 'esperando_aprobacion' }])], cliente);
    const p2 = sincronizarAvisosRemotos([obj('o1', [{ id: 'f1', estado: 'esperando_aprobacion' }, { id: 'f2', estado: 'fallida' }])], cliente);
    expect(p2).toBe(p1);

    await Promise.resolve();
    liberar();
    await p1;

    expect(registro.maxEnVuelo).toBe(1);
    expect(registro.upserts).toHaveLength(2);
  });

  test('si falla la sincronización, no guarda la huella y reintenta después', async () => {
    const { cliente, registro } = crearClienteFalso({ fallarUpsertUnaVez: true });
    const lista = [obj('o1', [{ id: 'f1', estado: 'esperando_aprobacion' }])];

    await expect(sincronizarAvisosRemotos(lista, cliente)).rejects.toThrow('fallo de red');
    await sincronizarAvisosRemotos(lista, cliente);

    expect(registro.sesiones).toBe(2);
    expect(registro.upserts).toHaveLength(1);
  });
});
