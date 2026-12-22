<script lang="ts">
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';

  import { alternarMovimiento } from '$lib/ui/movimiento';
  import { abrirRuta, copiar } from '$lib/shell/menuEntidad';
  import { apps } from '$lib/servicios/apps';
  import {
    accionPrincipalConManifiesto, etiquetaAccionApp, estadoVisibleApp, tonoApp,
    TIPOS_DEPENDENCIAS,
    type AccionPrincipalApp,
    type FilaApp,
  } from './appsVistaModelo';
  import PermitirDependencias from './PermitirDependencias.svelte';
  import ProbarApp from './ProbarApp.svelte';

  let {
    app,
    solicitudPrueba = 0,
    revisionDependencias = '',
    alEjecutarPrincipal,
    alCerrar,
  }: {
    app: FilaApp;
    solicitudPrueba?: number;
    revisionDependencias?: string;
    alEjecutarPrincipal: (accion: AccionPrincipalApp) => void;
    alCerrar: () => void;
  } = $props();

  let commitDependencias = $state('');
  let tieneManifiesto = $state(false);
  let tipoManifiesto = $state('');
  let tipoDependencias = $state('web-servidor');
  let solicitudLocal = $state(0);
  let avisoCopia = $state('');
  let ocupadoSecundaria = $state(false);
  let errorSecundaria = $state('');
  let dependencias = $state<{ mensaje: string; dependencias: { nombre: string; presente: boolean; recomendado: boolean; ayuda?: string }[] } | null>(null);
  let cambios = $state<{ resumen: string; archivos?: string[] } | null>(null);

  const accion = $derived(accionPrincipalConManifiesto(app, tieneManifiesto));
  const solicitudEfectiva = $derived(solicitudPrueba + solicitudLocal);
  const stackVisible = $derived(app.tipoOStack || tipoManifiesto || 'Sin dato');

  $effect(() => {
    void app.id;
    commitDependencias = '';
    tieneManifiesto = false;
    tipoManifiesto = '';
    tipoDependencias = app.tipoDoctor;
    dependencias = null;
    cambios = null;
    errorSecundaria = '';
    avisoCopia = '';
  });

  const movimientoPanel = () => ({
    habilitado: () => !document.activeElement?.matches(':focus-visible'),
    vars: { x: 8, opacidad: .65 },
    dur: .14,
    durSalida: .14,
    durReducida: 0,
  });

  function pulsarPrincipal() {
    if (accion.id === 'probar') {
      solicitudLocal += 1;
      return;
    }
    alEjecutarPrincipal(accion);
  }

  async function copiarCarpeta(evento: MouseEvent & { currentTarget: HTMLButtonElement }) {
    avisoCopia = '';
    if (app.carpeta && await copiar(app.carpeta, evento.currentTarget)) {
      avisoCopia = 'Ruta copiada al portapapeles.';
    }
  }

  async function revisarDependencias() {
    ocupadoSecundaria = true;
    errorSecundaria = '';
    try {
      dependencias = await apps('doctor', { tipo: tipoDependencias });
    } catch (e) {
      errorSecundaria = e instanceof Error ? e.message : typeof e === 'string' ? e : 'No se pudieron revisar las dependencias.';
    } finally {
      ocupadoSecundaria = false;
    }
  }

  async function explicarCambios() {
    if (!app.carpeta) return;
    ocupadoSecundaria = true;
    errorSecundaria = '';
    try {
      cambios = await apps('explicar', { repo: app.carpeta });
    } catch (e) {
      errorSecundaria = e instanceof Error ? e.message : typeof e === 'string' ? e : 'No se pudieron resumir los cambios.';
    } finally {
      ocupadoSecundaria = false;
    }
  }
</script>

<aside class="inspector-app" aria-label={`Detalles de ${app.nombre}`} transition:alternarMovimiento={movimientoPanel()}>
  <header class="cabecera">
    <FiguraProyecto lados={app.lados} tamano={42} />
    <div class="titulo-wrap">
      <h2>{app.nombre}</h2>
      <p class="estado-sub" data-tono={tonoApp[app.claveEstado]}>{estadoVisibleApp(app)}</p>
    </div>
    <BotonPagina variante="discreto" tamano="fila" aria-label="Cerrar inspector" onclick={alCerrar}>×</BotonPagina>
  </header>

  <div class="accion-principal">
    <BotonPagina tamano="fila" onclick={pulsarPrincipal}>{etiquetaAccionApp(app, accion)}</BotonPagina>
  </div>

  <dl class="propiedades">
    <dt>Carpeta</dt>
    <dd>
      {#if app.carpeta}
        <span class="ruta seleccionable">{app.carpeta}</span>
        <span class="acciones-ruta">
          <BotonPagina variante="suave" tamano="fila" onclick={copiarCarpeta}>Copiar</BotonPagina>
          <BotonPagina variante="suave" tamano="fila" onclick={() => void abrirRuta(app.carpeta, true)}>Mostrar en Finder</BotonPagina>
        </span>
      {:else}
        <span class="sin-dato">Sin dato</span>
      {/if}
    </dd>
    <dt>Tecnología</dt>
    <dd class="seleccionable">{stackVisible}</dd>
    <dt>Fases</dt>
    <dd class="cifra">{app.fasesResumen}</dd>
  </dl>

  {#if app.carpeta}
    {#key app.carpeta}
      <PermitirDependencias repo={app.carpeta} revision={revisionDependencias} alAprobar={commit => commitDependencias = commit} />
    {/key}
    <ProbarApp
      repo={app.carpeta}
      revision={`${revisionDependencias}:${commitDependencias}`}
      solicitudPrueba={solicitudEfectiva}
      alCambiarManifiesto={(disponible, tipo) => {
        tieneManifiesto = disponible;
        tipoManifiesto = tipo ?? '';
        if (tipo) tipoDependencias = tipo;
      }}
    />
  {:else}
    <p class="nota-sin-carpeta">Esta app todavía no tiene una carpeta registrada.</p>
  {/if}

  <section class="secundarias" aria-label="Acciones de la app">
    <div class="botones-sec">
      <BotonPagina variante="suave" tamano="fila" disabled={ocupadoSecundaria} onclick={revisarDependencias}>Revisar dependencias</BotonPagina>
      {#if app.carpeta}
        <BotonPagina variante="suave" tamano="fila" disabled={ocupadoSecundaria} onclick={explicarCambios}>Explicar cambios</BotonPagina>
        <BotonPagina variante="suave" tamano="fila" onclick={() => void abrirRuta(app.carpeta, true)}>Abrir carpeta</BotonPagina>
      {/if}
    </div>

    {#if errorSecundaria}
      <p class="error" role="alert">{errorSecundaria}</p>
    {/if}

    {#if dependencias}
      <div class="resultado">
        <div class="resultado-cabecera">
          <h3>Revisar dependencias</h3>
          <select aria-label="Tipo para revisar dependencias" bind:value={tipoDependencias} onchange={revisarDependencias}>
            {#each TIPOS_DEPENDENCIAS as t (t.id)}
              <option value={t.id}>{t.nombre}</option>
            {/each}
          </select>
        </div>
        <p>{dependencias.mensaje}</p>
        <ul>
          {#each dependencias.dependencias as d (d.nombre)}
            <li>
              <strong>{d.nombre}</strong>: {d.presente ? 'disponible' : d.recomendado ? 'falta' : 'opcional'}
              {#if !d.presente && d.recomendado && d.ayuda}<p>{d.ayuda}</p>{/if}
            </li>
          {/each}
        </ul>
      </div>
    {/if}

    {#if cambios}
      <div class="resultado">
        <h3>Explicar cambios</h3>
        <p class="seleccionable">{cambios.resumen}</p>
        {#if cambios.archivos?.length}
          <ul>
            {#each cambios.archivos as archivo (archivo)}
              <li><code class="seleccionable">{archivo}</code></li>
            {/each}
          </ul>
        {/if}
      </div>
    {/if}
  </section>

  <span class="solo-lectores" role="status">{avisoCopia}</span>
</aside>

<style>
  .inspector-app {
    box-sizing:border-box;
    width:clamp(330px,42%,460px);
    flex:none;
    display:flex;
    flex-direction:column;
    gap:22px;
    padding:clamp(18px,2.6cqi,32px);
    overflow:auto;
    overflow-wrap:anywhere;
    background:var(--hoy-fila);
  }
  .cabecera { display:grid; grid-template-columns:42px minmax(0,1fr) auto; align-items:start; gap:12px; }
  h2 { margin:0; font:700 clamp(26px,3cqi,36px)/1.04 var(--titulo); color:var(--hoy-titulo); }
  .estado-sub { margin:6px 0 0; font-size:14px; color:var(--txt2); }
  .estado-sub[data-tono='trabaja'] { color:var(--hoy-verde); }
  .estado-sub[data-tono='atencion'], .estado-sub[data-tono='error'] { color:var(--hoy-rojo-texto); }
  .accion-principal, .acciones-ruta, .botones-sec { display:flex; flex-wrap:wrap; gap:6px; }
  .propiedades { margin:0; display:grid; grid-template-columns:auto minmax(0,1fr); gap:10px 14px; font-size:14px; }
  dt { color:var(--txt2); }
  dd { margin:0; display:grid; gap:8px; min-width:0; }
  .ruta, .resultado code { font:12px/1.45 var(--mono); }
  .sin-dato, .nota-sin-carpeta { color:var(--txt2); font-size:14px; margin:0; }
  .cifra { font-variant-numeric:tabular-nums; }
  .secundarias, .resultado, .resultado ul { display:grid; gap:10px; }
  .error { margin:0; font-size:14px; color:var(--hoy-rojo-texto); }
  .resultado { font-size:14px; }
  .resultado-cabecera { display:flex; flex-wrap:wrap; align-items:center; gap:8px; }
  .resultado h3 { margin:0; font:700 21px var(--titulo); color:var(--hoy-titulo); }
  .resultado p, .resultado ul { margin:0; color:var(--txt2); line-height:1.45; }
  .resultado ul { padding-inline-start:18px; }
  .resultado select { max-width:100%; }
  @container apps (max-width:620px) {
    .inspector-app { width:52%; }
  }
  @container apps (max-width:470px) {
    .inspector-app { width:100%; }
  }
</style>
