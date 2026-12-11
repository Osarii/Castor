<script lang="ts">
  import PastillaEstado from '$lib/ui/PastillaEstado.svelte';

  import { alternarMovimiento, relleno } from '$lib/ui/movimiento';
  import { abrirRuta, copiar } from '$lib/shell/menuEntidad';
  import { apps } from '$lib/servicios/apps';
  import {
    accionPrincipalConManifiesto,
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
    <div class="titulo-wrap">
      <h2>{app.nombre}</h2>
      <p class="estado-sub"><PastillaEstado estado={app.claveEstado} texto={app.estadoTexto} /></p>
    </div>
    <button type="button" class="control-vista icono-vista" aria-label="Cerrar inspector" onclick={alCerrar}>×</button>
  </header>

  <div class="accion-principal">
    <button type="button" class="control-vista primaria-vista" use:relleno onclick={pulsarPrincipal}>
      {accion.etiqueta}
    </button>
  </div>

  <dl class="propiedades">
    <dt>Carpeta</dt>
    <dd>
      {#if app.carpeta}
        <span class="ruta seleccionable">{app.carpeta}</span>
        <span class="acciones-ruta">
          <button type="button" class="control-vista" onclick={copiarCarpeta}>Copiar</button>
          <button type="button" class="control-vista" onclick={() => void abrirRuta(app.carpeta, true)}>Mostrar en Finder</button>
        </span>
      {:else}
        <span class="sin-dato">Sin dato</span>
      {/if}
    </dd>
    <dt>Stack</dt>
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
      <button type="button" class="control-vista" disabled={ocupadoSecundaria} onclick={revisarDependencias}>Revisar dependencias</button>
      {#if app.carpeta}
        <button type="button" class="control-vista" disabled={ocupadoSecundaria} onclick={explicarCambios}>Explicar cambios</button>
        <button type="button" class="control-vista" onclick={() => void abrirRuta(app.carpeta, true)}>Abrir carpeta</button>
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
    width: min(360px, 44%);
    min-width: 280px;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    overflow: auto;
    border-inline-start: 1px solid var(--linea);
    background: var(--panel);
  }

  .cabecera {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }

  .titulo-wrap {
    min-width: 0;
  }

  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    color: var(--txt);
    overflow-wrap: anywhere;
  }

  .estado-sub {
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--txt2);
    font-variant-numeric: tabular-nums;
  }

  .accion-principal {
    display: flex;
  }

  .propiedades {
    margin: 0;
    padding: 10px 0;
    border-block: 1px solid var(--linea);
    display: grid;
    grid-template-columns: 64px minmax(0, 1fr);
    gap: 8px 10px;
    font-size: 12px;
  }

  dt {
    color: var(--txt3);
  }

  dd {
    margin: 0;
    color: var(--txt);
    display: grid;
    gap: 6px;
    overflow-wrap: anywhere;
  }

  .ruta {
    font-family: var(--mono);
    font-size: 11px;
    color: var(--txt2);
  }

  .acciones-ruta {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .sin-dato, .nota-sin-carpeta {
    color: var(--txt3);
    font-size: 12px;
    margin: 0;
  }

  .cifra {
    font-variant-numeric: tabular-nums;
  }

  .secundarias {
    display: grid;
    gap: 10px;
  }

  .botones-sec {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .error {
    margin: 0;
    font-size: 12px;
    color: var(--rojo);
  }

  .resultado {
    display: grid;
    gap: 6px;
    padding-top: 10px;
    border-top: 1px solid var(--linea);
    font-size: 12px;
  }

  .resultado-cabecera {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .resultado h3 {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    color: var(--txt);
  }

  .resultado p {
    margin: 0;
    color: var(--txt2);
    line-height: 1.45;
  }

  .resultado ul {
    margin: 0;
    padding-left: 16px;
    display: grid;
    gap: 4px;
    color: var(--txt2);
  }

  .resultado code {
    font-family: var(--mono);
    font-size: 11px;
    overflow-wrap: anywhere;
  }
</style>
