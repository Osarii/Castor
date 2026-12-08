import { getContext, untrack } from 'svelte';
import { sinSolapar, sondear } from './sondeo';

export function sondearVisible(consultar: () => unknown | Promise<unknown>, ms: number, habilitado = () => true, inmediato = true, enSegundoPlano = false) {
  const visible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);
  const leer = sinSolapar(consultar);
  $effect(() => {
    if (!visible() || !habilitado()) return;
    return untrack(() => sondear(leer, ms, inmediato, enSegundoPlano));
  });
}
