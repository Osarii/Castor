import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
import { REVISORES_API } from '$lib/util/rolesAgentes';
import { consultarRegistro } from '$lib/servicios/registroAgentes';
import { rolesDisponibles } from './rolesDisponiblesModelo';

export async function detectarRoles() {
  const [codex, claude, agy, registro] = await Promise.allSettled(
    [crearServicioCuentasAgente('codex').listar(), crearServicioCuentasAgente('claude').listar(),
      crearServicioCuentasAgente('agy').listar(), consultarRegistro()],
  );
  const listas = { codex, claude, agy };
  const resultado = rolesDisponibles(Object.fromEntries(
    Object.entries(listas).flatMap(([p, r]) => r.status === 'fulfilled' ? [[p, r.value]] : []),
  ), registro.status === 'fulfilled' && registro.value.some(a => a.id === 'gemini' && a.instalado && a.estado_sesion === 'sesion_activa'),
  registro.status === 'fulfilled' && registro.value.some(a => a.id === 'personalizado' && a.instalado && a.sandbox));
  if (!resultado.roles && Object.values(listas).some(r => r.status === 'rejected')) {
    throw new Error('No se pudieron consultar los agentes.');
  }
  const revisores = REVISORES_API.filter(id => registro.status === 'fulfilled' &&
    registro.value.some(a => a.id === id && a.estado_sesion === 'sesion_activa'));
  return { ...resultado, revisores };
}
