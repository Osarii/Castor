import { expect, test } from 'bun:test';
import { juntarHuellas } from './huellaModelo';
import { estadoConCierre, loUltimo, textoFoco } from './portadaProyectoModelo';

const fase = { criterio: 'Instaladores: armar los paquetes', revision_manual: false, estado: 'en_curso' as const };
const base = { total: 6, verificadas: 5, indice: 5, fase };

test('el foco de la Portada dice qué pasa sin repetir el nombre del proyecto', () => {
  expect(textoFoco({ ...base, estado: 'trabajando', resumen: { agente: 'Codex', ahora: 'Corre las pruebas.' } as never }))
    .toEqual({ sobre: undefined, titulo: 'Instaladores', agente: 'Codex está trabajando', detalle: 'Corre las pruebas.' });
  expect(textoFoco({ ...base, estado: 'atencion', tarea: 'Audiolibros', resumen: { aviso: { fase: 'f', titulo: 'La revisión quedó incompleta', detalle: 'Falta revisar.' } } as never }))
    .toEqual({ sobre: 'Fase 6 de 6 · Audiolibros', titulo: 'La revisión quedó incompleta', detalle: 'Falta revisar.' });
  expect(textoFoco({ ...base, estado: 'atencion', fase: { ...fase, estado: 'pendiente', revision_manual: true } }).titulo).toBe('Falta tu aprobación');
  expect(textoFoco({ ...base, estado: 'pausado' })).toMatchObject({ titulo: 'En pausa', detalle: 'Sigue «Instaladores».' });
  expect(textoFoco({ estado: 'en_espera', total: 0, verificadas: 0 }).detalle).toBe('Esta tarea todavía no tiene fases.');
});

test('terminado espera el cierre y un cierre fallido te necesita', () => {
  const listo = { estado: 'terminado' as const, total: 6, verificadas: 6 };
  const cierre = { estado: 'terminado' as const, error: null, espera: null, paso: 0, total: 0, web: true, humo_superado: true };
  expect(textoFoco(listo).detalle).toBe('Las 6 fases quedaron verificadas.');
  expect(textoFoco({ ...listo, cierre })).toMatchObject({ titulo: 'Todo quedó listo', detalle: 'Las 6 fases quedaron verificadas y la aplicación completa pasó la prueba final.' });
  expect(textoFoco({ ...listo, cierre: { ...cierre, estado: 'resumen' } })).toMatchObject({ titulo: 'Falta la revisión final', detalle: 'Preparando el resumen…' });
  expect(estadoConCierre('terminado', { estado: 'fallido' })).toBe('atencion');
  expect(estadoConCierre('trabajando', { estado: 'fallido' })).toBe('trabajando');
  expect(textoFoco({ ...listo, estado: 'atencion', cierre: { ...cierre, estado: 'fallido', error: 'No abrió la página.' } })).toMatchObject({ titulo: 'El cierre no terminó', detalle: 'No abrió la página.' });
});

test('lo último va de la fase más reciente a la más vieja, sin la del foco ni las que no corrieron', () => {
  const fases = [{ id: 'a', mision: 'm' }, { id: 'b', historial_misiones: ['n'] }, { id: 'c', mision: 'o' }, { id: 'd' }, { id: 'x', mision: 'q', estado: 'pendiente' as const }, { id: 'e', mision: 'p' }];
  expect(loUltimo(fases, 'e').map(f => f.id)).toEqual(['c', 'b', 'a']);
  expect(loUltimo(fases, undefined, 2).map(f => f.id)).toEqual(['e', 'c']);
});

test('la huella no disponible se dice una vez y cada bloqueo conserva su fase', () => {
  const no = (fase: string) => ({ fase, aviso: 'Huella no disponible', bloqueo: false }), si = { fase: 'b', aviso: 'Bloqueo', bloqueo: true };
  expect(juntarHuellas([no('a'), si, no('c')])).toEqual([si, { fase: 'c', aviso: 'Huella no disponible en 2 fases', bloqueo: false }]);
  expect(juntarHuellas([no('a')])).toEqual([no('a')]);
  expect(juntarHuellas([])).toEqual([]);
});
