<script module lang="ts">
  import type { Component } from 'svelte';
  type Modulo = { default: Component<{ visible?: boolean; id?: string }> | Component };
  type Cargador = () => Promise<Modulo>;
  const vistas = new WeakMap<Cargador, Modulo>();
  const pendientes = new WeakMap<Cargador, Promise<Modulo>>();

  export function precargarSeccion(abrir: Cargador) {
    const lista = vistas.get(abrir);
    if (lista) return Promise.resolve(lista);
    const enCurso = pendientes.get(abrir);
    if (enCurso) return enCurso;
    const carga = abrirVistaDiferida(abrir).then(modulo => {
      vistas.set(abrir, modulo);
      return modulo;
    }).finally(() => pendientes.delete(abrir));
    pendientes.set(abrir, carga);
    return carga;
  }
</script>

<script lang="ts">
  import { onDestroy, untrack, type Snippet } from 'svelte';
  import { abrirVistaDiferida } from './cargaVistaModelo';
  import { entrarFilas } from '$lib/ui/movimiento/vista.svelte';
  import { desde } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import LimiteVista from './LimiteVista.svelte';
  import FalloVista from './FalloVista.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  let { cargar, mensajes, visible, id, ocultarCarga = false, previa }: {
    cargar: Cargador;
    mensajes: readonly [string, string];
    visible: boolean;
    id?: string;
    ocultarCarga?: boolean;
    previa?: Snippet;
  } = $props();
  type Carga =
    | { estado: 'cargando'; inicio: number }
    | { estado: 'lista'; modulo: Modulo; espera: number }
    | { estado: 'fallo'; error: unknown };
  const enCache = untrack(() => vistas.get(cargar));
  let carga = $state.raw<Carga>(enCache
    ? { estado: 'lista', modulo: enCache, espera: 0 }
    : { estado: 'cargando', inicio: performance.now() });
  let vigente = true;
  onDestroy(() => { vigente = false; });

  function iniciar() {
    const inicio = performance.now();
    const abrir = cargar;
    carga = { estado: 'cargando', inicio };
    void precargarSeccion(abrir).then(modulo => {
      if (vigente) carga = { estado: 'lista', modulo, espera: performance.now() - inicio };
    }, error => {
      if (vigente) carga = { estado: 'fallo', error };
    });
  }

  if (!enCache) untrack(iniciar);

  function entrarModulo(nodo: HTMLElement, espera: number) {
    if (espera < 60 || !visible || movimientoReducido()) return;
    const hijo = nodo.firstElementChild;
    if (!(hijo instanceof HTMLElement)) return;
    const mov = desde(hijo, { y: 10, opacidad: .55 }, { dur: .28, curva: 'resorte.suave' });
    return { destroy: mov.matar };
  }
</script>

{#if carga.estado === 'cargando'}
  {#if previa}{@render previa()}{:else if !ocultarCarga}<CargaEscritorio mensaje={mensajes[0]} desde={carga.inicio} />{/if}
{:else if carga.estado === 'fallo'}
  <FalloVista mensaje={mensajes[1]} error={carga.error} reintentar={iniciar} />
{:else}
  {@const { modulo, espera } = carga}
  <LimiteVista mensaje={mensajes[1]}>
    <div class="vista-cargada" use:entrarModulo={espera} use:entrarFilas={visible && !ocultarCarga ? espera : 0}><modulo.default {visible} {id} /></div>
  </LimiteVista>
{/if}

<style>
  .vista-cargada { display:contents; }
</style>
