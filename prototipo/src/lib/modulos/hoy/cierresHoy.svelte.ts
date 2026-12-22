import { authFde } from '$lib/estado/authEscritorio.svelte';
import { leerCierre } from '$lib/modulos/proyecto/cierre/servicio';
import { enEscritorio } from '$lib/shell/escritorio.svelte';
import { sondear } from '$lib/util/sondeo';
import { memoriaHoy } from './memoriaHoy';
import type { CierresHoy } from './panoramaHoyModelo';

const memoria = memoriaHoy<CierresHoy>();

export function observarCierresHoy(clave: () => string) {
  let datos = $state.raw<CierresHoy>(memoria.leer() ?? {});
  let error = $state(false);
  let cuenta = authFde.usuario;
  $effect(() => {
    const usuario = authFde.usuario;
    const ids = clave().split('\n').filter(Boolean);
    if (cuenta !== usuario) { datos = {}; error = false; cuenta = usuario; }
    if (!enEscritorio || !ids.length) return;
    let vigente = true;
    const detener = sondear(async () => {
      const siguientes = untrack(() => ({ ...datos }));
      let fallo = false;
      const pendientes = ids.filter(id => siguientes[id]?.estado !== 'terminado');
      if (!pendientes.length) return;
      for (let i = 0; i < pendientes.length && vigente; i += 4) {
        await Promise.all(pendientes.slice(i, i + 4).map(async id => {
          try { siguientes[id] = await leerCierre(id); }
          catch { fallo = true; }
        }));
      }
      if (vigente) { datos = siguientes; error = fallo; memoria.guardar(siguientes); }
    }, 10000, true, true);
    return () => { vigente = false; detener(); };
  });
  return { get datos() { return datos; }, get error() { return error; } };
}
import { untrack } from 'svelte';
