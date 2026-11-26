<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import { etiquetaEmpresario, etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';
  import { tituloCorto } from '$lib/util/tituloCorto';
  import { fde, resumenCifrasFde } from '../estado/fde.svelte';
  import { sesion } from '../estado/sesion.svelte';

  let { onirTab, onabrirTrabajo, onnuevo }: {
    onirTab: (tab: 'inicio' | 'compus' | 'trabajos' | 'avisos' | 'yo') => void;
    onabrirTrabajo: (id: string) => void;
    onnuevo: () => void;
  } = $props();

  const cifras = $derived(resumenCifrasFde());
  const recientes = $derived([...fde.trabajos].sort((a, b) => b.actualizado.localeCompare(a.actualizado)).slice(0, 3));
  const primerNombre = $derived(sesion.perfil?.nombre.trim().split(' ')[0] || '');
</script>

<div class="inicio-fde">
  <header class="cabecera">
    <span class="logo" aria-label="Castor"><Logo /></span>
    <div class="acciones">
      <button type="button" class="redondo" aria-label="Nuevo trabajo" onclick={onnuevo}><Icono nombre="mas" /></button>
      <button type="button" class="avatar" aria-label="Abrir cuenta" onclick={() => onirTab('yo')}><Icono nombre="usuario" /></button>
    </div>
  </header>

  <h1 class="movil-h1">Bienvenido de nuevo{primerNombre ? `, ${primerNombre}` : ''}.</h1>

  <section class="resumen" aria-label="Resumen de trabajos">
    <button type="button" class="principal" onclick={() => onirTab('trabajos')}>
      <strong>{cifras.activos}</strong><span>trabajos activos</span><Icono nombre="sig" />
    </button>
    <div class="dos-cifras">
      <button type="button" onclick={() => onirTab('avisos')}><strong class="acento">{cifras.esperando}</strong><span>esperan tu respuesta</span></button>
      <button type="button" onclick={() => onirTab('trabajos')}><strong>{cifras.terminados}</strong><span>terminados</span></button>
    </div>
  </section>

  <section>
    <h2>Trabajos recientes</h2>
    <div class="grupo">
      {#if fde.cargando}
        <p class="vacio">Cargando trabajos…</p>
      {:else if recientes.length === 0}
        <p class="vacio">Todavía no hay trabajos.</p>
      {:else}
        {#each recientes as trabajo (trabajo.id)}
          <button type="button" class="fila" onclick={() => onabrirTrabajo(trabajo.id)}>
            <span class="inicial" aria-hidden="true">{(trabajo.empresario_negocio || trabajo.titulo).charAt(0).toUpperCase()}</span>
            <span class="texto"><strong>{etiquetaEmpresario(trabajo.empresario_nombre, trabajo.empresario_negocio)}</strong><small>{tituloCorto(trabajo.titulo) || trabajo.titulo} · {etiquetaEstadoTrabajo(trabajo.estado)}</small></span>
            <Icono nombre="sig" />
          </button>
        {/each}
      {/if}
    </div>
  </section>

  <section>
    <h2>Dispositivos</h2>
    <div class="grupo">
      {#if fde.dispositivos.length === 0}
        <button type="button" class="fila" onclick={() => onirTab('compus')}><span class="compu"><Icono nombre="portatil" /></span><span class="texto"><strong>Sin dispositivos vinculados</strong><small>Ver dispositivos</small></span><Icono nombre="sig" /></button>
      {:else}
        {#each fde.dispositivos.slice(0, 2) as dispositivo (dispositivo.id)}
          <button type="button" class="fila" onclick={() => onirTab('compus')}><span class="compu"><Icono nombre="portatil" /></span><span class="texto"><strong>{dispositivo.nombre}</strong><small>Dispositivo vinculado</small></span><Icono nombre="sig" /></button>
        {/each}
      {/if}
    </div>
  </section>
</div>

<style>
  .inicio-fde { display: grid; gap: 18px; }
  .cabecera, .acciones { display: flex; align-items: center; justify-content: space-between; gap: 9px; }
  .logo { display: block; width: 44px; height: 44px; }
  .redondo, .avatar { width: 44px; height: 44px; border-radius: 50%; background: var(--m-elevado); display: grid; place-items: center; }
  .avatar { background: var(--m-caja); color: var(--m-acento); }
  .resumen, .grupo { background: var(--m-caja); border-radius: 18px; overflow: hidden; }
  .principal { width: 100%; min-height: 76px; padding: 12px 16px; display: flex; align-items: center; gap: 13px; text-align: left; }
  .principal strong { font-size: 1.875rem; font-weight: 600; }
  .principal span { flex: 1; color: var(--m-suave); font-size: 0.8125rem; }
  .dos-cifras { display: grid; grid-template-columns: 1fr 1fr; border-top: 1px solid var(--m-linea); }
  .dos-cifras button { padding: 12px 16px; display: grid; gap: 2px; text-align: left; }
  .dos-cifras button + button { border-left: 1px solid var(--m-linea); }
  .dos-cifras strong { font-size: 1.25rem; font-weight: 600; }
  .dos-cifras .acento { color: var(--m-acento); }
  .dos-cifras span { color: var(--m-suave); font-size: 0.75rem; }
  h2 { margin: 0 0 9px 4px; font-size: 1.0625rem; font-weight: 600; }
  .fila { width: 100%; min-height: 64px; padding: 10px 14px; display: flex; align-items: center; gap: 12px; text-align: left; }
  .fila + .fila { border-top: 1px solid var(--m-linea); }
  .fila > :global(.ic) { color: var(--m-suave); }
  .inicial, .compu { width: 38px; height: 38px; flex: none; border-radius: 11px; background: var(--pri); color: var(--sobre-pri); display: grid; place-items: center; font-weight: 600; }
  .compu { background: var(--m-elevado); color: var(--m-texto); }
  .texto { min-width: 0; flex: 1; display: grid; gap: 3px; }
  .texto strong, .texto small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .texto strong { font-size: 0.875rem; font-weight: 600; }
  .texto small, .vacio { color: var(--m-suave); font-size: 0.75rem; }
  .vacio { margin: 0; padding: 18px 14px; }
</style>
