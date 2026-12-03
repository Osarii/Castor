import { expect, test } from 'bun:test';
import { construirSolicitud, generarManifiestoPorDefecto } from './crearModelo';
import { crearConfigRolesPorDefecto } from '$lib/util/rolesAgentes';

test('el formulario envía los detalles en lugar del texto genérico y respeta manifiestos editados', () => {
  const roles = crearConfigRolesPorDefecto();
  const contexto = { proyectoId: 'p', repoPath: '/tmp/p', baseCommit: 'a'.repeat(40), comandoPruebas: 'bun test' };
  const datos: Parameters<typeof construirSolicitud>[0] = {
    habilitarVentana: false, horaInicio: '', horaFin: '', diasVentana: [], venceEn: '',
    modoAvanzadoJson: false, planJson: '', roles,
    manifiestoJson: generarManifiestoPorDefecto(contexto, 'codex'), agentePrimario: 'codex',
    incluirReemplazo: true, manifiestoReemplazoJson: generarManifiestoPorDefecto(contexto, 'claude'), agenteReemplazo: 'claude',
    dependenciasTexto: '', archivosAceptacionTexto: '', tareaId: 'principal',
    criterio: 'Animaciones smooth, React y pedidos', revisionManual: true, cuentaFase: '', permisos: 'medio',
    solicitudId: 'solicitud', titulo: 'Tienda de airpods', cuentaCodex: '', cuentaClaude: '', cuentaAgy: '',
    modo: 'supervisado', intentosAgente: 3, intentosTotales: 6, estancamiento: 2,
    maxInvocaciones: undefined, maxFasesPorCorrida: undefined, concurrenciaFases: 1, repartirCuentas: false,
  };
  for (const variante of construirSolicitud(datos).tareas[0].variantes) {
    expect(variante.manifiesto.objective).toBe(datos.criterio);
  }
  expect(construirSolicitud({ ...datos, criterio: '' }).tareas[0].variantes[0].manifiesto.objective).toBe(datos.titulo);
  const editado = JSON.parse(datos.manifiestoJson);
  editado.objective = 'Detalle avanzado con sus instrucciones';
  expect(construirSolicitud({ ...datos, manifiestoJson: JSON.stringify(editado) }).tareas[0].variantes[0].manifiesto.objective).toBe(editado.objective);
});
