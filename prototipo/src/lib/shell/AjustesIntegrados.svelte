<script lang="ts">
  import '$lib/modulos/ajustes/ajustes.css';
  import { SvelteMap } from 'svelte/reactivity';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import MenuAjustes from '$lib/modulos/ajustes/MenuAjustes.svelte';
  import { authFde, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
  import { elegirTema, tema, type PreferenciaTema } from '$lib/estado/tema.svelte';
  import { pestanaDeAjustes } from './navegacionModelo';
  import { pantallaActiva, seccionDePantalla, type PestanaAjustes } from './ajustesMenuModelo';
  import { CLAVE_TRANSLUCIDEZ, enEscritorio, esMac, guardarLocal, leerLocal } from './escritorio.svelte';
  import LimiteVista from './LimiteVista.svelte';
  import { irSeccion, nav } from '$lib/estado/navegacion.svelte';
  import { abrirVistaDiferida } from './cargaVistaModelo';
  import type { Component } from 'svelte';

  const elegidas = new SvelteMap<string, string>();
  const pestana = $derived(pestanaDeAjustes(nav.seccion) ?? 'ajustes');
  const pantalla = $derived(pantallaActiva(pestana, nav.seccion, Object.fromEntries(elegidas)));
  const clave = $derived(`${pestana}:${pantalla ?? ''}`);
  let translucidez = $state(leerLocal(CLAVE_TRANSLUCIDEZ) !== 'false');
  let pagina = $state<HTMLElement>();
  $effect.pre(() => { void clave; if (pagina) pagina.scrollTop = 0; });

  function abrir(opcion: PestanaAjustes, destino?: string) {
    if (destino) elegidas.set(opcion, destino);
    irSeccion(destino ? seccionDePantalla(opcion, destino) : opcion);
  }

  // Cada pantalla se descarga al abrirla.
  type Carga = () => Promise<{ default: Component }>;
  const pantallas: Record<string, Carga> = {
    'ajustes:cuenta': () => import('$lib/modulos/ajustes/Cuenta.svelte'),
    'ajustes:compu': () => import('$lib/modulos/ajustes/EstaCompu.svelte'),
    'ajustes:voz': () => import('$lib/modulos/ajustes/Voz.svelte'),
    'ajustes:avisos': () => import('$lib/modulos/ajustes/AvisosSistema.svelte'),
  };
</script>

<div class="ajustes ajustes-quimera" bind:this={pagina}>
  <div class="bloque">
    <svg class="malla" aria-hidden="true"><defs><pattern id="malla-ajustes" width="72" height="124.7" patternUnits="userSpaceOnUse"><path d="M36 0V20.8L0 41.6V83.1L36 103.9V124.7M36 20.8L72 41.6V83.1L36 103.9M36 20.8V62.35L0 83.1M36 62.35L72 83.1" /></pattern></defs><rect width="100%" height="100%" fill="url(#malla-ajustes)" /></svg>
    <MenuAjustes {pestana} {pantalla} {abrir} />
    <div class="contenido" id="contenido-ajustes">
    {#key clave}
    <LimiteVista mensaje="No se pudo mostrar esta pantalla de Ajustes.">
    {#if pantallas[clave]}
      {#await abrirVistaDiferida(pantallas[clave])}<CargaEscritorio mensaje="Abriendo la pantalla…" />{:then modulo}<modulo.default />{/await}
    {:else if pestana === 'apariencia'}
      <div class="preferencias vista-escritorio">
        <label>Tema
          <select class="control-vista" value={tema.preferencia} onchange={e => elegirTema(e.currentTarget.value as PreferenciaTema)}>
            <option value="system">Según el sistema</option><option value="light">Claro</option><option value="dark">Oscuro</option>
          </select>
        </label>
        {#if esMac && enEscritorio}
          <label><span>Usar translucidez</span>
            <input type="checkbox" checked={translucidez} onchange={e => {
              translucidez = e.currentTarget.checked;
              guardarLocal(CLAVE_TRANSLUCIDEZ, String(translucidez));
              document.documentElement.toggleAttribute('data-translucida', translucidez);
            }} />
          </label>
        {/if}
      </div>
      {#await abrirVistaDiferida(() => import('$lib/modulos/ajustes/Ajustes.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}<modulo.default categoria="apariencia" />{/await}
    {:else if pestana === 'ajustes-agentes'}
      {#await abrirVistaDiferida(() => import('$lib/modulos/ajustes/Ajustes.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}<modulo.default categoria="agentes" />{/await}
    {:else if pestana === 'llaves'}
      {#await abrirVistaDiferida(() => import('$lib/modulos/ajustes/CuentasIA.svelte'))}<CargaEscritorio mensaje="Cargando cuentas…" />{:then modulo}<modulo.default mac={esMac} />{/await}
    {:else if pantalla === 'cupos'}
      {#await abrirVistaDiferida(() => import('$lib/modulos/cerebro/Cupos.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}<modulo.default vista="cupos" />{/await}
    {:else if pantalla === 'cuotas'}
      {#await abrirVistaDiferida(() => import('$lib/modulos/cuotas/PanelCuotas.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}<modulo.default />{/await}
    {:else if pestana === 'presupuesto'}
      {#await abrirVistaDiferida(() => import('$lib/modulos/cerebro/Cupos.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}<modulo.default vista="gasto" />{/await}
    {:else if !authFde.usuario?.esFde}
      <p role="status">{AVISO_CONSULTOR}</p>
    {:else}
      {#await abrirVistaDiferida(() => import('$lib/modulos/trabajos/Trabajos.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}<modulo.default />{/await}
    {/if}
    </LimiteVista>
    {/key}
    </div>
  </div>
</div>

<style>
  .ajustes { height:100%; min-height:0; overflow:auto; scrollbar-gutter:stable; container-type:inline-size; color:var(--txt); font:14px/1.42 var(--sans); background:linear-gradient(90deg,var(--aj-velo),transparent 34%),linear-gradient(180deg,var(--aj-f1),var(--aj-f2) 46%,var(--aj-f3)); }
  .bloque { position:relative; isolation:isolate; display:grid; grid-template-columns:196px minmax(0,1fr); gap:clamp(28px,5cqi,76px); max-width:1320px; margin-inline:auto; padding:24px clamp(20px,4cqi,56px) 56px; }
  .malla { position:absolute; z-index:-1; top:0; right:0; width:62%; height:230px; opacity:.5; pointer-events:none; -webkit-mask:radial-gradient(75% 105% at 92% 0,black,transparent); mask:radial-gradient(75% 105% at 92% 0,black,transparent); }
  .malla path { fill:none; stroke:var(--aj-hilo); }
  .contenido { min-width:0; max-width:1040px; }
  .preferencias { display:grid; gap:12px; padding:16px 0; }
  .preferencias > label { display:flex; gap:8px; align-items:center; flex-wrap:wrap; }
  .preferencias > label > :is(input,select) { margin-inline-start:auto; }
  @container (max-width:760px) { .bloque { grid-template-columns:minmax(0,1fr); gap:16px; padding-top:8px; } }
</style>
