<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, tick } from 'svelte';
  import { supabase } from '$lib/supabase';
  import { normalizarErrorServidor } from '$lib/estado/servidor';
  import { iniciarGithub } from '$lib/servicios/githubEscritorio';
  import { modalNativo } from '$lib/ui/transicion';
  import { apertura, alternarMovimiento, cambio, relleno } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { agentesAnalisis, analizarImportado, registrarImportado, type OpcionAnalisis } from './estadoImportacion.svelte';
  import BarraClonado from './BarraClonado.svelte';
  import { progresoGit, urlGithub, type Colision, type Destino, type ProyectoImportado, type ResultadoImportacion, type TipoOrigen } from './importacionModelo';

  let { alCerrar }: { alCerrar: () => void } = $props();
  let tipo = $state<TipoOrigen>('github');
  let url = $state('');
  let carpeta = $state('');
  let agentes = $state<OpcionAnalisis[]>([]);
  let agente = $state('');
  let consultando = $state(true);
  let errorAgentes = $state('');
  let error = $state('');
  let errorOrigen = $state('');
  let progreso = $state('');
  const clonacion = $derived(progresoGit(progreso));
  let etapa = $state<'edicion' | 'clonando' | 'registrando' | 'autorizando'>('edicion');
  let operacion = '';
  let controlOAuth: AbortController | undefined;
  let cancelable = $state(false);
  let cancelando = $state(false);
  let conflicto = $state<Colision>();
  let preparado = $state<ProyectoImportado>();
  let campoUrl = $state<HTMLInputElement>();
  let botonCarpeta = $state<HTMLButtonElement>();
  let viva = true;

  async function cargarAgentes() {
    consultando = true;
    errorAgentes = '';
    try {
      agentes = await agentesAnalisis();
      agente = agentes[0]?.id ?? '';
    } catch { errorAgentes = 'No se pudieron consultar los agentes.'; }
    finally { consultando = false; }
  }

  onMount(() => {
    void cargarAgentes();
    void tick().then(() => campoUrl?.focus());
    return () => {
      viva = false;
      controlOAuth?.abort();
      if (operacion) void invoke('cancelar_importacion', { operacion }).catch(() => {});
    };
  });

  function cambiarOrigen() {
    conflicto = undefined;
    preparado = undefined;
    error = errorOrigen = '';
    void tick().then(() => tipo === 'github' ? campoUrl?.focus() : botonCarpeta?.focus());
  }

  async function elegirCarpeta() {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const elegida = await open({ directory: true, multiple: false, title: 'Elegir la carpeta del proyecto' });
      if (typeof elegida === 'string') { carpeta = elegida; errorOrigen = ''; conflicto = undefined; }
    } catch (e) { errorOrigen = String(e); }
  }

  async function cancelar() {
    if (etapa === 'autorizando') { controlOAuth?.abort(); return; }
    if (etapa !== 'clonando' || !cancelable || cancelando) return;
    cancelando = true;
    try { await invoke('cancelar_importacion', { operacion }); }
    catch (e) { cancelando = false; error = String(e); }
  }

  function cerrar() {
    if (etapa === 'edicion') alCerrar();
    else void cancelar();
  }

  async function autorizarGithub() {
    controlOAuth = new AbortController();
    etapa = 'autorizando';
    error = '';
    try {
      await iniciarGithub(controlOAuth.signal, () => {}, true);
      progreso = 'Sesión de GitHub actualizada. Vuelve a intentar la importación.';
    } catch (e) { if (!controlOAuth.signal.aborted) error = String(e); }
    finally { controlOAuth = undefined; etapa = 'edicion'; }
  }

  async function importar(destino: Destino = 'predeterminado') {
    if (etapa !== 'edicion') return;
    const elegido = agentes.find(a => a.id === agente);
    if (!elegido) return;
    const valor = tipo === 'github' ? urlGithub(url) : carpeta;
    if (!valor) {
      errorOrigen = tipo === 'github' ? 'Usa https://github.com/dueño/repositorio o su forma .git.' : 'Elige una carpeta del proyecto.';
      if (tipo === 'github') campoUrl?.focus();
      else botonCarpeta?.focus();
      return;
    }
    let desuscribir: (() => void) | undefined;
    error = errorOrigen = '';
    conflicto = undefined;
    try {
      if (!preparado) {
        etapa = 'clonando';
        progreso = 'Preparando la importación…';
        operacion = crypto.randomUUID();
        const { listen } = await import('@tauri-apps/api/event');
        desuscribir = await listen<{ operacion: string; texto: string }>('importacion:progreso', ({ payload }) => {
          if (payload.operacion !== operacion) return;
          progreso = payload.texto;
          cancelable = true;
        });
        const sesion = tipo === 'github' ? (await supabase?.auth.getSession())?.data.session : null;
        if (!viva) return;
        const token = sesion?.user.app_metadata.provider === 'github' ? sesion.provider_token ?? null : null;
        const resultado = await invoke<ResultadoImportacion>('importar_proyecto', { operacion, origen: { tipo, valor: tipo === 'github' ? url.trim() : valor }, destino, token });
        if (resultado.estado === 'existe') { conflicto = resultado; progreso = ''; return; }
        const { label: nombre, repo_root: repo, ...datos } = resultado.proyecto;
        preparado = { ...datos, nombre, repo };
      }
      if (!viva) return;
      etapa = 'registrando';
      progreso = 'Registrando el proyecto en Quimera…';
      const proyecto = await registrarImportado(preparado);
      alCerrar();
      void analizarImportado(proyecto.id, elegido);
    } catch (e) {
      if (!cancelando) {
        const mensaje = normalizarErrorServidor(e).mensaje;
        if (mensaje.startsWith('Usa una URL')) errorOrigen = mensaje;
        else error = mensaje;
      }
      progreso = cancelando ? 'Importación cancelada.' : '';
    } finally {
      desuscribir?.();
      operacion = '';
      cancelable = cancelando = false;
      etapa = 'edicion';
    }
  }
</script>

<dialog class="hoja vista-escritorio" aria-labelledby="titulo-importacion" aria-modal="true"
  use:modalNativo oncancel={e => { e.preventDefault(); cerrar(); }}
  transition:alternarMovimiento={{ ...apertura, dur: .14, durSalida: .12, durReducida: 0 }}>
  <form onsubmit={e => { e.preventDefault(); void importar(); }}>
    <header><h2 id="titulo-importacion">Agregar proyecto existente</h2></header>
    <div class="campos">
      <fieldset disabled={etapa !== 'edicion' || !!preparado}>
        <legend>Origen</legend>
        <label><input type="radio" name="origen" value="github" bind:group={tipo} onchange={cambiarOrigen} /> Desde GitHub</label>
        <label><input type="radio" name="origen" value="carpeta" bind:group={tipo} onchange={cambiarOrigen} /> Desde una carpeta</label>
      </fieldset>
      {#if tipo === 'github'}
        <label for="url-importacion">URL del repositorio</label>
        <input class="control-vista" id="url-importacion" name="repositorio" type="text" inputmode="url" spellcheck="false"
          bind:this={campoUrl} bind:value={url} oninput={() => { conflicto = undefined; errorOrigen = ''; }}
          aria-invalid={!!errorOrigen} aria-describedby={errorOrigen ? 'error-origen' : undefined} disabled={etapa !== 'edicion' || !!preparado} />
      {:else}
        <button class="control-vista" type="button" bind:this={botonCarpeta} onclick={elegirCarpeta}
          aria-describedby={errorOrigen ? 'error-origen' : undefined} disabled={etapa !== 'edicion' || !!preparado}>Elegir carpeta…</button>
        <p class="ruta seleccionable">{carpeta || 'Sin carpeta seleccionada'}</p>
      {/if}
      {#if errorOrigen}<p class="fallo seleccionable" id="error-origen" role="alert">{errorOrigen}</p>{/if}
      <label for="agente-importacion">Agente para el análisis</label>
      <select class="selector-agente" id="agente-importacion" bind:value={agente} disabled={etapa !== 'edicion' || !agentes.length}>
        {#each agentes as opcion (opcion.id)}<option value={opcion.id}>{opcion.nombre}</option>
        {:else}<option value="">{consultando ? 'Consultando agentes…' : 'Sin agente disponible'}</option>{/each}
      </select>
      {#if !consultando && !agentes.length}
        <p>{errorAgentes || 'Conecta una cuenta de agente en Ajustes para analizar proyectos.'}</p>
        <button class="control-vista" type="button" onclick={cargarAgentes}>Volver a consultar</button>
      {/if}
      {#if conflicto}
        <div class="conflicto">
          <p>Ya existe una carpeta de importación.</p>
          <p class="ruta seleccionable">{conflicto.ruta}</p>
          {#if !conflicto.utilizable}<p>La carpeta existente no está disponible como copia de este proyecto.</p>{/if}
        </div>
      {/if}
      {#if etapa === 'clonando' && tipo === 'github'}
        <div class="clonacion">
          <div>
            <BarraClonado {...clonacion} />
            <p class="progreso"><span role="status">{cancelando ? 'Cancelando importación…' : clonacion.etapa}</span>{#if !cancelando && clonacion.porcentaje !== undefined} · {clonacion.porcentaje} %{/if}</p>
          </div>
          <button class="control-vista" type="button" onclick={cerrar} disabled={!cancelable || cancelando}>Cancelar</button>
        </div>
      {:else if progreso}<p class="progreso" role="status"><span use:cambio={{ valor: progreso }}>{progreso}</span></p>{/if}
      {#if error}
        <p class="fallo seleccionable" role="alert">{error}</p>
        {#if tipo === 'github' && error.includes('acceso')}
          <p>GitHub solicita permiso de lectura y escritura sobre los repositorios accesibles para tu cuenta. Quimera usa esta autorización para clonar.</p>
          <button class="control-vista" type="button" onclick={autorizarGithub}>Autorizar repositorios privados…</button>
        {/if}
      {/if}
    </div>
    {#if etapa !== 'clonando' || tipo !== 'github'}<footer>
      <button class="control-vista" type="button" onclick={cerrar}
        disabled={etapa === 'registrando' || (etapa === 'clonando' && (!cancelable || cancelando))}>Cancelar</button>
      {#if conflicto}
        {#if conflicto.utilizable}
          <button class="control-vista" type="button" onclick={() => importar('alterno')}>Crear otra copia</button>
          <button class="control-vista primaria-vista" use:relleno type="button" onclick={() => importar('existente')}><EtiquetaRodante>Usar la copia existente</EtiquetaRodante></button>
        {:else}
          <button class="control-vista primaria-vista" use:relleno type="button" onclick={() => importar('alterno')}><EtiquetaRodante>Crear otra copia</EtiquetaRodante></button>
        {/if}
      {:else}
        <button class="control-vista primaria-vista" use:relleno type="submit" disabled={etapa !== 'edicion' || !agente}>
          <EtiquetaRodante>{preparado ? 'Reintentar registro' : 'Agregar y analizar'}</EtiquetaRodante>
        </button>
      {/if}
    </footer>{/if}
  </form>
</dialog>

<style>
  .hoja { inset:52px 0 auto; width:min(510px, calc(100% - 28px)); max-height:calc(100dvh - 68px);
    margin:0 auto; border:1px solid var(--linea); border-radius:0 0 10px 10px; padding:0;
    background:var(--panel); color:var(--txt); font-size:13px; }
  .hoja::backdrop { background:var(--velo-escritorio); }
  header, footer { padding:12px 16px; }
  header { border-bottom:1px solid var(--linea); }
  h2 { margin:0; font-size:16px; }
  .campos { padding:12px 16px; display:grid; justify-items:start; gap:8px; }
  fieldset { display:flex; flex-wrap:wrap; gap:16px; margin:0 0 4px; border:0; padding:0; }
  legend { padding:0; margin-bottom:6px; font-size:12px; color:var(--txt2); }
  label { display:flex; align-items:center; gap:5px; }
  #url-importacion { width:100%; }
  .selector-agente { appearance:auto; -webkit-appearance:menulist; background-image:none; padding:2px 6px; font:inherit; }
  p { margin:0; color:var(--txt2); }
  .ruta, .progreso, .conflicto { font-size:12px; overflow-wrap:anywhere; font-variant-numeric:tabular-nums; }
  .clonacion { display:grid; grid-template-columns:minmax(0, 1fr) auto; align-items:center; gap:12px; width:100%; padding-block:8px; }
  .clonacion p { margin-top:5px; }
  .conflicto { border-top:1px solid var(--linea); padding-top:8px; width:100%; }
  .fallo { color:var(--atn); }
  footer { display:flex; flex-wrap:wrap; justify-content:flex-end; gap:8px; border-top:1px solid var(--linea); }
</style>
