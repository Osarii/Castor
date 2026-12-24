<script lang="ts">
  import { onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { fotogramas } from '$lib/ui/movimiento';
  import { conPlazo } from '$lib/util/conPlazo';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import Camino from '$lib/modulos/ajustes/dibujo/Camino.svelte';
  import Prisma from '$lib/modulos/ajustes/dibujo/Prisma.svelte';
  import { lecturasCuotas } from './estado';
  import { fechaLectura, nombres, type CuentaCuota } from './modelo';
  import { filasCuota, focoCuotas, type FilaCuota } from './cuotasVistaModelo';
  import { formatoUsd } from './usoLocalModelo';
  import { servicioCuotas } from './servicio';

  let cuentas = $state<CuentaCuota[]>([]);
  let error = $state('');
  let cargando = $state(true);
  let elegida = $state('');
  let consultando = $state('');
  let fallo = $state<{ id: string; texto: string }>();

  const filas = $derived(filasCuota(cuentas, $lecturasCuotas));
  const foco = $derived(focoCuotas(filas));
  const activa = $derived(filas.find(f => f.id === elegida) ?? filas[0]);
  const conDato = $derived(filas.filter(f => f.restante !== null));
  const ultima = $derived(filas.reduce((n, f) => Math.max(n, f.lectura?.recibidoEn ?? 0), 0));

  async function listar() {
    cargando = true;
    error = '';
    try {
      cuentas = await conPlazo(servicioCuotas.listar(), 'La lista de cuentas tardó demasiado.');
      const primera = cuentas.find(c => `${c.proveedor}:${c.id}` === elegida) ?? cuentas[0];
      if (primera) elegir(`${primera.proveedor}:${primera.id}`, primera);
    } catch { error = 'No se pudieron leer las cuentas locales de Quimera.'; }
    finally { cargando = false; }
  }
  onMount(() => { void listar(); });

  /** Codex abre su servidor y cuesta: ese solo se consulta a pedido. */
  function elegir(id: string, cuenta: CuentaCuota) {
    elegida = id;
    if (cuenta.proveedor !== 'codex' && !$lecturasCuotas[id]) void consultar(id, cuenta);
  }
  async function consultar(id: string, cuenta: CuentaCuota) {
    if (consultando) return;
    consultando = id;
    fallo = undefined;
    try { await servicioCuotas.consultar(cuenta.proveedor, cuenta.id); }
    catch { fallo = { id, texto: 'No se pudo verificar la cuota. Volvé a consultar.' }; }
    finally { consultando = ''; }
  }

  const ALTO = 150;
  const cifra = (f: FilaCuota) => {
    const semana = f.ventanas[1];
    if (f.agotada) return 'Agotada';
    if (semana.restante !== null && !semana.reinicioPasado) return `${Math.round(semana.restante)} %`;
    if (semana.tokensLocales !== null) return `${Intl.NumberFormat('es-CR', { notation: 'compact', maximumFractionDigits: 1 }).format(semana.tokensLocales)}`;
    return f.lectura ? 'Sin dato' : 'Sin leer';
  };
  const leer = (f: FilaCuota) => f.ventanas.map(v => `${v.nombre === 'Sesión' ? '5 horas' : 'semana'}: ${v.restante === null ? v.motivo.toLowerCase() : `queda ${Math.round(v.restante)} %`}`).join(', ');
  const llenar = (nodo: SVGElement, orden: number) => {
    if (movimientoReducido()) return;
    const marcha = fotogramas(nodo as unknown as HTMLElement, [{ clipPath: 'inset(100% 0 0 0)' }, { clipPath: 'inset(0 0 0 0)' }], .6, 'expo.out', .15 + orden * .06);
    return { destroy: marcha.matar };
  };
</script>

{#snippet dibujo(ancho: number)}
  {#if !filas.length}
    <div class="hueco">{#if cargando}<CargaEscritorio mensaje="Leyendo cuentas…" />{:else}<p>{error ? 'Sin cuentas para mostrar.' : 'Cuando agregués una cuenta, acá ves cuánto le queda.'}</p>{/if}</div>
  {:else}
    {@const porFila = Math.max(1, Math.min(filas.length, Math.floor(ancho / 128)))}
    {#each Array.from({ length: Math.ceil(filas.length / porFila) }, (_, i) => filas.slice(i * porFila, (i + 1) * porFila)) as grupo, g (g)}
      <div class="grupo" style:grid-template-columns="repeat({porFila},minmax(0,1fr))">
        {#each grupo as f, i (f.id)}
          <button type="button" class="cuenta" aria-pressed={activa?.id === f.id} aria-label={`${nombres[f.cuenta.proveedor]} ${f.cuenta.nombre}. ${leer(f)}`} onclick={() => elegir(f.id, f.cuenta)}>
            <svg width="128" height={ALTO + 30} aria-hidden="true">
              {#each [[1, 6, 48, 22], [0, 88, 16, 11]] as [n, x, w, d] (n)}
                {@const v = f.ventanas[n]}
                {@const queda = v.reinicioPasado ? null : v.restante}
                <Prisma {x} y={ALTO + 20} ancho={w} alto={ALTO} {d} hueca />
                {#if queda !== null}<g use:llenar={g * porFila + i}><Prisma {x} y={ALTO + 20} ancho={w} alto={Math.max(5, ALTO * queda / 100)} {d} tono={queda < 10 ? 'rojo' : 'lista'} /></g>{/if}
              {/each}
            </svg>
            <strong>{nombres[f.cuenta.proveedor]}</strong><span title={f.cuenta.nombre}>{f.cuenta.nombre}</span>
            <b class:rojo={f.agotada}>{consultando === f.id ? '…' : cifra(f)}</b>
          </button>
        {/each}
        <svg class="piso" width={ancho} height="20" aria-hidden="true"><Camino puntos={[[8, 10], [Math.max(60, ancho * grupo.length / porFila - 14), 10]]} tono={grupo.some(f => f.agotada) ? 'corte' : grupo.some(f => f.restante !== null) ? 'luz' : 'quieto'} retraso={1.2} /></svg>
      </div>
    {/each}
  {/if}
{/snippet}

<PantallaAjuste titulo={error && !filas.length ? 'No se pudieron leer las cuentas' : filas.length ? foco.titulo : cargando ? 'Leyendo tus cuentas' : 'Sin cuentas todavía'}
  detalle={error ? `${error}${filas.length ? ' Lo que ves es lo último que se leyó.' : ''}` : filas.length ? foco.detalle : cargando ? undefined : 'Agregá una cuenta de agente para ver su cuota.'} alerta={!!error}
  {dibujo} encabezado="Lo que queda" estado={filas.length ? 'Semana y 5 horas' : undefined} ocupado={cargando}
  datos={filas.length ? [['Con cuota', conDato.length ? `${conDato.filter(f => !f.agotada).length} de ${conDato.length} leídas` : 'Sin dato'], ['Vuelve primero', foco.vuelve], ['Última lectura', ultima ? new Date(ultima).toLocaleTimeString('es-CR', { hour: 'numeric', minute: '2-digit' }) : '—']] : []}>
  {#snippet acciones()}
    {#if !filas.length && !cargando && !error}<button type="button" class="aj-b grande lleno" onclick={() => irSeccion('llaves')}>Abrir Cuentas</button>{/if}
    <button type="button" class="aj-b grande" disabled={cargando} onclick={listar}>{error ? 'Reintentar' : 'Actualizar cuentas'}</button>
  {/snippet}
  {#if activa}
    {@const [sesion, semana] = activa.ventanas}
    <LineaAjuste titulo={`${nombres[activa.cuenta.proveedor]} · ${activa.cuenta.nombre}`} detalle={`${activa.lectura?.datos?.planType ? `Plan ${activa.lectura.datos.planType}. ` : ''}Recibido: ${fechaLectura(activa.lectura)}`}>
      {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b" title="Mínimo cinco minutos entre consultas por cuenta" disabled={!!consultando} onclick={() => consultar(activa.id, activa.cuenta)}>{consultando === activa.id ? 'Consultando…' : 'Consultar'}</button>{/snippet}
      <dl aria-live="polite" aria-busy={consultando === activa.id}>
        {#each [['5 horas', sesion], ['Semana', semana]] as const as [nombre, v] (nombre)}
          <div><dt>{nombre}</dt><dd class:rojo={v.restante === 0 && !v.reinicioPasado}>
            {#if v.reinicioPasado}Ya se reinició. Volvé a consultar.
            {:else if v.restante !== null}{v.restante === 0 ? 'Agotada' : `Queda ${Math.round(v.restante)} %`}{v.reinicio === 'Sin dato' ? '' : ` · se reinicia ${v.reinicio}`}
            {:else if v.tokensLocales !== null}{v.tokensLocales.toLocaleString('es-CR')} tokens usados en esta compu
            {:else}{v.motivo}{/if}
            {#if v.costoApi}<span title={v.costoApi.modelosSinTarifa.length ? `Sin tarifa conocida: ${v.costoApi.modelosSinTarifa.join(', ')}` : 'Tarifas públicas por millón de tokens'}> · ≈ {formatoUsd(v.costoApi.usd)} si fuera por API{v.costoApi.modelosSinTarifa.length ? ' (parcial)' : ''}</span>{/if}
          </dd></div>
        {/each}
      </dl>
      {#if activa.lectura?.motivo}<p class="aj-aviso">{activa.lectura.motivo}</p>{/if}
      {#if activa.cuenta.proveedor === 'claude' && activa.lectura && !activa.lectura.datos}<p class="aj-aviso">Claude no les dice a otras apps cuánto queda. El costo sale del historial de esta compu.</p>{/if}
      {#if fallo?.id === activa.id}<p class="aj-aviso mal" role="alert">{fallo.texto}{activa.lectura?.datos ? ' Lo que ves es la lectura anterior.' : ''}</p>{/if}
    </LineaAjuste>
    <p class="aj-nota">La columna ancha es la semana y la delgada, las 5 horas. Codex se consulta a pedido, cada cinco minutos como mínimo, y puede contactar a OpenAI. Dos cuentas pueden compartir la misma suscripción. Las lecturas duran hasta que cerrés Quimera.</p>
  {/if}
</PantallaAjuste>

<style>
  .hueco { display:grid; place-items:center; min-height:180px; color:var(--txt2); }
  .hueco p { margin:0; }
  .grupo { position:relative; display:grid; }
  .grupo + .grupo { margin-top:24px; }
  .cuenta { display:flex; flex-direction:column; align-items:flex-start; min-width:0; height:auto; padding:0 6px 10px 0; border-radius:0; text-align:start; font:400 15px/1.4 var(--sans); color:var(--txt2); }
  .cuenta > svg { display:block; max-width:100%; margin-bottom:24px; overflow:visible; }
  .cuenta strong { padding-inline-start:6px; font-size:16px; font-weight:600; color:var(--txt); }
  .cuenta span { max-width:100%; padding-inline-start:6px; box-sizing:border-box; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .cuenta b { margin-inline-start:6px; padding:2px 0 5px; border-bottom:3px solid transparent; font:700 27px/1.15 var(--titulo); color:var(--hoy-titulo); white-space:nowrap; font-variant-numeric:tabular-nums; }
  .cuenta b.rojo, dd.rojo { color:var(--hoy-rojo-texto); }
  .cuenta:hover b { border-color:var(--aj-hilo); }
  .cuenta[aria-pressed='true'] b { border-color:var(--hoy-titulo); }
  .cuenta:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  .piso { position:absolute; left:0; top:174px; pointer-events:none; overflow:visible; }
  dl { display:grid; gap:4px; margin:8px 0 2px; font-size:15px; }
  dl div { display:flex; gap:12px; }
  dt { flex:0 0 70px; color:var(--txt2); }
  dd { margin:0; min-width:0; overflow-wrap:anywhere; }
</style>
