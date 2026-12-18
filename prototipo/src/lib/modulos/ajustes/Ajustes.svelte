<script lang="ts">
  import ApiKeys from './ApiKeys.svelte';
  import RegistroAgentes from './RegistroAgentes.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaEstado from '$lib/ui/pagina/TarjetaEstado.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import FilaAjuste from './FilaAjuste.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { accesibilidad } from '$lib/estado/accesibilidad.svelte';
  import { alternarMovimiento, duraciones } from '$lib/ui/movimiento';
  import { buscarAjustes, categoriasAjustes, type CategoriaAjustes } from './ajustesVistaModelo';
  import AjustePermisos from '$lib/modulos/permisos/AjustePermisos.svelte';
  import Accesibilidad from './Accesibilidad.svelte';
  import Voz from './Voz.svelte';
  import Correo from './Correo.svelte';
  import CuentasCodex from '$lib/modulos/persistente/CuentasCodex.svelte';
  import { irSeccion } from '$lib/estado';
  import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import PreferenciasUiNuevo from '$lib/ui/PreferenciasUiNuevo.svelte';
  import { isPermissionGranted } from '@tauri-apps/plugin-notification';
  import { avisosActivos, fijarAvisosActivos, permisoAvisos as pedirPermisoAvisos } from '$lib/servicios/vigilanteAvisos';
  const cuentasClaude = crearServicioCuentasAgente('claude');
  const cuentasAgy = crearServicioCuentasAgente('agy');
  let { ventana = false, categoria }: { ventana?: boolean; categoria?: 'general' | 'apariencia' | 'agentes' } = $props();
  let seleccion = $state<CategoriaAjustes | 'portada'>();
  const inicial = $derived(categoria === 'apariencia' ? 'accesibilidad' : categoria === 'agentes' ? 'agentes' : categoria === 'general' ? 'cuenta' : 'portada');
  const seleccionada = $derived(seleccion ?? inicial);
  let consulta = $state('');
  let teclado = $state(true);
  let cargando = $state(true);
  let errorLectura = $state('');
  let guardando = $state(false);
  const categorias = $derived(buscarAjustes(consulta).filter(c => {
    if (!ventana) return true;
    if (categoria === 'apariencia') return ['accesibilidad', 'estilo'].includes(c.id);
    if (categoria === 'agentes') return c.id === 'agentes';
    return ['cuenta', 'voz', 'avisos'].includes(c.id);
  }));
  const activa = $derived(categorias.find(c => c.id === seleccionada) ?? categorias[0]);
  const inspector = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => !teclado };
  let errorAjuste = $state('');
  let macOS = $state(false);
  let concurrencia = $state<number>();
  let chatNuevo = $state(true);
  let avisos = $state(true);
  let permitidos = $state<boolean | null>(null);
  async function cargar() {
    cargando = true;
    errorLectura = '';
    avisos = avisosActivos();
    const [sistema, limite, permiso, ajusteChatNuevo] = await Promise.allSettled([
      invoke<boolean>('sistema_macos'),
      invoke<number>('concurrencia_fases_global'),
      isPermissionGranted(),
      invoke<boolean>('ajuste_chat_nuevo'),
    ]);
    if (sistema.status === 'fulfilled') macOS = sistema.value;
    if (limite.status === 'fulfilled') concurrencia = limite.value;
    if (permiso.status === 'fulfilled') permitidos = permiso.value;
    if (ajusteChatNuevo.status === 'fulfilled') chatNuevo = ajusteChatNuevo.value;
    if (limite.status === 'rejected' || ajusteChatNuevo.status === 'rejected') errorLectura = 'No se pudieron leer los ajustes de ejecución.';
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
  async function cambiarChatNuevo(event: Event) {
    const control = event.currentTarget as HTMLInputElement;
    const activo = control.checked;
    guardando = true;
    try { await invoke('guardar_ajuste_chat_nuevo', { activo }); chatNuevo = activo; errorAjuste = ''; }
    catch (e) { control.checked = chatNuevo; errorAjuste = String(e); }
    finally { guardando = false; }
  }
</script>

<section class="ajustes panel-aplicacion vista-escritorio" class:en-ventana={ventana} aria-label="Preferencias">
  {#if !ventana}
  <PaginaHerramienta titulo="Ajustes" soloBarra>
    {#snippet controles()}
    <label class="buscar">
      <Icono nombre="buscar" />
      <input type="search" aria-label="Buscar ajustes" placeholder="Buscar ajustes" bind:value={consulta}
        oninput={e => { teclado = true; if (e.currentTarget.value.trim()) seleccion = buscarAjustes(e.currentTarget.value)[0]?.id ?? 'cuenta'; }}
        onkeydown={e => { if (e.key === 'Escape' && consulta) { e.stopPropagation(); consulta = ''; } }} />
    </label>
    {/snippet}
  </PaginaHerramienta>
  {/if}
  <PestanasSeccion etiqueta="Categorías de ajustes" activa={seleccionada === 'portada' ? 'portada' : activa?.id ?? ''}
    seleccionar={(id, e) => { teclado = e.detail === 0; seleccion = id as typeof seleccion; if (id === 'portada') consulta = ''; }}
    secciones={ventana ? [{ filas: categorias }] : [{ filas: [{ id: 'portada', titulo: 'Portada', icono: 'mosaico' }] }, { titulo: 'Preferencias', filas: categorias }]}>
    {#if seleccionada === 'portada'}
      <PaginaHerramienta expandir ocupado={cargando}>
        {#snippet tarjetaEstado()}
          {#if errorLectura}
            <TarjetaEstado nombre="Ajustes de ejecución sin actualizar" activo={false} detalle={errorLectura}>
              {#snippet accion()}<button class="control-vista" onclick={cargar}>Reintentar</button>{/snippet}
            </TarjetaEstado>
          {:else if avisos && permitidos === false}
            <TarjetaEstado nombre="Avisos del sistema" activo={false} detalle="El sistema aún no ha concedido permiso.">
              {#snippet accion()}<button class="control-vista" onclick={async () => { permitidos = await pedirPermisoAvisos(); }}>Solicitar permiso</button>{/snippet}
            </TarjetaEstado>
          {/if}
        {/snippet}
        {#snippet metricas()}
          <TarjetaMetrica etiqueta="Fases simultáneas" valor={concurrencia} />
          <TarjetaMetrica etiqueta="Avisos" valor={cargando ? null : avisos ? 'Activados' : 'Desactivados'} />
          <TarjetaMetrica etiqueta="Tamaño del texto" valor={accesibilidad.texto + ' %'} />
        {/snippet}
        <Tarjeta titulo="Preferencias">
          {#each categoriasAjustes as categoria (categoria.id)}
            <FilaAjuste titulo={categoria.titulo}>
              {#snippet control(id)}<button {id} class="control-vista" onclick={e => { teclado = e.detail === 0; seleccion = categoria.id; }}>Abrir</button>{/snippet}
            </FilaAjuste>
          {/each}
        </Tarjeta>
      </PaginaHerramienta>
    {:else}
      {#if activa}
        {#key activa.id}
          <div class="categoria" in:alternarMovimiento={inspector}>
            <PaginaHerramienta cabeceraLocal titulo={activa.titulo} ocupado={cargando || guardando}>
              {#snippet metricas()}
                {#if activa.id === 'cuenta'}
                  <TarjetaMetrica etiqueta="Sesión" valor={authFde.cargando ? null : authFde.usuario?.nombre || 'Sin sesión'} />
                  <TarjetaMetrica etiqueta="GitHub" valor={authFde.usuario?.github ? '@' + authFde.usuario.github : null} />
                  <TarjetaMetrica etiqueta="Correo" valor={authFde.usuario?.correoPendiente ? 'Por confirmar' : authFde.usuario?.correo ? 'Vinculado' : 'Sin vincular'} />
                {:else if activa.id === 'avisos'}
                  <TarjetaMetrica etiqueta="Avisos" valor={avisos ? 'Activados' : 'Desactivados'} />
                  <TarjetaMetrica etiqueta="Permiso del sistema" valor={permitidos === null ? null : permitidos ? 'Concedido' : 'Sin permiso'} />
                {:else if activa.id === 'agentes'}
                  <TarjetaMetrica etiqueta="Fases simultáneas" valor={concurrencia} />
                {/if}
              {/snippet}
            {#if activa.id === 'cuenta'}
              <Correo escritorio />

            {:else if activa.id === 'accesibilidad'}
              <Accesibilidad />
            {:else if activa.id === 'voz'}
              <Voz />
            {:else if activa.id === 'api_keys'}
              <ApiKeys />
            {:else if activa.id === 'agentes'}
              <RegistroAgentes />
              <Tarjeta><AjustePermisos /></Tarjeta>
              <Tarjeta>
                <FilaAjuste titulo="Fases simultáneas" descripcion="De 1 a 4 fases en ejecución al mismo tiempo.">
                  {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} type="number" min="1" max="4" step="1" value={concurrencia} disabled={cargando || guardando || !!errorLectura} onchange={cambiarConcurrencia} />{/snippet}
                </FilaAjuste>
                <FilaAjuste titulo="Abrir un chat nuevo cuando la conversación crece" descripcion="Codex puede continuar en otro chat al completar un paso del plan.">
                  {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} type="checkbox" role="switch" checked={chatNuevo} disabled={cargando || guardando || !!errorLectura} onchange={cambiarChatNuevo} />{/snippet}
                </FilaAjuste>
                {#if cargando}<CargaEscritorio mensaje="Leyendo la configuración de ejecución…" />{/if}
                {#if errorLectura}<p class="estado-escritorio" role="alert">{errorLectura} <button class="control-vista" onclick={cargar}>Reintentar</button></p>{/if}
                {#if errorAjuste}<p class="estado-escritorio" role="alert">No se pudo guardar el ajuste. {errorAjuste}</p>{/if}
              </Tarjeta>
              <ComoFunciona><p>El límite global se combina con el máximo de cada objetivo. Las cuentas se configuran por proveedor.</p></ComoFunciona>
              {#if !ventana}<Tarjeta><CuentasCodex /></Tarjeta>
              <Tarjeta><CuentasCodex servicio={cuentasClaude} proveedor="claude" titulo="Cuentas de Claude"  /></Tarjeta>
              <Tarjeta><CuentasCodex servicio={cuentasAgy} proveedor="agy" titulo="Cuentas de Gravity" limitacion="Las cuentas pueden compartir la misma sesión." /></Tarjeta>{/if}
            {:else if activa.id === 'avisos'}
              <Tarjeta>
                <FilaAjuste titulo="Mostrar avisos" descripcion="Avisa cuando una fase o un objetivo termine o necesite atención.">
                  {#snippet control(id, ayuda)}<input {id} aria-describedby={ayuda} type="checkbox" role="switch" checked={avisos} onchange={cambiarAvisos} />{/snippet}
                </FilaAjuste>
                {#if cargando}<p class="estado-escritorio" role="status">Comprobando permiso del sistema…</p>
                {:else if permitidos === false}<p class="estado-escritorio">El sistema no ha concedido permiso para avisos. Puedes habilitarlo en los ajustes del sistema.</p>
                {:else if permitidos === null}<p class="estado-escritorio" role="alert">No se pudo comprobar el permiso del sistema. <button class="control-vista" onclick={cargar}>Reintentar</button></p>{/if}
              </Tarjeta>
            {:else if activa.id === 'consumo'}
              <Tarjeta titulo="Uso de agentes">
                <FilaAjuste titulo="Recibos y costos" descripcion="Consulta las llamadas registradas y los tokens informados por cada proveedor.">
                  {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} class="control-vista" onclick={() => irSeccion('consumo')}>Ver consumo</button>{/snippet}
                </FilaAjuste>
              </Tarjeta>
            {:else if activa.id === 'estilo'}
              <PreferenciasUiNuevo />
            {/if}
            </PaginaHerramienta>
          </div>
        {/key}
      {:else}
        <PaginaHerramienta><Tarjeta><EstadoVacio icono="buscar" titulo="Sin ajustes que coincidan" detalle={consulta}>
          <button class="control-vista" onclick={() => { teclado = true; consulta = ''; }}>Limpiar búsqueda</button>
        </EstadoVacio></Tarjeta></PaginaHerramienta>
      {/if}
    {/if}
  </PestanasSeccion>
</section>

<style>
  .ajustes.en-ventana { height:auto; min-height:0; }
  .buscar { display:flex; align-items:center; min-width:0; gap:6px; border:1px solid var(--linea2); border-radius:var(--r-control); padding:0 6px; background:var(--campo); color:var(--txt2); }
  .buscar:has(:focus-visible) { outline:2px solid var(--focus-line); }
  .buscar input { flex:1; min-width:0; height:30px; border:0; background:transparent; color:var(--txt); font:inherit; padding:0; outline:none; }
  .buscar :global(svg) { width:13px; height:13px; flex:none; }
  .categoria { display:block; flex:1; min-height:0; min-width:0; overflow:auto; }
  .ajustes :global(.fila-ajuste + .fila-ajuste) { border-top:1px solid var(--linea); }
  .ajustes input[type="number"] { border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); color:var(--txt); padding:5px 7px; width:66px; }
  .ajustes input[type="checkbox"] { width:17px; height:17px; accent-color:var(--pri); }
</style>
