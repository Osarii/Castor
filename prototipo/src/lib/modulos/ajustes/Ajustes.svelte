<script lang="ts">
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import FilaAjuste from './FilaAjuste.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import PortadaApp from '$lib/ui/PortadaApp.svelte';
  import { alternarMovimiento, duraciones } from '$lib/ui/movimiento';
  import { buscarAjustes, type CategoriaAjustes } from './ajustesVistaModelo';
  import AjustePermisos from '$lib/modulos/permisos/AjustePermisos.svelte';
  import Accesibilidad from './Accesibilidad.svelte';
  import Correo from './Correo.svelte';
  import CuentasCodex from '$lib/modulos/persistente/CuentasCodex.svelte';
  import { irSeccion } from '$lib/estado';
  import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import IntegracionesPanel from '$lib/modulos/integraciones/IntegracionesPanel.svelte';
  import PreferenciasUiNuevo from '$lib/ui/PreferenciasUiNuevo.svelte';
  import { isPermissionGranted } from '@tauri-apps/plugin-notification';
  import { avisosActivos, fijarAvisosActivos, permisoAvisos as pedirPermisoAvisos } from '$lib/servicios/vigilanteAvisos';
  const cuentasClaude = crearServicioCuentasAgente('claude');
  const cuentasAgy = crearServicioCuentasAgente('agy');
  let seleccion = $state<CategoriaAjustes | 'portada'>('portada');
  let consulta = $state('');
  let teclado = $state(true);
  let cargando = $state(true);
  let errorLectura = $state('');
  let guardando = $state(false);
  const categorias = $derived(buscarAjustes(consulta));
  const activa = $derived(categorias.find(c => c.id === seleccion) ?? categorias[0]);
  const inspector = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => !teclado };
  let errorAjuste = $state('');
  let macOS = $state(false);
  let concurrencia = $state<number>();
  let avisos = $state(true);
  let permitidos = $state<boolean | null>(null);
  async function cargar() {
    cargando = true;
    errorLectura = '';
    avisos = avisosActivos();
    const [sistema, limite, permiso] = await Promise.allSettled([
      invoke<boolean>('sistema_macos'),
      invoke<number>('concurrencia_fases_global'),
      isPermissionGranted(),
    ]);
    if (sistema.status === 'fulfilled') macOS = sistema.value;
    if (limite.status === 'fulfilled') concurrencia = limite.value;
    if (permiso.status === 'fulfilled') permitidos = permiso.value;
    if (limite.status === 'rejected') errorLectura = 'No se pudieron leer los ajustes de ejecución.';
    if (permiso.status === 'rejected') permitidos = null;
    cargando = false;
  }
  onMount(() => { void cargar(); });
  async function cambiarAvisos(event: Event) {
    avisos = (event.currentTarget as HTMLInputElement).checked;
    fijarAvisosActivos(avisos);
    if (avisos) permitidos = await pedirPermisoAvisos();
  }
  async function cambiarConcurrencia(event: Event) {
    const maximo = Number((event.currentTarget as HTMLInputElement).value);
    if (!Number.isInteger(maximo) || maximo < 1 || maximo > 4) { errorAjuste = 'Usa un entero entre 1 y 4.'; return; }
    guardando = true;
    try { await invoke('guardar_concurrencia_fases_global', { maximo }); concurrencia = maximo; errorAjuste = ''; }
    catch (e) { errorAjuste = String(e); }
    finally { guardando = false; }
  }
</script>

<section class="ajustes panel-aplicacion vista-escritorio" aria-label="Ajustes">
  <BarraHerramientas titulo="Ajustes">
    <label class="buscar">
      <Icono nombre="buscar" />
      <input type="search" aria-label="Buscar ajustes" placeholder="Buscar ajustes" bind:value={consulta}
        oninput={e => { teclado = true; if (e.currentTarget.value.trim()) seleccion = buscarAjustes(e.currentTarget.value)[0]?.id ?? 'cuenta'; }}
        onkeydown={e => { if (e.key === 'Escape' && consulta) { e.stopPropagation(); consulta = ''; } }} />
    </label>
  </BarraHerramientas>
  <PestanasSeccion etiqueta="Categorías de ajustes" activa={seleccion === 'portada' ? 'portada' : activa?.id ?? ''}
    seleccionar={(id, e) => { teclado = e.detail === 0; seleccion = id as typeof seleccion; if (id === 'portada') consulta = ''; }}
    secciones={[{ filas: [{ id: 'portada', titulo: 'Portada', icono: 'mosaico' }] }, { titulo: 'Preferencias', filas: categorias }]}>
    {#if seleccion === 'portada'}
      <PortadaApp titulo="Portada de ajustes"
        aviso={errorLectura ? { titulo: errorLectura, error: true, accion: 'Reintentar', abrir: cargar }
          : avisos && permitidos === false ? { titulo: 'Los avisos requieren permiso del sistema', accion: 'Solicitar permiso',
            abrir: async () => { permitidos = await pedirPermisoAvisos(); } } : undefined}
        metricas={[
          ...(concurrencia === undefined ? [] : [{ etiqueta: 'Fases simultáneas', valor: concurrencia }]),
          { etiqueta: 'Avisos', valor: avisos ? 'Activados' : 'Desactivados' },
        ]} />
    {:else}
    <div class="inspector-escritorio">
      {#if activa}
        {#key activa.id}
          <div class="categoria" in:alternarMovimiento={inspector}>
            <header><Icono nombre={activa.icono} /><h3>{activa.titulo}</h3></header>
            {#if activa.id === 'cuenta'}
              <Correo />

            {:else if activa.id === 'accesibilidad'}
              <Accesibilidad />
            {:else if activa.id === 'agentes'}
              <div class="grupo"><AjustePermisos /></div>
              <div class="grupo">
                <FilaAjuste titulo="Fases simultáneas" descripcion="El límite global de 1 a 4 fases se combina con el máximo de cada objetivo.">
                  {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} type="number" min="1" max="4" step="1" value={concurrencia} disabled={cargando || guardando || !!errorLectura} onchange={cambiarConcurrencia} />{/snippet}
                </FilaAjuste>
                {#if cargando}<CargaEscritorio mensaje="Leyendo la configuración de ejecución…" />{/if}
                {#if errorLectura}<p class="estado-escritorio" role="alert">{errorLectura} <button class="control-vista" onclick={cargar}>Reintentar</button></p>{/if}
                {#if errorAjuste}<p class="estado-escritorio" role="alert">No se pudo guardar el ajuste. {errorAjuste}</p>{/if}
              </div>
              <CuentasCodex />
              <CuentasCodex servicio={cuentasClaude} proveedor="claude" titulo="Cuentas de Claude" limitacion={macOS ? 'Para ejecutar Claude de forma aislada, crea un token con claude setup-token y guárdalo en la carpeta de tu cuenta con scripts/guardar-token-claude.sh. El llavero está bloqueado.' : undefined} />
              <CuentasCodex servicio={cuentasAgy} proveedor="agy" titulo="Cuentas de Gravity" limitacion="Las cuentas pueden compartir la misma sesión." />
            {:else if activa.id === 'avisos'}
              <div class="grupo">
                <FilaAjuste titulo="Mostrar avisos" descripcion="Avisa cuando una fase o un objetivo termine o necesite atención.">
                  {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} type="checkbox" role="switch" checked={avisos} onchange={cambiarAvisos} />{/snippet}
                </FilaAjuste>
                {#if cargando}<p class="estado-escritorio" role="status">Comprobando permiso del sistema…</p>
                {:else if permitidos === false}<p class="estado-escritorio">El sistema no ha concedido permiso para avisos. Puedes habilitarlo en los ajustes del sistema.</p>
                {:else if permitidos === null}<p class="estado-escritorio" role="alert">No se pudo comprobar el permiso del sistema. <button class="control-vista" onclick={cargar}>Reintentar</button></p>{/if}
              </div>
            {:else if activa.id === 'consumo'}
              <button class="control-vista" onclick={() => irSeccion('consumo')}>Ver consumo</button>
            {:else if activa.id === 'integraciones'}
              <div class="grupo"><IntegracionesPanel /></div>
            {:else if activa.id === 'estilo'}
              <div class="grupo"><PreferenciasUiNuevo /></div>
            {/if}
          </div>
        {/key}
      {:else}
        <p class="estado-escritorio" role="status">No hay ajustes que coincidan con «{consulta}».</p>
        <button class="control-vista" onclick={() => { teclado = true; consulta = ''; }}>Limpiar búsqueda</button>
      {/if}
    </div>
    {/if}
  </PestanasSeccion>
</section>

<style>
  .buscar { display:flex; align-items:center; min-width:0; gap:6px; border:1px solid var(--linea2); border-radius:var(--r-control); margin:0 0 8px; padding:0 6px; background:var(--campo); color:var(--txt2); }
  .buscar:focus-within { outline:2px solid var(--focus-line); }
  .buscar input { flex:1; min-width:0; height:30px; border:0; background:transparent; color:var(--txt); font:inherit; padding:0; outline:none; }
  .buscar :global(svg) { width:13px; height:13px; flex:none; }
  .categoria { display:grid; align-content:start; gap:10px; min-width:0; }
  .categoria > header { display:flex; align-items:center; gap:8px; }
  .categoria h3 { margin:0; font-size:1rem; }
  .categoria > header :global(svg) { color:var(--pri-t); }
  .grupo { border:1px solid var(--linea); border-radius:var(--r-panel); background:var(--panel-2); min-width:0; }
  .grupo > :global(.fila-ajuste + .fila-ajuste) { border-top:1px solid var(--linea); }
  .grupo input[type="number"] { border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); color:var(--txt); padding:5px 7px; width:66px; }
  .grupo input[type="checkbox"] { width:17px; height:17px; accent-color:var(--pri); }
</style>
