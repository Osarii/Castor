<script module lang="ts">
  import type { Component } from 'svelte';
  type Modulo = { default: Component<{ visible?: boolean; id?: string }> | Component };
  type Cargador = () => Promise<Modulo>;
  const vistas = new WeakMap<Cargador, Modulo>();
</script>

<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import { abrirVistaDiferida } from './cargaVistaModelo';
  import { entrarFilas } from '$lib/ui/movimiento/vista.svelte';
  import LimiteVista from './LimiteVista.svelte';
  import FalloVista from './FalloVista.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  let { cargar, mensajes, visible, id }: {
    cargar: Cargador;
    mensajes: readonly [string, string];
    visible: boolean;
    id?: string;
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
    void abrirVistaDiferida(abrir).then(modulo => {
      vistas.set(abrir, modulo);
      if (vigente) carga = { estado: 'lista', modulo, espera: performance.now() - inicio };
    }, error => {
      if (vigente) carga = { estado: 'fallo', error };
    });
  }

  if (!enCache) untrack(iniciar);
</script>

{#if carga.estado === 'cargando'}
  <CargaEscritorio mensaje={mensajes[0]} desde={carga.inicio} />
{:else if carga.estado === 'fallo'}
  <FalloVista mensaje={mensajes[1]} error={carga.error} reintentar={iniciar} />
{:else}
  {@const { modulo, espera } = carga}
  <LimiteVista mensaje={mensajes[1]}>
    <div class="vista-cargada" use:entrarFilas={visible ? espera : 0}><modulo.default {visible} {id} /></div>
  </LimiteVista>
{/if}

<style>
  .vista-cargada { display:contents; }
</style>
