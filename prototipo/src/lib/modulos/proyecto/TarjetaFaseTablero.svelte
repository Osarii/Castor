<script lang="ts">
  import { etiquetaAhorroRtk } from '../persistente/resumenFases';
  import PastillaEstado from '$lib/ui/PastillaEstado.svelte';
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
  <summary>
    <strong>{titulo}</strong>
    <span class="secundario">{objetivoTitulo}</span>
    <PastillaEstado estado={revisando ? 'requiere_revision' : esperaDecision ? 'esperando_aprobacion' : fase.estado} texto={etiqueta} />
    {#if revisando || enCurso}
      <span>{revisando ? nombreRevisorFase(fase, avance) : nombreAgenteFase(fase, avance)}</span>
      {#if enCurso && pasoActual}<span class="secundario">Paso actual · {pasoActual.texto}</span>{/if}
    {/if}
    {#if columna === 'fallida' && motivo}<span class="secundario">{motivo}</span>{/if}
    {#if ahorroRtk}<span class="secundario">{ahorroRtk}</span>{/if}
    {#if propuestas.length}<span class="secundario">{propuestas.length} {propuestas.length === 1 ? 'propuesta' : 'propuestas'}</span>{/if}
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
  summary { cursor:pointer; padding:10px; }
  summary > span { display:block; margin-top:4px; }
  summary > strong { line-height:1.45; }
  .secundario, small { color:var(--txt2); font-size:var(--f-etiqueta); }
  .detalle { display:grid; gap:10px; padding:10px; border-top:1px solid var(--linea); }
  .detalle > button { justify-self:start; }
  ol { margin:0; padding-inline-start:18px; }
  li + li { margin-top:6px; }
  small { display:block; }
  h4, p { margin:0; }
  h4 { font-size:inherit; }
  p { margin-top:6px; white-space:pre-wrap; }
  .acciones { display:flex; gap:6px; flex-wrap:wrap; margin-top:6px; }
</style>
