<script lang="ts">
  // Segundo lienzo: al abrir un proyecto se ve su orquestación (agentes reales de Fiber) y sus detalles.
  import type { Proyecto } from '$lib/tipos';
  import { cerrarProyecto, fiber, seleccion, cargarCorridas, trabajos, cargarTrabajos, enlazarProyectoConTrabajo, dispositivos } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import PanelAgente from './PanelAgente.svelte';
  import IconoClaude from './IconoClaude.svelte';
  import TrazaAgente from './TrazaAgente.svelte';
  import { crearTraza } from './trazaModelo';
  import {
    agentesDe, corridasDeProyecto, textoEstadoCorrida, textoInvocaciones, type Evidencia, type IdAgente,
  } from './orquestacion';

  let { proyecto }: { proyecto: Proyecto } = $props();

  $effect(() => {
    void proyecto.id;
    seleccion.agente = null;
    seleccion.corrida = null;
    void cargarCorridas();
  });

  // Sin enlace, la vista no puede saber qué corridas son del proyecto: se elige el trabajo real al que pertenece.
  let errorEnlace = $state<string | null>(null);
  $effect(() => {
    if (!proyecto.trabajo_id && !trabajos.cargado) void cargarTrabajos();
  });
  async function enlazar(trabajoId: string) {
    if (!trabajoId) return;
    errorEnlace = await enlazarProyectoConTrabajo(proyecto.id, trabajoId);
  }

  // El proyecto guarda el id del equipo; se muestra su nombre si está registrado y, si no, el id tal cual.
  const nombreEquipo = $derived(dispositivos.lista.find((d) => d.id === (proyecto.dispositivo_id ?? proyecto.dispositivo))?.nombre ?? proyecto.dispositivo);

  const corridas = $derived(corridasDeProyecto($state.snapshot(fiber.corridas) as Evidencia[], proyecto));
  const corrida = $derived(corridas.find((c) => c.run_id === seleccion.corrida) ?? corridas[0]);
  const agentes = $derived(agentesDe(corrida));
  const traza = $derived(corrida ? crearTraza({ receipts: corrida.receipts }) : null);

  // El diagrama vive en un lienzo lógico de 564 × 410 que se escala entero al espacio disponible.
  let aw = $state(0), ah = $state(0);
  const escala = $derived(Math.max(0.4, Math.min(aw / 564, ah / 410, 1.4)));

  // Disposición sobre un lienzo de 564 × 410 (centro 282, 205): líneas ortogonales con esquinas redondeadas.
  const sitio: Record<IdAgente, { x: number; y: number; d: string }> = {
    codex: { x: 110, y: 90, d: 'M 270 205 V 105 Q 270 90 255 90 H 110' },
    orquesta: { x: 360, y: 70, d: 'M 294 205 V 85 Q 294 70 309 70 H 360' },
    agy: { x: 160, y: 205, d: 'M 250 205 H 160' },
    audita: { x: 480, y: 205, d: 'M 314 205 H 480' },
    sandbox: { x: 282, y: 360, d: 'M 282 205 V 360' },
    candidato: { x: 460, y: 340, d: 'M 314 215 V 325 Q 314 340 329 340 H 460' },
  };
  const monograma: Record<string, string> = { codex: 'Cx', agy: 'Ag' };
  const rotulo: Record<IdAgente, string> = {
    orquesta: 'Claude · orquesta', codex: 'Codex', agy: 'Antigravity', audita: 'Claude · audita', sandbox: 'Sandbox', candidato: 'Candidato',
  };
</script>

<section class="vista" aria-label="Proyecto {proyecto.nombre}">
  <header class="cab">
    <button class="volver isla" onclick={cerrarProyecto} aria-label="Volver al lienzo"><Icono nombre="atras" />Lienzo</button>
    <div class="titulo">
      <h2>{proyecto.nombre}</h2>
      <span class="estado e-{proyecto.estado}"><i></i>{proyecto.estadoTexto}</span>
    </div>
    <div class="run mono">
      {#if corrida}
        {#if corridas.length > 1}
          <select aria-label="Corrida" value={corrida.run_id} onchange={(e) => (seleccion.corrida = e.currentTarget.value)}>
            {#each corridas as c (c.run_id)}<option value={c.run_id}>run {c.run_id.slice(0, 8)} · {textoEstadoCorrida(c.status)}</option>{/each}
          </select>
        {:else}
          run {corrida.run_id.slice(0, 8)} · {textoEstadoCorrida(corrida.status)}
        {/if}
        · {textoInvocaciones(corrida)}
      {:else}
        Sin corridas de Fiber
      {/if}
      {#if !proyecto.trabajo_id}
        <select aria-label="Vincular a un trabajo" value="" onchange={(e) => void enlazar(e.currentTarget.value)} disabled={!trabajos.lista.length}>
          <option value="">{trabajos.lista.length ? 'Vincular a un trabajo…' : 'Sin trabajos para vincular'}</option>
          {#each trabajos.lista as t (t.id)}<option value={t.id}>{t.titulo}</option>{/each}
        </select>
        {#if errorEnlace}<span class="err-enlace" role="alert">{errorEnlace}</span>{/if}
      {/if}
    </div>
  </header>

  <div class="cuerpo">
    <div class="escena" bind:clientWidth={aw} bind:clientHeight={ah}>
      <div class="marco" style:width="{564 * escala}px" style:height="{410 * escala}px">
      <div class="lienzo-orq" style:transform="scale({escala})">
        <svg viewBox="0 0 564 410" fill="none" aria-hidden="true">
          {#each agentes as a (a.id)}
            <path d={sitio[a.id].d} class="linea" />
            {#if corrida?.status === 'RUNNING'}<path d={sitio[a.id].d} class="pulso" style:animation-delay="{(a.id.length % 5) * 0.5}s" />{/if}
          {/each}
        </svg>

        <div class="centro">
          <span class="ini" style:background={proyecto.color}>{proyecto.iniciales}</span>
          <i class="anillo" class:animado={corrida?.status === 'RUNNING'} aria-hidden="true"></i>
        </div>

        {#each agentes as a (a.id)}
          <button class="sat" class:elegido={seleccion.agente === a.id} style:left="{sitio[a.id].x}px" style:top="{sitio[a.id].y}px"
            aria-label="{rotulo[a.id]}: {a.etiqueta.texto}" aria-pressed={seleccion.agente === a.id}
            onclick={() => (seleccion.agente = seleccion.agente === a.id ? null : a.id)}>
            <span class="tile t-{a.etiqueta.tono}">
              {#if a.id === 'sandbox'}<Icono nombre="escudo" />
              {:else if a.id === 'candidato'}<Icono nombre="nodo" />
              {:else if a.id === 'orquesta' || a.id === 'audita'}
                <IconoClaude />
              {:else}<b>{monograma[a.id]}</b>{/if}
            </span>
            <span class="rot">{rotulo[a.id]}</span>
            <span class="est t-{a.etiqueta.tono}"><i></i>{a.etiqueta.texto}</span>
          </button>
        {/each}
      </div>
      </div>
    </div>

    <aside class="lado isla" aria-label="Detalles">
      {#if corrida && traza?.spans.length}
        <div class="bloque"><h3>Progreso</h3><TrazaAgente spans={traza.spans} duracion={traza.duracion} enVivo={false} corridaId={corrida.run_id} rotulo="Invocaciones" /></div>
      {:else if corrida?.receipts.length}
        <div class="bloque"><h3>Progreso</h3><p>Sin tiempos registrados en esta corrida</p></div>
      {/if}
      {#if seleccion.agente}
        <PanelAgente agente={seleccion.agente} corridas={corridas} />
      {:else}
        <div class="bloque">
          <h3>Resumen</h3>
          <p>{proyecto.resumen.texto}</p>
          {#if proyecto.resumen.filas.length}
            <dl>{#each proyecto.resumen.filas as f (f.dt)}<div class:alerta={f.alerta}><dt>{f.dt}</dt><dd>{f.dd}</dd></div>{/each}</dl>
          {/if}
        </div>
        <div class="bloque">
          <h3>Etapas</h3>
          <ol class="etapas">
            {#each proyecto.etapas as e (e.id)}
              <li><i class="c-{e.estado}"></i><div><b>{e.titulo}</b><small class="mono">{e.tipo}{e.mono ? ' · ' + e.mono : ''}</small></div></li>
            {/each}
          </ol>
        </div>
        <div class="bloque">
          <h3>Equipo</h3>
          <p class="mono peq">{nombreEquipo}</p>
          <p class="pista">Toca un agente del diagrama para ver su historial en este proyecto.</p>
        </div>
      {/if}
    </aside>
  </div>
</section>

<style>
  .vista { position: absolute; inset: 0; z-index: 8; background: var(--bg); display: flex; flex-direction: column; padding: 14px 14px 14px 300px;
    background-image: radial-gradient(circle, var(--dot) 1.4px, transparent 1.4px); background-size: 24px 24px; animation: entra var(--t-medio) var(--e-res); }
  @keyframes entra { from { opacity: 0; transform: scale(0.985); } }
  .cab { display: flex; align-items: center; gap: 16px; margin-bottom: 10px; padding-right: 200px; /* deja libre la isla «Lienzo» fija arriba a la derecha */ min-width: 0; }
  .volver { display: inline-flex; align-items: center; gap: 4px; padding: 8px 14px 8px 8px; border-radius: 12px; border: 0; color: var(--txt); font: 600 0.8125rem var(--sans); cursor: pointer; }
  .volver :global(.ic) { width: 18px; height: 18px; }
  .titulo { display: flex; align-items: center; gap: 12px; flex: none; }
  h2 { margin: 0; font-size: 1.25rem; letter-spacing: -0.03em; }
  .estado { display: inline-flex; align-items: center; gap: 7px; font: 500 0.6875rem var(--mono); letter-spacing: 0.05em; text-transform: uppercase; color: var(--txt2); }
  .estado i { width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  .e-curso i { background: var(--atn); } .e-ent i { background: var(--pri); } .e-borr i { background: none; box-shadow: inset 0 0 0 1.5px var(--txt3); }
  .run { margin-left: auto; min-width: 0; display: flex; align-items: center; justify-content: flex-end; gap: 8px; flex-wrap: wrap; font-size: 0.71875rem; color: var(--txt3); }
  .err-enlace { color: var(--rojo, #d9534f); margin-left: 8px; }
  select { appearance: none; -webkit-appearance: none; max-width: 240px; background: var(--panel); color: var(--txt2); border: 0; border-radius: 999px; padding: 3px 9px; font: 500 0.6875rem var(--mono); text-overflow: ellipsis; cursor: pointer; }
  select:disabled { opacity: 0.6; cursor: default; }
  .cuerpo { flex: 1; min-height: 0; display: grid; grid-template-columns: 1fr 330px; gap: 14px; }
  .escena { display: grid; place-items: center; min-width: 0; min-height: 0; }
  .marco { position: relative; }
  .lienzo-orq { position: absolute; left: 0; top: 0; width: 564px; height: 410px; transform-origin: 0 0; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .linea { stroke: var(--linea2); stroke-width: 1; }
  .pulso { stroke: var(--pri); stroke-width: 2; stroke-linecap: round; stroke-dasharray: 40 160; opacity: 0.7; animation: corre 4s linear infinite; }
  @keyframes corre { from { stroke-dashoffset: 200; } to { stroke-dashoffset: -200; } }
  .centro { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); z-index: 2; padding: 8px; border-radius: 22px; background: var(--panel); box-shadow: var(--sombra-panel), 0 0 0 1px var(--linea2); }
  .ini { display: grid; place-items: center; width: 56px; height: 56px; border-radius: 15px; font: 700 1.25rem var(--sans); color: #fff; }
  .anillo { position: absolute; inset: 0; border-radius: 22px; border: 2px solid var(--pri); opacity: 0.3; }
  .anillo.animado { animation: latido 3s infinite; }
  @keyframes latido { 0%, 100% { transform: scale(1); opacity: 0.3; } 50% { transform: scale(1.15); opacity: 0; } }
  .sat { position: absolute; transform: translate(-50%, -34px); z-index: 1; display: flex; flex-direction: column; align-items: center; gap: 4px; background: none; border: 0; color: var(--txt); cursor: pointer; font-family: inherit; }
  .tile { display: grid; place-items: center; width: 62px; height: 62px; border-radius: 18px; background: var(--panel); box-shadow: var(--sombra-panel), 0 0 0 1px var(--linea2); transition: transform var(--t-medio) var(--e-out); }
  .sat:hover .tile { transform: translateY(-3px); }
  .sat.elegido .tile { box-shadow: var(--sombra-panel), 0 0 0 2px var(--pri); }
  .tile :global(svg) { position: static; width: 28px; height: 28px; }
  .tile :global(.ic) { width: 26px; height: 26px; }
  .tile b { font: 700 1.0625rem var(--sans); }
  .tile.t-ok { color: var(--txt); } .tile.t-alerta { color: var(--atn); } .tile.t-error { color: #d8705f; }
  .rot { font: 600 0.75rem var(--sans); letter-spacing: -0.01em; white-space: nowrap; }
  .est { display: inline-flex; align-items: center; gap: 5px; font: 500 0.625rem var(--mono); text-transform: uppercase; letter-spacing: 0.05em; color: var(--txt3); white-space: nowrap; }
  .est i { width: 6px; height: 6px; border-radius: 50%; box-shadow: inset 0 0 0 1.3px var(--txt3); }
  .est.t-ok i { background: var(--ok); box-shadow: none; } .est.t-alerta i { background: var(--atn); box-shadow: none; }
  .est.t-error i { background: #d8705f; box-shadow: none; } .est.t-vivo i { background: var(--pri); box-shadow: none; }
  .lado { overflow: auto; border-radius: 16px; padding: 4px 0; }
  .bloque { padding: 14px 16px; border-bottom: 1px solid var(--linea); }
  .bloque:last-child { border-bottom: 0; }
  h3 { margin: 0 0 8px; font: 600 0.65625rem var(--mono); letter-spacing: 0.1em; text-transform: uppercase; color: var(--txt3); }
  p { margin: 0 0 8px; font-size: 0.8125rem; color: var(--txt2); line-height: 1.45; }
  .peq { font-size: 0.71875rem; } .pista { font-size: 0.75rem; color: var(--txt3); }
  dl { margin: 0; display: flex; flex-direction: column; gap: 6px; }
  dl div { display: flex; justify-content: space-between; gap: 10px; font-size: 0.78125rem; }
  dt { color: var(--txt3); } dd { margin: 0; text-align: right; color: var(--txt); }
  .alerta dd { color: var(--atn); }
  .etapas { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 10px; }
  .etapas li { display: flex; gap: 10px; align-items: flex-start; }
  .etapas i { width: 8px; height: 8px; border-radius: 50%; margin-top: 5px; background: var(--ok); flex: none; }
  .etapas i.c-curso { background: var(--atn); } .etapas i.c-ent { background: var(--pri); }
  .etapas b { display: block; font-size: 0.8125rem; } .etapas small { font-size: 0.65625rem; color: var(--txt3); }
</style>
