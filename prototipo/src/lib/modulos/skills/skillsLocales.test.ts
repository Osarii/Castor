import { expect, test } from 'bun:test';
import { crearServicioInstalacion } from './instalacionServicio';
import { cambiosActivarTodas, filasSkillsLocales, type RespuestaSkillsLocales } from './skillsLocalesModelo';

const skill = { name: 'rust', description: 'Rust', conflicto: false, sha256Total: 'nueva',
  bytesTotales: 100, origenes: ['Claude'] };
const datos: RespuestaSkillsLocales = {
  proyectoId: 'p',
  skills: [skill, { ...skill, name: 'duplicada', conflicto: true }, { ...skill, name: 'activa' }],
  activas: [{ name: 'RUST', sha256Total: 'anterior', origen: 'Codex' },
    { name: 'activa', sha256Total: 'nueva', origen: 'Claude' },
    { name: 'retirada', sha256Total: 'anterior', origen: 'Codex' }],
  problemas: ['Fuera de la raíz'],
  agentes: ['Claude', 'Codex', 'Gravity'],
};

test('la activación masiva excluye conflictos y versiones ya activas', () => {
  expect(cambiosActivarTodas(datos)).toEqual([{ name: 'rust', sha256Total: 'nueva' }]);
  expect(filasSkillsLocales(datos).map(({ name, skill, activa }) =>
    [name, Boolean(skill), activa?.sha256Total ?? null])).toEqual([
    ['rust', true, 'anterior'], ['duplicada', true, null], ['activa', true, 'nueva'],
    ['retirada', false, 'anterior'],
  ]);
});

test('escanear no activa y las mutaciones llevan la huella aprobada y el proyecto', async () => {
  const llamadas: unknown[] = [];
  const servicio = crearServicioInstalacion({ invocar: async (accion, args) => {
    llamadas.push([accion, args]);
    return datos;
  } });
  await servicio.consultarSkillsLocales('p', '/repo');
  const cambios = cambiosActivarTodas(datos);
  await servicio.consultarSkillsLocales('p', '/repo', cambios);
  await expect(servicio.consultarSkillsLocales(null, null, cambios)).rejects.toThrow('Selecciona un proyecto');
  await expect(servicio.consultarSkillsLocales('otro', '/repo')).rejects.toThrow('otro proyecto');
  expect(llamadas.slice(0, 2)).toEqual([
    ['detectar_skills_locales', { proyectoId: 'p', repo: '/repo' }],
    ['seleccionar_skills_locales', { proyectoId: 'p', repo: '/repo', cambios }],
  ]);
});
