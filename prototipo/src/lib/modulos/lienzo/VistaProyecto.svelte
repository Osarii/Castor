<script lang="ts">
  // Segundo lienzo: al abrir un proyecto se ve su orquestación (agentes reales de Fiber) y sus detalles.
  import type { Proyecto } from '$lib/tipos';
  import { cerrarProyecto, fiber, seleccion, cargarCorridas } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import PanelAgente from './PanelAgente.svelte';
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

  const corridas = $derived(corridasDeProyecto($state.snapshot(fiber.corridas) as Evidencia[], proyecto));
  const corrida = $derived(corridas.find((c) => c.run_id === seleccion.corrida) ?? corridas[0]);
  const agentes = $derived(agentesDe(corrida));
  const hayDatos = $derived(!!corrida);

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
    </div>
  </header>

  <div class="cuerpo">
    <div class="escena" bind:clientWidth={aw} bind:clientHeight={ah}>
      <div class="marco" style:width="{564 * escala}px" style:height="{410 * escala}px">
      <div class="lienzo-orq" style:transform="scale({escala})">
        <svg viewBox="0 0 564 410" fill="none" aria-hidden="true">
          {#each agentes as a (a.id)}
            <path d={sitio[a.id].d} class="linea" />
            {#if hayDatos}<path d={sitio[a.id].d} class="pulso" style:animation-delay="{(a.id.length % 5) * 0.5}s" />{/if}
          {/each}
        </svg>

        <div class="centro">
          <span class="ini" style:background={proyecto.color}>{proyecto.iniciales}</span>
          <i class="anillo" aria-hidden="true"></i>
        </div>

        {#each agentes as a (a.id)}
          <button class="sat" class:elegido={seleccion.agente === a.id} style:left="{sitio[a.id].x}px" style:top="{sitio[a.id].y}px"
            aria-label="{rotulo[a.id]}: {a.etiqueta.texto}" aria-pressed={seleccion.agente === a.id}
            onclick={() => (seleccion.agente = seleccion.agente === a.id ? null : a.id)}>
            <span class="tile t-{a.etiqueta.tono}">
              {#if a.id === 'sandbox'}<Icono nombre="escudo" />
              {:else if a.id === 'candidato'}<Icono nombre="nodo" />
              {:else if a.id === 'orquesta' || a.id === 'audita'}
                <svg viewBox="0 0 28 28" fill="currentColor" aria-hidden="true"><path d="M5.488 18.62L11.004 15.54L11.088 15.26L11.004 15.12H10.724L9.8 15.064L6.664 14.98L3.92 14.84L1.26 14.7L0.588 14.56L0 13.72L0.056 13.3L0.616 12.936L1.428 12.992L3.192 13.132L5.852 13.3L7.784 13.412L10.64 13.748H11.088L11.144 13.552L11.004 13.44L10.892 13.328L8.12 11.48L5.152 9.52L3.584 8.372L2.744 7.812L2.324 7.252L2.156 6.076L2.912 5.236L3.948 5.32L4.2 5.376L5.236 6.188L7.476 7.896L10.36 10.08L10.78 10.416L10.948 10.304L10.976 10.22L10.78 9.912L9.24 7L7.56 4.088L6.804 2.884L6.608 2.156C6.524 1.876 6.496 1.596 6.496 1.316L7.336 0.14L7.84 0L9.016 0.168L9.464 0.56L10.192 2.24L11.34 4.844L13.16 8.372L13.72 9.436L14 10.388L14.084 10.668H14.28V10.528L14.42 8.512L14.7 6.076L14.98 2.94L15.064 2.044L15.512 0.98L16.352 0.42L17.08 0.728L17.64 1.54L17.556 2.044L17.248 4.2L16.52 7.588L16.1 9.884H16.352L16.632 9.576L17.78 8.064L19.712 5.656L20.552 4.676L21.56 3.64L22.204 3.136H23.408L24.276 4.452L23.884 5.824L22.652 7.392L21.616 8.708L20.132 10.696L19.236 12.292L19.32 12.404H19.516L22.876 11.676L24.668 11.368L26.796 11.004L27.776 11.452L27.888 11.9L27.496 12.852L25.2 13.412L22.512 13.972L18.508 14.896L18.452 14.924L18.508 15.008L20.3 15.176L21.084 15.232H22.988L26.516 15.512L27.44 16.072L27.972 16.828L27.888 17.388L26.46 18.116L24.556 17.668L20.076 16.604L18.564 16.24H18.34V16.352L19.628 17.612L21.952 19.712L24.92 22.428L25.06 23.1L24.696 23.66L24.304 23.604L21.728 21.644L20.72 20.804L18.48 18.9H18.34V19.096L18.844 19.852L21.588 23.968L21.728 25.228L21.532 25.62L20.804 25.9L20.048 25.732L18.424 23.492L16.744 20.972L15.428 18.676L15.288 18.788L14.476 27.244L14.112 27.664L13.272 28L12.572 27.44L12.18 26.6L12.572 24.864L13.02 22.624L13.384 20.832L13.72 18.62L13.916 17.892V17.836H13.72L12.04 20.16L9.52 23.604L7.504 25.732L7.028 25.928L6.188 25.508L6.272 24.724L6.72 24.08L9.52 20.496L11.2 18.284L12.32 16.996L12.292 16.856H12.208L4.816 21.672L3.5 21.84L2.94 21.28L2.996 20.44L3.276 20.16L5.516 18.62H5.488Z"/></svg>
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
          <p class="mono peq">{proyecto.dispositivo}</p>
          <p class="pista">Toca un agente del diagrama para ver su historial en este proyecto.</p>
        </div>
      {/if}
    </aside>
  </div>
</section>

<style>
  .vista { position: absolute; inset: 0; z-index: 8; background: var(--bg); display: flex; flex-direction: column; padding: 14px 14px 14px 300px;
    background-image: radial-gradient(circle, var(--dot) 1.4px, transparent 1.4px); background-size: 24px 24px; animation: entra 0.35s var(--e-res); }
  @keyframes entra { from { opacity: 0; transform: scale(0.985); } }
  .cab { display: flex; align-items: center; gap: 16px; margin-bottom: 10px; }
  .volver { display: inline-flex; align-items: center; gap: 4px; padding: 8px 14px 8px 8px; border-radius: 12px; border: 0; color: var(--tx); font: 600 13px var(--sans); cursor: pointer; }
  .volver :global(.ic) { width: 18px; height: 18px; }
  .titulo { display: flex; align-items: center; gap: 12px; }
  h2 { margin: 0; font-size: 20px; letter-spacing: -0.03em; }
  .estado { display: inline-flex; align-items: center; gap: 7px; font: 500 11px var(--mono); letter-spacing: 0.05em; text-transform: uppercase; color: var(--tx-2); }
  .estado i { width: 8px; height: 8px; border-radius: 50%; background: var(--lima); }
  .e-curso i { background: var(--ambar); } .e-ent i { background: var(--azul); } .e-borr i { background: none; box-shadow: inset 0 0 0 1.5px var(--tx-3); }
  .run { margin-left: auto; font-size: 11.5px; color: var(--tx-3); }
  select { background: var(--bloque-2); color: var(--tx-2); border: 0; border-radius: 999px; padding: 3px 9px; font: 500 11px var(--mono); }
  .cuerpo { flex: 1; min-height: 0; display: grid; grid-template-columns: 1fr 330px; gap: 14px; }
  .escena { display: grid; place-items: center; min-width: 0; min-height: 0; }
  .marco { position: relative; }
  .lienzo-orq { position: absolute; left: 0; top: 0; width: 564px; height: 410px; transform-origin: 0 0; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .linea { stroke: var(--line-2); stroke-width: 1; }
  .pulso { stroke: var(--lima); stroke-width: 2; stroke-linecap: round; stroke-dasharray: 40 160; opacity: 0.7; animation: corre 4s linear infinite; }
  @keyframes corre { from { stroke-dashoffset: 200; } to { stroke-dashoffset: -200; } }
  .centro { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); z-index: 2; padding: 8px; border-radius: 22px; background: var(--bloque); box-shadow: var(--sombra), 0 0 0 1px var(--line-2); }
  .ini { display: grid; place-items: center; width: 56px; height: 56px; border-radius: 15px; font: 700 20px var(--sans); color: #0b2414; }
  .anillo { position: absolute; inset: 0; border-radius: 22px; border: 2px solid var(--lima); opacity: 0.3; animation: latido 3s infinite; }
  @keyframes latido { 0%, 100% { transform: scale(1); opacity: 0.3; } 50% { transform: scale(1.15); opacity: 0; } }
  .sat { position: absolute; transform: translate(-50%, -34px); z-index: 1; display: flex; flex-direction: column; align-items: center; gap: 4px; background: none; border: 0; color: var(--tx); cursor: pointer; font-family: inherit; }
  .tile { display: grid; place-items: center; width: 62px; height: 62px; border-radius: 18px; background: var(--bloque); box-shadow: var(--sombra), 0 0 0 1px var(--line-2); transition: transform 0.25s var(--e-out), box-shadow 0.25s; }
  .sat:hover .tile { transform: translateY(-3px); }
  .sat.elegido .tile { box-shadow: var(--sombra), 0 0 0 2px var(--lima); }
  .tile svg { position: static; width: 28px; height: 28px; }
  .tile :global(.ic) { width: 26px; height: 26px; }
  .tile b { font: 700 17px var(--sans); }
  .tile.t-ok { color: var(--tx); } .tile.t-alerta { color: var(--ambar); } .tile.t-error { color: #d8705f; }
  .rot { font: 600 12px var(--sans); letter-spacing: -0.01em; white-space: nowrap; }
  .est { display: inline-flex; align-items: center; gap: 5px; font: 500 10px var(--mono); text-transform: uppercase; letter-spacing: 0.05em; color: var(--tx-3); white-space: nowrap; }
  .est i { width: 6px; height: 6px; border-radius: 50%; box-shadow: inset 0 0 0 1.3px var(--tx-3); }
  .est.t-ok i { background: var(--lima); box-shadow: none; } .est.t-alerta i { background: var(--ambar); box-shadow: none; }
  .est.t-error i { background: #d8705f; box-shadow: none; } .est.t-vivo i { background: var(--azul); box-shadow: none; }
  .lado { overflow: auto; border-radius: 16px; padding: 4px 0; }
  .bloque { padding: 14px 16px; border-bottom: 1px solid var(--line); }
  .bloque:last-child { border-bottom: 0; }
  h3 { margin: 0 0 8px; font: 600 10.5px var(--mono); letter-spacing: 0.1em; text-transform: uppercase; color: var(--tx-3); }
  p { margin: 0 0 8px; font-size: 13px; color: var(--tx-2); line-height: 1.45; }
  .peq { font-size: 11.5px; } .pista { font-size: 12px; color: var(--tx-3); }
  dl { margin: 0; display: flex; flex-direction: column; gap: 6px; }
  dl div { display: flex; justify-content: space-between; gap: 10px; font-size: 12.5px; }
  dt { color: var(--tx-3); } dd { margin: 0; text-align: right; color: var(--tx); }
  .alerta dd { color: var(--ambar); }
  .etapas { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 10px; }
  .etapas li { display: flex; gap: 10px; align-items: flex-start; }
  .etapas i { width: 8px; height: 8px; border-radius: 50%; margin-top: 5px; background: var(--lima); flex: none; }
  .etapas i.c-curso { background: var(--ambar); } .etapas i.c-ent { background: var(--azul); }
  .etapas b { display: block; font-size: 13px; } .etapas small { font-size: 10.5px; color: var(--tx-3); }
</style>
