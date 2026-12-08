import { irSeccion } from '$lib/estado/navegacion.svelte';
export const internet = $state({ consulta:'', revision:0 });
export function buscarEnNavegador(consulta = '') {
  internet.consulta = consulta; internet.revision++;
  irSeccion('navegador');
}
