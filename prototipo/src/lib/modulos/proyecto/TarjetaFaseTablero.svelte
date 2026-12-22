<script lang="ts">
  import { etiquetaAhorroRtk } from '../persistente/resumenFases';
  import { plegable } from '$lib/ui/transicion';
  import { nombreAgenteFase, nombreRevisorFase } from '../hoy/planVivoHoyModelo';
  import type { TareaObjetivo } from '../persistente/contrato';
  import type { LecturaFaseTablero } from '$lib/servicios/planVivo';
  import { estadosFase, motivoFasePortada, motivoLegible, pasosTablero, separarRelevo, tituloCortoFase, type ColumnaTablero } from './tableroModelo';
  import { propuestaFase, type PropuestaTablero } from './tarjetasManualesModelo';
  import NotasRelevoTablero from './NotasRelevoTablero.svelte';

  let { objetivoId, objetivoTitulo, fase, columna, lectura, decisiones, resolver, abrir }: {
    objetivoId: string; objetivoTitulo: string; fase: TareaObjetivo; columna: ColumnaTablero;
    lectura?: LecturaFaseTablero; decisiones: string[];
    resolver: (propuesta: PropuestaTablero, aceptar: boolean) => void; abrir: (evento: MouseEvent) => void;
  } = $props();
  const ahorroRtk = $derived(etiquetaAhorroRtk(fase.uso_intentos?.at(-1)?.uso_observado?.rtk_tokens_ahorrados));
  const titulo = $derived(fase.plan_fase?.titulo || tituloCortoFase(fase.criterio) || 'Fase sin título');
  const avance = $derived(lectura?.avance ?? undefined);
  const pasos = $derived(pasosTablero(fase, lectura));
  const pasoActual = $derived(pasos.find(paso => paso.indice === avance?.avance.paso_actual));
  const revisando = $derived(columna === 'revisando');
  const enCurso = $derived(columna === 'en_curso');
  const esperaDecision = $derived(columna === 'fallida' && ['pendiente', 'esperando_aprobacion', 'verificada'].includes(fase.estado));
  const etiqueta = $derived(revisando ? 'En revisión' : esperaDecision ? 'Espera tu decisión' : estadosFase[fase.estado][1]);
  const motivo = $derived.by(() => {
    if (!esperaDecision) return motivoFasePortada(fase);
    if (fase.estado === 'verificada') return 'La fase está verificada y espera que decidas si integrar los cambios.';
    const detalle = motivoLegible(fase.motivo);
    return detalle && detalle !== 'Hay información adicional sobre esta fase.' ? detalle : 'Revisa la fase para decidir cómo seguir.';
  });
  const relevos = $derived((lectura?.notas ?? []).map(separarRelevo));
  const notas = $derived(relevos.map(relevo => relevo.nota).filter(nota => nota.texto));
  const propuestas = $derived([...new Set(relevos.flatMap(relevo => relevo.propuestas))]
    .map(texto => propuestaFase(objetivoId, fase.id, texto)).filter(propuesta => !decisiones.includes(propuesta.id)));
  const etiquetaPaso = { pendiente: 'Pendiente', en_curso: 'En curso', hecho: 'Hecho' } as const;
</script>

<details use:plegable>
  <summary data-columna={columna}>
    <i aria-hidden="true"></i>
    <span class="cara">
      <strong>{titulo}</strong>
      {#if objetivoTitulo}<span>{objetivoTitulo}</span>{/if}
      {#if columna === 'fallida'}<span class="estado">{etiqueta}</span>{#if motivo}<span>{motivo}</span>{/if}{/if}
      {#if revisando || enCurso}
        <span class="estado">{revisando ? nombreRevisorFase(fase, avance) : nombreAgenteFase(fase, avance)}</span>
        {#if enCurso && pasoActual}<span>{pasoActual.texto}</span>{/if}
      {/if}
      {#if ahorroRtk}<span>{ahorroRtk}</span>{/if}
      {#if propuestas.length}<span>{propuestas.length} {propuestas.length === 1 ? 'propuesta' : 'propuestas'}</span>{/if}
    </span>
  </summary>
  <div class="detalle">
    {#if pasos.length}
      <ol aria-label="Pasos de la fase">
        {#each pasos as paso (paso.indice)}
          <li>{paso.texto} <small>{etiquetaPaso[paso.estado]}</small></li>
        {/each}
      </ol>
    {/if}
    <NotasRelevoTablero {notas} />
    {#if propuestas.length}
      <section aria-label="Propuestas">
        <h4>Propuestas</h4>
        {#each propuestas as propuesta (propuesta.id)}
          <p>{propuesta.texto}</p>
          <div class="acciones">
            <button class="control-vista" onclick={() => resolver(propuesta, true)}>Aceptar</button>
            <button class="control-vista" onclick={() => resolver(propuesta, false)}>Descartar</button>
          </div>
        {/each}
      </section>
    {/if}
    <button class="control-vista" onclick={abrir}>Abrir fase</button>
  </div>
</details>

<style>
  details { overflow-wrap:anywhere; }
  summary { display:grid; grid-template-columns:13px minmax(0, 1fr); gap:12px; margin-inline:-10px; padding:10px; border-radius:12px; list-style:none; cursor:default; }
  summary::-webkit-details-marker { display:none; }
  summary:hover, details[open] > summary { background:var(--hoy-fila); }
  summary:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  i { inline-size:11px; block-size:11px; margin-top:5px; border-radius:2.5px; background:var(--figura-pendiente); transform:rotate(45deg); }
  [data-columna='verificada'] i { background:var(--figura-lista); }
  :is([data-columna='en_curso'], [data-columna='revisando']) i { background:var(--figura-curso); }
  [data-columna='fallida'] i { background:var(--figura-atencion); }
  strong { display:block; font-size:15px; font-weight:600; line-height:1.35; }
  .cara > span, small { display:block; margin-top:2px; color:var(--txt2); font-size:14px; line-height:1.4; }
  .cara > .estado { color:var(--hoy-verde); }
  [data-columna='fallida'] .estado { color:var(--hoy-rojo-texto); }
  .detalle { display:grid; gap:12px; padding:8px 0 14px 15px; font-size:14px; }
  .detalle > button { justify-self:start; }
  ol { margin:0; padding-inline-start:18px; }
  li + li { margin-top:6px; }
  h4, p { margin:0; }
  h4 { color:var(--hoy-titulo); font:600 14px var(--sans); letter-spacing:0; }
  p { margin-top:4px; white-space:pre-wrap; }
  .acciones { display:flex; gap:6px; flex-wrap:wrap; margin-top:8px; }
</style>
