<script lang="ts">
  import '$lib/modulos/ajustes/ajustes.css';
  import { SvelteMap } from 'svelte/reactivity';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import { irVistaTrabajos, trabajos, type VistaTrabajos } from '$lib/estado/trabajos.svelte';
  import MenuAjustes from '$lib/modulos/ajustes/MenuAjustes.svelte';
  import { authFde, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
  import { pestanaDeAjustes } from './navegacionModelo';
  import { pantallaActiva, seccionDePantalla, type PestanaAjustes } from './ajustesMenuModelo';
  import { interfaz } from './escritorio.svelte';
  import LimiteVista from './LimiteVista.svelte';
  import { irSeccion, nav } from '$lib/estado/navegacion.svelte';
  import { abrirVistaDiferida } from './cargaVistaModelo';
  import type { Component } from 'svelte';

  const elegidas = new SvelteMap<string, string>();
  const pestana = $derived(pestanaDeAjustes(nav.seccion) ?? 'ajustes');
  // Las pantallas de Teléfono las manda su propio estado: los avisos y los trabajos también las cambian.
  const enTelefono = $derived(trabajos.vista === 'detalle' ? 'tablero' : trabajos.vista);
  const pantalla = $derived(pantallaActiva(pestana, nav.seccion, { ...Object.fromEntries(elegidas), trabajos: enTelefono }));
  // Teléfono no se vuelve a montar al cambiar de pantalla: mantiene la conexión.
  const clave = $derived(pestana === 'trabajos' ? 'trabajos' : `${pestana}:${pantalla ?? ''}`);
  const consultor = $derived(authFde.usuario?.esFde === true);
  $effect.pre(() => { interfaz.pantallaAjustes = pantalla ?? ''; });
  let pagina = $state<HTMLElement>();
  $effect.pre(() => { void clave; void trabajos.vista; void trabajos.seleccionadoId; if (pagina) pagina.scrollTop = 0; });

  function abrir(opcion: PestanaAjustes, destino?: string) {
    if (opcion === 'trabajos' && destino) irVistaTrabajos(destino as VistaTrabajos);
    else if (destino) elegidas.set(opcion, destino);
    irSeccion(destino ? seccionDePantalla(opcion, destino) : opcion);
  }

  // Cada pantalla se descarga al abrirla.
  type Carga = () => Promise<{ default: Component }>;
  const pantallas: Record<string, Carga> = {
    'ajustes:cuenta': () => import('$lib/modulos/ajustes/Cuenta.svelte'),
    'ajustes:compu': () => import('$lib/modulos/ajustes/EstaCompu.svelte'),
    'ajustes:voz': () => import('$lib/modulos/ajustes/Voz.svelte'),
    'ajustes-agentes:agentes': () => import('$lib/modulos/ajustes/RegistroAgentes.svelte'),
    'ajustes-agentes:permisos': () => import('$lib/modulos/ajustes/PermisosEjecucion.svelte'),
    'llaves:sesiones': () => import('$lib/modulos/ajustes/Sesiones.svelte'),
    'llaves:keys': () => import('$lib/modulos/ajustes/ApiKeys.svelte'),
    'presupuesto:': () => import('$lib/modulos/ajustes/Presupuesto.svelte'),
    'apariencia:tema': () => import('$lib/modulos/ajustes/Tema.svelte'),
    'apariencia:accesibilidad': () => import('$lib/modulos/ajustes/Accesibilidad.svelte'),
    'cuotas:cuotas': () => import('$lib/modulos/cuotas/PanelCuotas.svelte'),
    'cuotas:cupos': () => import('$lib/modulos/ajustes/ReglasAjuste.svelte'),
    'ajustes:avisos': () => import('$lib/modulos/ajustes/AvisosSistema.svelte'),
  };
</script>

<div class="ajustes ajustes-quimera" bind:this={pagina}>
  <div class="bloque">
    <svg class="malla" aria-hidden="true"><defs><pattern id="malla-ajustes" width="72" height="124.7" patternUnits="userSpaceOnUse"><path d="M36 0V20.8L0 41.6V83.1L36 103.9V124.7M36 20.8L72 41.6V83.1L36 103.9M36 20.8V62.35L0 83.1M36 62.35L72 83.1" /></pattern></defs><rect width="100%" height="100%" fill="url(#malla-ajustes)" /></svg>
    <MenuAjustes {pestana} pantalla={pestana === 'trabajos' && !consultor ? undefined : pantalla} {abrir} cerradas={consultor ? [] : ['trabajos']} />
    <div class="contenido" id="contenido-ajustes">
    {#key clave}
    <LimiteVista mensaje="No se pudo mostrar esta pantalla de Ajustes.">
    {#if pantallas[clave]}
      {#await abrirVistaDiferida(pantallas[clave])}<CargaEscritorio mensaje="Abriendo la pantalla…" />{:then modulo}<modulo.default />{/await}
    {:else if !consultor}
      <PantallaAjuste titulo="Teléfono es para consultores" detalle={AVISO_CONSULTOR}>
        {#snippet acciones()}<button type="button" class="aj-b grande" onclick={() => irSeccion('ajustes')}>Ver mi cuenta</button>{/snippet}
      </PantallaAjuste>
    {:else}
      {#await abrirVistaDiferida(() => import('$lib/modulos/trabajos/Trabajos.svelte'))}<CargaEscritorio mensaje="Abriendo Teléfono…" />{:then modulo}<modulo.default />{/await}
    {/if}
    </LimiteVista>
    {/key}
    </div>
  </div>
</div>

<style>
  /* Sin anclaje: al cambiar de pantalla siempre se empieza desde arriba. */
  .ajustes { height:100%; min-height:0; overflow:auto; overflow-anchor:none; scrollbar-gutter:stable; container-type:inline-size; color:var(--txt); font:14px/1.42 var(--sans); background:linear-gradient(90deg,var(--aj-velo),transparent 34%),linear-gradient(180deg,var(--aj-f1),var(--aj-f2) 46%,var(--aj-f3)); }
  .bloque { position:relative; isolation:isolate; display:grid; grid-template-columns:196px minmax(0,1fr); gap:clamp(28px,5cqi,76px); max-width:1320px; margin-inline:auto; padding:24px clamp(20px,4cqi,56px) 56px; }
  .malla { position:absolute; z-index:-1; top:0; right:0; width:62%; height:230px; opacity:.5; pointer-events:none; -webkit-mask:radial-gradient(75% 105% at 92% 0,black,transparent); mask:radial-gradient(75% 105% at 92% 0,black,transparent); }
  .malla path { fill:none; stroke:var(--aj-hilo); }
  .contenido { min-width:0; max-width:1040px; }
  @container (max-width:760px) { .bloque { grid-template-columns:minmax(0,1fr); gap:16px; padding-top:8px; } }
</style>
