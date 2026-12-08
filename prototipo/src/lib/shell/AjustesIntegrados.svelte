<script lang="ts">
  import { relleno, segmentado, superficieHover } from '$lib/ui/movimiento';
  import { usarCambioVista } from '$lib/ui/movimiento/vista.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { untrack } from 'svelte';
  import { authFde, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
  import { elegirTema, tema, type PreferenciaTema } from '$lib/estado/tema.svelte';
  import { pestanaDeAjustes, pestanasAjustes } from './navegacionModelo';
  import { CLAVE_ATAJO, CLAVE_ERROR_ATAJO, CLAVE_TRANSLUCIDEZ, enEscritorio, esMac, guardarLocal, leerLocal, registrarAtajo } from './escritorio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import Icono from '$lib/ui/Icono.svelte';
  import LimiteVista from './LimiteVista.svelte';

  import { irSeccion, nav } from '$lib/estado/navegacion.svelte';
  import { abrirVistaDiferida } from './cargaVistaModelo';

  const pestana = $derived(pestanaDeAjustes(nav.seccion) ?? 'ajustes');
  const modelos = $derived(nav.seccion === 'cupos');
  let translucidez = $state(leerLocal(CLAVE_TRANSLUCIDEZ) !== 'false');
  let atajo = $state(leerLocal(CLAVE_ATAJO) ?? 'Ctrl+Alt+Space');
  let mensajeAtajo = $state(leerLocal(CLAVE_ERROR_ATAJO) ?? '');
  let inicio = $state<boolean>();
  let guardando = $state(false);
  let error = $state('');
  let panel = $state<HTMLElement>();
  usarCambioVista(() => panel, () => `${pestana}:${modelos}`, 'Ajustes');

  async function leerInicio() {
    try { inicio = await (await import('@tauri-apps/plugin-autostart')).isEnabled(); error = ''; }
    catch (e) { error = `No se pudo consultar el inicio de sesión. ${String(e)}`; }
  }

  async function cambiarInicio() {
    guardando = true;
    try {
      const { enable, disable, isEnabled } = await import('@tauri-apps/plugin-autostart');
      await (inicio ? disable() : enable());
      inicio = await isEnabled();
      error = '';
    } catch (e) { error = `No se pudo guardar el inicio de sesión. ${String(e)}`; }
    finally { guardando = false; }
  }

  async function guardarAtajo(valor: string) {
    guardarLocal(CLAVE_ATAJO, valor);
    atajo = valor;
    mensajeAtajo = await registrarAtajo(valor);
  }

  $effect(() => { if (enEscritorio && pestana === 'ajustes' && untrack(() => inicio === undefined && !error)) void leerInicio(); });
</script>

<div class="ajustes">
  <div class="barra-ajustes">
    <div class="pestanas" role="tablist" aria-label="Categorías de Ajustes" aria-orientation="vertical" use:navegarFilas use:segmentado={{ valor: pestana, rapido: true }}>
      {#each pestanasAjustes as item (item.id)}
        <button type="button" role="tab" data-fila use:superficieHover id={`ajustes-${item.id}`} aria-controls="contenido-ajustes"
          tabindex={pestana === item.id ? 0 : -1} aria-selected={pestana === item.id} onclick={() => { if (pestana !== item.id) irSeccion(item.id); }}>
          <Icono nombre={item.icono} tamano={15} />{item.nombre}
        </button>
      {/each}
    </div>
  </div>
  <div class="contenido" bind:this={panel} id="contenido-ajustes" role="tabpanel" aria-labelledby={`ajustes-${pestana}`} tabindex="0">
    {#key nav.seccion}
    <LimiteVista mensaje="No se pudo mostrar esta categoría de Ajustes.">
    {#if pestana === 'ajustes'}
      {#if enEscritorio}
      <div class="preferencias vista-escritorio">
        <label>
          <span>Abrir Quimera al iniciar sesión</span>
          <input type="checkbox" checked={inicio === true} disabled={inicio === undefined || guardando} onchange={cambiarInicio} />
        </label>
        {#if error}<p role="alert">{error} <button class="control-vista" onclick={leerInicio}>Reintentar</button></p>{/if}
        <form onsubmit={e => { e.preventDefault(); guardarAtajo(atajo.trim()); }}>
          <label for="atajo-global">Atajo global</label>
          <input class="control-vista" id="atajo-global" type="text" bind:value={atajo} aria-describedby="atajo-ayuda" />
          <button class="control-vista primaria-vista" use:relleno type="submit">Guardar atajo</button>
          <button class="control-vista" type="button" onclick={() => guardarAtajo('')}>Desactivar atajo</button>
          <p id="atajo-ayuda">Usa el formato Ctrl+Alt+Space.</p>
          {#if mensajeAtajo}<p role="alert" class="seleccionable">{mensajeAtajo}</p>{/if}
        </form>
      </div>
      {/if}
      {#await abrirVistaDiferida(() => import('$lib/modulos/ajustes/Ajustes.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}
        <modulo.default ventana categoria="general" />
      {/await}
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
      {#await abrirVistaDiferida(() => import('$lib/modulos/ajustes/Ajustes.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}<modulo.default ventana categoria="apariencia" />{/await}
    {:else if pestana === 'ajustes-agentes'}
      {#await abrirVistaDiferida(() => import('$lib/modulos/ajustes/Ajustes.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}<modulo.default ventana categoria="agentes" />{/await}
    {:else if pestana === 'llaves'}
      {#await abrirVistaDiferida(() => import('$lib/modulos/ajustes/CuentasIA.svelte'))}<CargaEscritorio mensaje="Cargando cuentas…" />{:then modulo}<modulo.default mac={esMac} />{/await}
    {:else if pestana === 'cuotas'}
      <div class="preferencias selector-modelos vista-escritorio" role="group" aria-label="Cuotas y modelos" use:segmentado={{ valor: modelos, rapido: true }}>
        <button class="control-vista" aria-pressed={!modelos} onclick={() => irSeccion('cuotas')}>Ver cuotas</button>
        <button class="control-vista" aria-pressed={modelos} onclick={() => irSeccion('cupos')}>Ver cupos y modelos</button>
      </div>
      {#if modelos}
        {#await abrirVistaDiferida(() => import('$lib/modulos/cerebro/Cupos.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}
          <modulo.default vista="cupos" />
        {/await}
      {:else}
        {#await abrirVistaDiferida(() => import('$lib/modulos/cuotas/PanelCuotas.svelte'))}<CargaEscritorio mensaje="Cargando preferencias…" />{:then modulo}<modulo.default />{/await}
      {/if}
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

<style>
  .ajustes { height:100%; min-height:0; display:flex; }
  .barra-ajustes { flex:0 1 168px; min-width:112px; overflow:auto; border-inline-end:1px solid var(--linea); background:var(--lado); }
  :global(:root[data-translucida]:not([data-solido], [data-solido-sistema])) .barra-ajustes { background:var(--lado-translucido); }
  .pestanas { display:grid; align-content:start; gap:3px; padding:8px; }
  .pestanas button { isolation:isolate; display:flex; align-items:center; min-height:28px; gap:7px; padding:4px 8px; border-radius:6px; font-size:13px; text-align:start; color:var(--txt2); }
  .pestanas button :global(svg) { flex:none; }
  .pestanas button:hover { color:var(--txt); }
  .pestanas button[aria-selected="true"] { background:var(--sel); color:var(--pri-t); }
  .pestanas:global([data-pastilla]) button[aria-selected="true"] { background:transparent; }
  .pestanas button[aria-selected="true"] :global(.superficie-hover) { visibility:hidden; }
  :global(:root[data-ventana-inactiva]) .pestanas button[aria-selected="true"] { color:var(--txt2); }
  .contenido { overflow:auto; min-height:0; min-width:0; flex:1; background:var(--centro); }
  .contenido > p { margin:12px; }
  .preferencias { display:grid; gap:12px; padding:16px 22px; border-bottom:1px solid var(--linea); }
  .preferencias > label,.preferencias form { display:flex; gap:8px; align-items:center; flex-wrap:wrap; }
  .preferencias > label > :is(input,select) { margin-inline-start:auto; }
  .preferencias p { flex-basis:100%; color:var(--txt2); margin:0; font-size:12px; }
  .preferencias p[role="alert"] { color:var(--rojo); }
  .selector-modelos { display:flex; }
</style>
