<script lang="ts">
  import { automatizaciones } from '$lib/modulos/automatizaciones/estado';
  import { usarNavegacion, type TareaVisible } from '$lib/estado';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { a, contar, desde, duraciones, type Movimiento } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { abreviarTokens, type ListadoConsumo, type Precios } from '$lib/servicios/consumo';
  import type { CuotaCuenta } from '$lib/shell/cuotaEstadoModelo';
  import { consumoHoy, cuotasHoy, etiquetaHora, fechaDeHoy, graficaConsumoHoy, proximoHoy, textoCostoHoy, type MetricaHoy } from './recursosHoyModelo';

  let { tareas, cuentas, uso, ahora, abrirFase }: {
    tareas: TareaVisible[]; cuentas: ReadonlyMap<string, CuotaCuenta>; uso?: { listado: ListadoConsumo; precios: Precios };
    ahora: number; abrirFase: (t: TareaVisible, e: MouseEvent, fase?: string) => void;
  } = $props();
  const nav = usarNavegacion();
  const cuotas = $derived(cuotasHoy(cuentas, ahora));
  const proximas = $derived(proximoHoy(tareas, cuotas, $automatizaciones.error ? [] : $automatizaciones.lista, ahora));
  const usoDelDia = $derived(uso && consumoHoy(uso.listado.filas, uso.precios, new Date(ahora)));
  const id = $props.id();
  let metrica = $state<MetricaHoy>('tokens');
  const grafica = $derived(graficaConsumoHoy(usoDelDia, metrica, ahora));
  const hayConsumo = $derived(grafica.maximo > 0);
  let svg = $state<SVGSVGElement>();
  let ancho = $state(0);
  let puntero = $state<number>();
  let foco = $state<number>();
  let omitida = $state<number>();
  const activa = $derived(puntero ?? foco);
  const detalle = $derived(activa === undefined || activa === omitida ? undefined : grafica.barras[activa]);
  const margen = 56, techo = 8, base = 86, alto = 106;
  const medida = $derived(ancho > margen);
  const paso = $derived(Math.max(0, ancho - margen) / 24);
  const centro = (hora: number) => margen + (hora + .5) * paso;
  const nivel = (valor: number) => base - valor / grafica.maximo * (base - techo);

  $effect(() => {
    // El cambio de métrica repite la entrada sin recrear los controles de hora.
    if (!svg || svg.dataset.metrica !== metrica || !medida) return;
    const barras = svg.querySelectorAll<SVGPathElement>('.columna');
    const movimiento = desde(barras as unknown as Iterable<HTMLElement>, { escalaY: 0 },
      { dur: duraciones.momento * .8, escalonar: .009 });
    return () => movimiento.matar();
  });

  function forma(hora: number, valor: number) {
    const anchoBarra = paso * .72;
    const x = centro(hora) - anchoBarra / 2;
    const y = Math.min(base - 1, nivel(valor));
    const b = x + anchoBarra, r = Math.min(4, anchoBarra / 2, base - y);
    return `M${x} ${base}V${y + r}Q${x} ${y} ${x + r} ${y}H${b - r}Q${b} ${y} ${b} ${y + r}V${base}Z`;
  }

  function resaltar(nodo: SVGPathElement, inicial: { atenuada: boolean; conPuntero: boolean }) {
    let atenuada = inicial.atenuada;
    let movimiento: Movimiento | undefined;
    nodo.style.opacity = atenuada ? '.55' : '1';
    return {
      update(siguiente: typeof inicial) {
        if (atenuada === siguiente.atenuada) return;
        atenuada = siguiente.atenuada;
        movimiento = a(nodo as unknown as HTMLElement, { opacidad: atenuada ? .55 : 1 },
          { dur: siguiente.conPuntero ? duraciones.pulso / 2 : 0 });
      },
      destroy: () => movimiento?.matar(),
    };
  }

  function teclaHora(e: KeyboardEvent, hora: number) {
    if (e.key === 'Escape') {
      omitida = activa;
      e.stopPropagation();
      return;
    }
    const destino = { ArrowLeft: (hora + 23) % 24, ArrowRight: (hora + 1) % 24, Home: 0, End: 23 }[e.key];
    if (destino === undefined) return;
    e.preventDefault();
    e.stopPropagation();
    const boton = e.currentTarget as HTMLButtonElement;
    boton.parentElement?.querySelector<HTMLButtonElement>(`[data-hora="${destino}"]`)?.focus();
  }
</script>

<section aria-labelledby="hoy-proximo">
  <h3 id="hoy-proximo">Próximo</h3>
  {#if proximas.length}
    <ul class="eventos">
      {#each proximas as fila (fila.id)}
        <li>
          {#snippet item()}
            <span><strong>{fila.titulo}</strong><small>{fila.detalle}</small></span>
            <small class="hora">{fila.fecha ? fechaDeHoy(fila.fecha, ahora) : 'Hora sin datos'}</small>
          {/snippet}
          {#if fila.tarea}
            <button class="fila-escritorio evento" data-fila onclick={e => abrirFase(fila.tarea!, e, fila.fase)}
              oncontextmenu={e => void menuEntidad(e, { tipo: 'fase', abrir: () => abrirFase(fila.tarea!, e, fila.fase) })}>{@render item()}</button>
          {:else}
            {@const destino = fila.automatizacion ? 'automatizaciones' : 'cuotas'}
            <button class="fila-escritorio evento" data-fila onclick={() => nav.irSeccion(destino)}
              oncontextmenu={e => void menuEntidad(e, { tipo: 'herramienta', abrir: () => nav.irSeccion(destino) })}>{@render item()}</button>
          {/if}
        </li>
      {/each}
    </ul>
  {:else}<p>Sin actividad programada registrada.</p>{/if}
  {#if $automatizaciones.error}<p role="status">Automatizaciones sin actualizar.</p>{/if}
</section>

<section aria-labelledby="hoy-consumo">
  <div class="titulo">
    <h3 id="hoy-consumo">Consumo de hoy</h3>
    {#if usoDelDia?.llamadas}
      <select class="control-vista" aria-label="Métrica por hora" bind:value={metrica}
        onkeydown={e => { if (['ArrowDown', 'ArrowUp', 'Home', 'End', 'j', 'k'].includes(e.key)) e.stopPropagation(); }}>
        <option value="tokens">Tokens</option><option value="llamadas">Llamadas</option>
      </select>
    {/if}
  </div>
  {#if usoDelDia?.llamadas}
    {@const { horas, costo, fechas, personalizada, llamadas, total } = usoDelDia}
    <div class="cifras">
      <strong>{textoCostoHoy(costo) ?? 'Costo sin datos'}</strong>
      <small><span use:contar={{ valor: llamadas, entrada: true, cambios: true }}>{llamadas}</span> {llamadas === 1 ? 'llamada registrada' : 'llamadas registradas'}</small>
    </div>
    {#if fechas.length || personalizada}
      <p>Tarifas consultadas {fechas.join(', ')}{personalizada ? (fechas.length ? ' · Ajustes personalizados' : 'en ajustes personalizados') : ''}</p>
    {/if}
    {#if metrica === 'tokens' && !horas.some(h => h.tokens !== undefined)}
      <p>Tokens por hora sin datos.</p>
    {/if}
  {:else}
    <p>{usoDelDia ? 'Sin llamadas fechadas hoy.' : 'Consumo sin datos.'}</p>
  {/if}

  {#if hayConsumo}
    <div class="grafica" bind:clientWidth={ancho} style:--margen={`${margen}px`} style:--base={`${base}px`}>
      <svg bind:this={svg} data-metrica={metrica} viewBox={`0 0 ${Math.max(1, ancho)} ${alto}`} height={alto}
        role="img" aria-label={`${metrica === 'tokens' ? 'Tokens de entrada y salida por hora' : 'Llamadas registradas por hora'} · ${abreviarTokens(grafica.total)} en total · Hora actual ${etiquetaHora(grafica.actual)}`}>
        <defs>
          <linearGradient id={`${id}-barras`} x2="0" y2="1">
            <stop stop-color="var(--acento)" /><stop offset="1" stop-color="var(--acento)" stop-opacity=".55" />
          </linearGradient>
        </defs>
        <rect class="actual" x={margen + grafica.actual * paso} y={3} width={paso} height={base - 3} rx={Math.min(4, paso / 2)} />
        {#each grafica.marcas as marca (marca.valor)}
          <path class="cuadricula" d={`M${margen} ${nivel(marca.valor)}H${ancho}`} />
          <text x={margen - 8} y={nivel(marca.valor) + 4} text-anchor="end">{marca.texto}</text>
        {/each}
        {#each grafica.barras as b (b.indice)}
          {#if b.valor}
            <path class="columna" fill={`url(#${id}-barras)`} d={forma(b.indice, b.valor)}
              use:resaltar={{ atenuada: !!detalle && detalle.indice !== b.indice, conPuntero: puntero !== undefined }} />
          {/if}
        {/each}
        <circle class="marca-actual" cx={centro(grafica.actual)} cy={base + 4} r="2" />
        {#each [0, 6, 12, 18] as hora (hora)}
          <text x={margen + hora * paso} y={alto - 2}>{etiquetaHora(hora)}</text>
        {/each}
      </svg>

      <div class="horas" role="group" aria-label="Consumo por hora. Use las flechas para recorrer las horas.">
        {#each grafica.barras as b (b.indice)}
          <button type="button" class="hora-control" data-hora={b.indice} tabindex={(foco ?? grafica.actual) === b.indice ? 0 : -1}
            aria-label={`${b.hora} · ${b.etiqueta}${b.costo ? ` · ${b.costo}` : ''}`} aria-current={b.actual ? 'time' : undefined}
            onpointerenter={e => { if (e.pointerType !== 'touch') { puntero = b.indice; omitida = undefined; } }}
            onpointerleave={() => { puntero = undefined; }}
            onfocus={() => { foco = b.indice; puntero = undefined; omitida = undefined; }}
            onblur={() => { foco = undefined; }}
            onclick={() => { foco = b.indice; omitida = undefined; }}
            onkeydown={e => teclaHora(e, b.indice)}></button>
        {/each}
      </div>
      {#if detalle}
        <div class="detalle-hora" role="tooltip" aria-hidden="true" style:--ancla={`${centro(detalle.indice)}px`}>
          <strong>{detalle.hora}</strong>
          {#if detalle.valor !== undefined}
            <span><span use:contar={{ valor: detalle.valor, entrada: false, cambios: true }}>{detalle.valor}</span> {detalle.unidad}</span>
          {:else}<span>{detalle.etiqueta}</span>{/if}
          {#if detalle.costo}<small>{detalle.costo}</small>{/if}
        </div>
      {/if}
    </div>
  {:else}
    <p class="grafica-vacia">Sin consumo registrado hoy</p>
  {/if}

  {#if usoDelDia?.llamadas}
    {@const { horas, total } = usoDelDia}
    <details use:plegable>
      <summary>Ver datos por hora</summary>
      <table aria-label="Consumo por hora">
        <thead><tr><th scope="col">Hora</th><th scope="col">Llamadas</th><th scope="col">Tokens</th></tr></thead>
        <tbody>
          {#each horas.filter(h => h.llamadas) as h (h.hora)}
            <tr><th scope="row">{etiquetaHora(h.hora)}</th><td>{h.llamadas}</td><td>{h.tokens == null ? 'Sin datos' : abreviarTokens(h.tokens)}</td></tr>
          {/each}
        </tbody>
      </table>
    </details>
    {#if total.cache_lectura != null}<p>{abreviarTokens(total.cache_lectura)} tokens reutilizados de caché</p>{/if}
    {#if total.cache_escritura != null}<p>{abreviarTokens(total.cache_escritura)} tokens guardados en caché</p>{/if}
  {/if}
  {#if uso?.listado.ilegibles}<p role="status">Algunos registros de consumo no se pudieron leer.</p>{/if}

  <h4>Cuota por cuenta</h4>
  {#each cuotas as cuenta (cuenta.id)}
    <div class="cuenta">
      <strong>{cuenta.cuenta}</strong>
      {#each cuenta.ventanas as v (v.nombre)}
        <div class="ventana">
          <small>{v.nombre}{v.restante == null ? ' · Cuota sin datos' : ` · ${v.restante.toLocaleString('es-CR')} % disponible`}</small>
          {#if v.restante != null}
            <div class="medidor" role="meter" aria-label={`${cuenta.cuenta} · ${v.nombre}`} aria-valuemin={0} aria-valuemax={100} aria-valuenow={v.restante}>
              <span style:width={v.restante + '%'}></span>
            </div>
          {/if}
          <small>{v.marcaReinicio == null ? 'Reinicio sin datos' : `Reinicio ${fechaDeHoy(v.marcaReinicio, ahora)}`}</small>
        </div>
      {:else}<small>Cuota sin datos</small>{/each}
    </div>
  {:else}<p>Cuotas sin datos.</p>{/each}
</section>

<style>
  section { padding-block:12px; border-top:1px solid var(--linea); }
  h3 { margin:0 0 6px; font-size:14px; }
  .titulo,.cifras { display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; }
  h4 { margin:12px 0 4px; font-size:12px; border-top:1px solid var(--linea); padding-top:9px; }
  ul { margin:0; padding:0; list-style:none; }
  .eventos li+li,.cuenta+.cuenta { border-top:1px solid var(--linea); }
  .evento { display:flex; justify-content:space-between; align-items:baseline; gap:8px; text-align:start; width:100%; height:auto; padding:5px 4px; }
  .evento span { display:grid; min-width:0; }
  .evento strong,.cuenta strong { font-size:12px; overflow-wrap:anywhere; }
  .hora { text-align:end; flex:none; }
  small,p,details { font-size:11px; color:var(--txt3); }
  p { margin:5px 0; }
  .cifras { margin:4px 0; }
  .grafica { position:relative; margin-block:10px 6px; }
  .grafica,.cifras,table { font-variant-numeric:tabular-nums; }
  svg { display:block; width:100%; }
  svg text { fill:var(--txt3); font-size:11px; }
  .cuadricula { fill:none; stroke:var(--linea); stroke-dasharray:2 3; }
  .columna { transform-box:fill-box; transform-origin:center bottom; }
  .actual { fill:var(--acento); opacity:.15; }
  .marca-actual { fill:var(--acento); }
  .horas { position:absolute; inset:3px 0 auto var(--margen); height:calc(var(--base) - 3px); display:grid; grid-template-columns:repeat(24,minmax(0,1fr)); }
  .hora-control { display:block; appearance:none; padding:0; border:0; border-radius:4px; background:transparent; }
  .hora-control:hover { background:color-mix(in srgb,var(--acento) 12%,transparent); }
  .hora-control:focus-visible { outline:1px solid var(--acento); outline-offset:-1px; }
  .detalle-hora { position:absolute; inset-block-end:calc(100% + 2px); inset-inline-start:clamp(0px,calc(var(--ancla) - 76px),max(0px,calc(100% - 152px))); display:grid; gap:1px; width:max-content; max-width:100%; padding:5px 8px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--panel); color:var(--txt); font-size:11px; pointer-events:none; }
  .grafica-vacia { padding-block:14px 12px; margin-block-end:8px; text-align:center; border-bottom:1px solid var(--linea); }
  table { border-collapse:collapse; width:100%; margin-block:4px; }
  th,td { padding:3px 0; border-bottom:1px solid var(--linea); text-align:end; }
  th:first-child { text-align:start; }
  @media (prefers-reduced-motion: reduce) { .columna { transform:none !important; } }
  .cuenta,.ventana { display:grid; gap:3px; padding-block:4px; }
  .medidor { height:4px; border-radius:var(--r-control); background:var(--linea2); overflow:hidden; }
  .medidor span { display:block; height:100%; background:var(--txt2); }
  summary { cursor:default; }
</style>
