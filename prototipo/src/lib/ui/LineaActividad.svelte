<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import type { GrupoActividad, PasoLineaActividad } from '$lib/servicios/vistaCambios';

  interface Props {
    grupos: GrupoActividad[];
    titulo?: string;
    vacioTexto?: string;
  }

  let {
    grupos,
    titulo = 'Actividad',
    vacioTexto = 'Sin actividad registrada',
  }: Props = $props();

  let gruposAbiertos = $state<Record<string, boolean>>({});
  let pasosAbiertos = $state<Record<string, boolean>>({});
  // Solo los últimos pasos: una corrida larga no debe seguir agrandando la pantalla.
  const RECIENTES = 25;
  let verAnteriores = $state(false);

  function estaGrupoAbierto(grupo: GrupoActividad): boolean {
    return gruposAbiertos[grupo.id] ?? (grupo.abiertoInicial ?? true);
  }

  function alternarGrupo(grupo: GrupoActividad) {
    gruposAbiertos[grupo.id] = !estaGrupoAbierto(grupo);
  }

  function tieneCuerpo(paso: PasoLineaActividad): boolean {
    return Boolean(paso.cuerpo || paso.comando || (paso.lineasDiff && paso.lineasDiff.length > 0));
  }

  function alternarPaso(id: string) {
    pasosAbiertos[id] = !pasosAbiertos[id];
  }

  function formatearDuracion(ms?: number): string {
    if (ms === undefined || ms < 0) return '';
    if (ms < 1000) return `${ms} ms`;
    return `${(ms / 1000).toFixed(1)} s`;
  }

  function etiquetaTipo(tipo: string): string {
    switch (tipo) {
      case 'exec': return 'Terminal';
      case 'read': return 'Lectura';
      case 'write':
      case 'edit':
      case 'patch': return 'Edición';
      case 'search':
      case 'fetch': return 'Búsqueda';
      case 'web': return 'Web';
      case 'pensamiento': return 'Pensamiento';
      case 'salida': return 'Salida';
      case 'fin': return 'Fin';
      case 'texto': return 'Texto';
      default: return tipo;
    }
  }
</script>

<section class="tarjeta linea-actividad" aria-label={titulo}>
  {#if grupos.length === 0}
    <div class="vacio-act">{vacioTexto}</div>
  {:else}
    {#each grupos as grupo (grupo.id)}
      {@const abierto = estaGrupoAbierto(grupo)}
      <div class="grupo">
        <button
          type="button"
          class="grupo-cabeza"
          aria-expanded={abierto}
          aria-controls="grupo-cuerpo-{grupo.id}"
          onclick={() => alternarGrupo(grupo)}
        >
          <span class="flecha" class:abierta={abierto}>
            <Icono nombre="sig" clase="ic-chica" />
          </span>
          {#if grupo.etiqueta}
            <span class="etiqueta-grupo">{grupo.etiqueta}</span>
          {/if}
          <span class="resumen-grupo">{grupo.resumen}</span>
          <span class="conteo-pasos mono">
            {grupo.pasos.length} {grupo.pasos.length === 1 ? 'paso' : 'pasos'}
          </span>
        </button>

        {#if abierto}
          {@const visibles = verAnteriores ? grupo.pasos : grupo.pasos.slice(-RECIENTES)}
          {#if visibles.length < grupo.pasos.length}
            <button type="button" class="b chico fantasma" onclick={() => (verAnteriores = true)}>Ver {grupo.pasos.length - visibles.length} pasos anteriores</button>
          {/if}
          <ol transition:suave={{ soloOpacidad:true }} id="grupo-cuerpo-{grupo.id}" class="arbol">
            {#each visibles as paso, idx (paso.id)}
              {@const esUltimo = idx === visibles.length - 1}
              {@const desplegable = tieneCuerpo(paso)}
              {@const pasoAbierto = Boolean(pasosAbiertos[paso.id])}
              <li class="nodo" class:fallo={paso.fallo} class:curso={paso.enCurso}>
                <div class="riel" aria-hidden="true">
                  <svg class="riel-svg" viewBox="0 0 24 32" preserveAspectRatio="none">
                    {#if idx > 0}
                      <line x1="12" y1="0" x2="12" y2="14" class="trazo" />
                    {/if}
                    {#if !esUltimo || pasoAbierto}
                      <line x1="12" y1="18" x2="12" y2="32" class="trazo" />
                    {/if}
                    <path d="M12 16 H22" class="trazo" />
                    <circle cx="12" cy="16" r="3.5" class="punto" />
                  </svg>
                  {#if !esUltimo}
                    <span class="linea-ext"></span>
                  {/if}
                </div>

                <div class="contenido-paso">
                  {#if desplegable}
                    <button
                      type="button"
                      class="paso-cabeza desplegable"
                      aria-expanded={pasoAbierto}
                      aria-controls="paso-cuerpo-{paso.id}"
                      onclick={() => alternarPaso(paso.id)}
                    >
                      <span class="flecha" class:abierta={pasoAbierto}>
                        <Icono nombre="sig" clase="ic-chica" />
                      </span>
                      <span class="tipo-pill">{etiquetaTipo(paso.tipo)}</span>
                      <span class="paso-titulo">{paso.titulo}</span>
                      {#if paso.ruta}
                        <span class="paso-ruta mono">{paso.ruta}</span>
                      {:else if paso.subtitulo}
                        <span class="paso-sub">{paso.subtitulo}</span>
                      {/if}
                      <span class="paso-meta mono">
                        {#if paso.fallo}
                          <span class="badge-fallo">Falló</span>
                        {/if}
                        {#if paso.duracionMs !== undefined}
                          <span>{formatearDuracion(paso.duracionMs)}</span>
                        {/if}
                      </span>
                    </button>
                  {:else}
                    <div class="paso-cabeza">
                      <span class="tipo-pill">{etiquetaTipo(paso.tipo)}</span>
                      <span class="paso-titulo">{paso.titulo}</span>
                      {#if paso.ruta}
                        <span class="paso-ruta mono">{paso.ruta}</span>
                      {:else if paso.subtitulo}
                        <span class="paso-sub">{paso.subtitulo}</span>
                      {/if}
                      <span class="paso-meta mono">
                        {#if paso.fallo}
                          <span class="badge-fallo">Falló</span>
                        {/if}
                        {#if paso.duracionMs !== undefined}
                          <span>{formatearDuracion(paso.duracionMs)}</span>
                        {/if}
                      </span>
                    </div>
                  {/if}

                  {#if desplegable && pasoAbierto}
                    <div transition:suave id="paso-cuerpo-{paso.id}" class="paso-cuerpo cuerpo-{paso.cuerpoTipo ?? 'texto'}">
                      {#if paso.cuerpoTipo === 'terminal'}
                        {#if paso.comando}
                          <div class="cmd mono">
                            <span class="prompt-signo">$</span>
                            <span>{paso.comando}</span>
                            {#if paso.codigoSalida !== undefined}
                              <span class="salida" class:error={paso.codigoSalida !== 0}>
                                código {paso.codigoSalida}
                              </span>
                            {/if}
                          </div>
                        {/if}
                        {#if paso.cuerpo}
                          <pre class="bloque-pre mono">{paso.cuerpo}</pre>
                        {/if}
                      {:else if paso.cuerpoTipo === 'diff' && paso.lineasDiff?.length}
                        <div class="mini-diff mono">
                          {#each paso.lineasDiff as l, i (i)}
                            <div class="md-linea tipo-{l.tipo}">
                              <span class="md-signo">
                                {l.tipo === 'agregada' ? '+' : l.tipo === 'quitada' ? '−' : ' '}
                              </span>
                              <span class="md-txt">{l.contenido}</span>
                            </div>
                          {/each}
                        </div>
                      {:else if paso.cuerpoTipo === 'codigo' && paso.cuerpo}
                        <div class="codigo-bloque mono">
                          {#each paso.cuerpo.split('\n') as linea, num}
                            <div class="cod-linea">
                              <span class="cod-num">{num + 1}</span>
                              <span class="cod-txt">{linea}</span>
                            </div>
                          {/each}
                        </div>
                      {:else if paso.cuerpoTipo === 'pensamiento' && paso.cuerpo}
                        <p class="pensamiento-txt">{paso.cuerpo}</p>
                      {:else if paso.cuerpo}
                        <pre class="bloque-pre mono">{paso.cuerpo}</pre>
                      {/if}
                    </div>
                  {/if}
                </div>
              </li>
            {/each}
          </ol>
        {/if}
      </div>
    {/each}
  {/if}
</section>

<style>
  /* Sólido y con capa propia: desplazar el código no repinta el cristal de debajo. */
  .bloque-pre, .mini-diff, .codigo-bloque { background:var(--bg); transform:translateZ(0); contain:paint; overscroll-behavior:contain; }
  .nodo { contain:layout style; }
  .linea-actividad {
    background:var(--bg);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .grupo + .grupo {
    border-top: 1px solid var(--linea);
  }

  .grupo-cabeza {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 9px 12px;
    text-align: left;
    transition:none;
  }

  .grupo-cabeza:hover {
    background: var(--hover);
  }

  .flecha {
    display: inline-flex;
    align-items: center;
    color: var(--txt3);
    transition: transform var(--t-rapido) var(--e-out);
  }

  .flecha.abierta {
    transform: rotate(90deg);
  }

  .flecha :global(.ic-chica) {
    width: 14px;
    height: 14px;
  }

  .etiqueta-grupo {
    font-size: var(--f-etiqueta);
    font-weight: 600;
    color: var(--pri-t);
    background: var(--prif);
    padding: 1px 6px;
    border-radius: 5px;
    white-space: nowrap;
  }

  .resumen-grupo {
    font-size: var(--f-base);
    font-weight: 600;
    color: var(--txt);
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }

  .conteo-pasos {
    font-size: var(--f-etiqueta);
    color: var(--txt3);
    white-space: nowrap;
  }

  .arbol {
    list-style: none;
    margin: 0;
    padding: 0 10px 10px 8px;
    display: flex;
    flex-direction: column;
  }

  .nodo {
    display: grid;
    grid-template-columns: 24px minmax(0, 1fr);
    align-items: stretch;
  }

  .riel {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .riel-svg {
    width: 24px;
    height: 32px;
    flex: none;
    overflow: visible;
  }

  .trazo {
    stroke: var(--linea2);
    stroke-width: 1.5;
    fill: none;
  }

  .punto {
    fill: var(--panel);
    stroke: var(--txt3);
    stroke-width: 1.75;
  }

  .nodo.curso .punto {
    stroke: var(--pri-t);
    fill: var(--prif);
  }

  .nodo.fallo .punto {
    stroke: var(--rojo);
    fill: var(--rojof);
  }

  .linea-ext {
    flex: 1;
    width: 1.5px;
    background: var(--linea2);
  }

  .contenido-paso {
    min-width: 0;
    padding-bottom: 4px;
  }

  .paso-cabeza {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 100%;
    min-height: 32px;
    padding: 4px 8px;
    border-radius: var(--r-panel);
    text-align: left;
  }

  .paso-cabeza.desplegable:hover {
    background: var(--hover);
  }

  .tipo-pill {
    font-size: 0.65625rem;
    font-weight: 600;
    color: var(--txt2);
    background: var(--hover);
    padding: 1px 6px;
    border-radius: 5px;
    white-space: nowrap;
    flex: none;
  }

  .paso-titulo {
    font-size: var(--f-sec);
    font-weight: 600;
    color: var(--txt);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .paso-ruta,
  .paso-sub {
    font-size: 0.71875rem;
    color: var(--txt3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }

  .paso-meta {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 0.6875rem;
    color: var(--txt3);
    white-space: nowrap;
    flex: none;
  }

  .badge-fallo {
    color: var(--rojo);
    background: var(--rojof);
    padding: 1px 6px;
    border-radius: 5px;
    font-weight: 600;
  }

  .paso-cuerpo {
    margin: 4px 0 6px 8px;
    border-radius: var(--r-panel);
    border: 1px solid var(--linea);
    background: var(--campo);
    overflow: hidden;
    user-select: text;
  }

  .cmd {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    border-bottom: 1px solid var(--linea);
    font-size: 0.71875rem;
    color: var(--txt);
  }

  .prompt-signo {
    color: var(--pri-t);
    user-select: none;
  }

  .salida {
    margin-left: auto;
    font-size: 0.65625rem;
    color: var(--ok);
  }

  .salida.error {
    color: var(--rojo);
  }

  .bloque-pre {
    margin: 0;
    padding: 8px 10px;
    font-size: 0.71875rem;
    line-height: 1.45;
    color: var(--txt2);
    white-space: pre-wrap;
    word-break: break-word;
    max-height: 240px;
    overflow: auto;
  }

  .mini-diff {
    max-height: 240px;
    overflow: auto;
    font-size: 0.71875rem;
    line-height: 1.45;
  }

  .md-linea {
    display: grid;
    grid-template-columns: 16px minmax(0, 1fr);
    padding: 1px 8px;
  }

  .md-linea.tipo-agregada {
    background: var(--okf);
  }

  .md-linea.tipo-agregada .md-signo {
    color: var(--ok);
    font-weight: 700;
  }

  .md-linea.tipo-quitada {
    background: var(--rojof);
  }

  .md-linea.tipo-quitada .md-signo {
    color: var(--rojo);
    font-weight: 700;
  }

  .md-txt {
    white-space: pre-wrap;
    word-break: break-word;
    color: var(--txt);
  }

  .codigo-bloque {
    max-height: 240px;
    overflow: auto;
    font-size: 0.71875rem;
    line-height: 1.45;
    padding: 4px 0;
  }

  .cod-linea {
    display: grid;
    grid-template-columns: 36px minmax(0, 1fr);
    padding: 0 10px;
  }

  .cod-num {
    color: var(--txt3);
    text-align: right;
    padding-right: 10px;
    user-select: none;
  }

  .cod-txt {
    white-space: pre-wrap;
    word-break: break-word;
    color: var(--txt);
  }

  .cuerpo-pensamiento {
    border-left: 3px solid var(--pri);
    background: color-mix(in srgb, var(--panel-2) 65%, transparent);
  }

  .pensamiento-txt {
    margin: 0;
    padding: 8px 12px;
    font-size: var(--f-sec);
    line-height: 1.5;
    color: var(--txt2);
    font-style: italic;
    white-space: pre-wrap;
  }

  .vacio-act {
    padding: 18px 12px;
    text-align: center;
    color: var(--txt3);
    font-size: var(--f-sec);
  }
</style>
