<script lang="ts">
  import { tareasUI, type TareaVisible } from '$lib/estado';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import CaminosHoy from '$lib/modulos/hoy/CaminosHoy.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { ladosProyecto } from '$lib/modulos/hoy/portadaHoyModelo';
  import type { EstadoObjetivo, EstadoTarea } from '$lib/modulos/persistente/contrato';
  import { resumenCuentas } from './modelo';
  import { accionSeguimiento, estadoHazSeguimiento, faseActual, faseAtascada, metricasSeguimiento, motivoFase, planCerrado, planEnPausa } from './coordinadorVistaModelo';

  let { parte, proyecto, vinculados, activo, ocupado, accionEnCurso, actuar, refrescar, nuevo }: {
    parte: 'foco' | 'detalle'; proyecto: string; vinculados: TareaVisible[]; activo?: TareaVisible;
    ocupado: boolean; accionEnCurso: string; actuar: (id: string, tarea?: string) => void;
    refrescar: () => void; nuevo: () => void;
  } = $props();
  const objetivo = $derived(activo?.objetivo);
  const actual = $derived(objetivo && faseActual(objetivo));
  const faseEnAtencion = $derived(!!(actual && objetivo && faseAtascada(actual, objetivo)));
  const lados = $derived(objetivo && objetivo.tareas.length ? ladosProyecto(objetivo.tareas.map(t => ({
    estado: faseAtascada(t, objetivo!) && !planEnPausa(objetivo!) ? 'atencion'
      : t.estado === 'verificada' || t.estado === 'descartada' || (t.estado === 'en_curso' && !planEnPausa(objetivo!)) ? t.estado : 'pendiente',
  }))) : undefined);
  const accionPrincipal = $derived.by(() => {
    if (!objetivo) return;
    const accion = accionSeguimiento(objetivo);
    if (accion === 'reanudar' || !actual || !faseEnAtencion) return accion;
    return accionSeguimiento(objetivo, actual) === 'continuar' ? 'continuar' : 'ver-fase';
  });
  const tieneDetenerSecundario = $derived(accionPrincipal === 'continuar' || accionPrincipal === 'ver-fase');
  const metricas = $derived(metricasSeguimiento(vinculados));
  const anteriores = $derived(vinculados.filter(v => planCerrado(v.objetivo)));
  const otros = $derived(vinculados.filter(v => v.id !== activo?.id && !planCerrado(v.objetivo)));
  let anterioresAbiertos = $state(false), otrosAbiertos = $state(false);
  let figuraAnclada = $state<HTMLElement>();
  let textoAnclado = $state<HTMLElement>();
  const necesita = $derived(faseEnAtencion && !!objetivo && !planEnPausa(objetivo));

  function anclarTexto(nodo: HTMLElement) {
    textoAnclado = nodo.querySelector<HTMLElement>('.foco-pagina .texto') ?? undefined;
    return { destroy: () => { textoAnclado = undefined; } };
  }

  const estadoPlan: Record<EstadoObjetivo, string> = {
    en_curso: 'En marcha', pausado: 'En pausa', esperando_operador: 'Te necesita',
    bloqueado: 'Detenido', verificado: 'Terminado', cancelado: 'Cancelado',
  };
  const estadoFase: Record<EstadoTarea, string> = {
    en_curso: 'En marcha', pendiente: 'Pendiente', verificada: 'Lista', descartada: 'Descartada',
    esperando_aprobacion: 'Espera tu aprobación', fallida: 'Detenida', fallida_auditoria: 'Falló la revisión',
    auditoria_incompleta: 'Revisión incompleta', bloqueada: 'Bloqueada', parcial: 'Incompleta',
  };
</script>

{#snippet fases(v: TareaVisible)}
  <ol aria-label="Fases del plan" use:navegarFilas>
    {#each v.objetivo.tareas as t (t.id)}
      {@const estado = estadoHazSeguimiento(t.estado, t.revision_manual)}
      {@const motivo = motivoFase(t, v.objetivo)}
      {@const intervenir = accionSeguimiento(v.objetivo, t) === 'continuar'}
      {@const pausa = t.estado === 'en_curso' && planEnPausa(v.objetivo)}
      {@const necesita = faseAtascada(t, v.objetivo) && !pausa}
      <li>
        <FilaPagina nombre={t.plan_fase?.titulo || t.id}
          estado={pausa ? 'En pausa' : t.estado === 'pendiente' && necesita ? 'Te necesita' : estadoFase[t.estado]}
          tono={estado === 'terminado' ? 'listo' : estado === 'curso' && !pausa ? 'trabaja' : necesita ? 'atencion' : 'pendiente'}
          urge={intervenir}
          onclick={() => abrirTareaTablero(proyecto, v.id, t.id)}>
          {#snippet marca()}<span class="rombo" class:listo={estado === 'terminado'} class:curso={estado === 'curso' && !pausa} class:atencion={necesita} aria-hidden="true"></span>{/snippet}
          {#snippet acciones()}
            {#if intervenir}
              <BotonPagina variante="suave" tamano="fila" disabled={ocupado} aria-label={`Reanudar fase ${t.plan_fase?.titulo || t.id}`}
                onclick={() => actuar(v.id, t.id)}>Reanudar fase</BotonPagina>
            {/if}
          {/snippet}
        </FilaPagina>
        {#if motivo && (v.id !== activo?.id || t.id !== actual?.id)}<p class="motivo-fase">{motivo}</p>{/if}
      </li>
    {/each}
  </ol>
{/snippet}

{#snippet datos(v: TareaVisible)}
  <p>Cuentas de ejecución · {resumenCuentas(v.objetivo) || 'Predeterminadas'}</p>
  {#each v.objetivo.avisos as aviso}<p role="status">{aviso}</p>{/each}
{/snippet}

{#snippet planes(lista: TareaVisible[])}
  {#each lista as v (v.id)}
    {@const accion = accionSeguimiento(v.objetivo)}
    <details class="plan-anterior" use:plegable>
      <summary>{v.titulo} <small>· {v.objetivo.vencido ? 'Vencido' : estadoPlan[v.objetivo.estado]}</small></summary>
      {#if accion}
        <BotonPagina tamano="fila" variante="suave" disabled={ocupado} onclick={() => actuar(v.id)}>
          {accion === 'reanudar' ? 'Reanudar plan' : 'Detener'}
        </BotonPagina>
      {/if}
      {@render fases(v)}
      {@render datos(v)}
    </details>
  {/each}
{/snippet}

{#if parte === 'foco' && activo && objetivo}
  {@const listas = objetivo.tareas.filter(t => t.estado === 'verificada').length}
  {@const indice = actual ? objetivo.tareas.indexOf(actual) + 1 : 0}
  <div class="foco-seguimiento" class:atencion={necesita} class:trabaja={objetivo.estado === 'en_curso' && !planEnPausa(objetivo) && !necesita}
    use:anclarTexto>
    {#if necesita && lados}<CaminosHoy figura={figuraAnclada} texto={textoAnclado} lados={lados.length} />{/if}
    {#snippet figura()}
      {#if lados}<div bind:this={figuraAnclada} role="img" aria-label={`${listas} de ${objetivo.tareas.length} fases listas`}><FiguraProyecto {lados} /></div>{/if}
    {/snippet}
    <FocoPagina titulo={activo.titulo} contexto={activo.proyecto.nombre}
      detalle={planEnPausa(objetivo) ? 'En pausa' : faseEnAtencion ? 'Te necesita' : estadoPlan[objetivo.estado]}
      dato={actual ? `Fase ${indice} de ${objetivo.tareas.length} · ${actual.plan_fase?.titulo || actual.id}` : undefined}
      figura={lados ? figura : undefined}>
      {#snippet acciones()}
        {#if actual && motivoFase(actual, objetivo)}<p class="motivo-foco">{motivoFase(actual, objetivo)}</p>{/if}
        {#if accionPrincipal === 'ver-fase' && actual}
          <BotonPagina onclick={() => abrirTareaTablero(proyecto, activo!.id, actual!.id)}>Ver fase</BotonPagina>
        {:else if accionPrincipal}
          <BotonPagina disabled={ocupado} onclick={() => actuar(activo!.id, accionPrincipal === 'continuar' ? actual?.id : undefined)}>
            {accionEnCurso === accionPrincipal ? (accionPrincipal === 'detener' ? 'Deteniendo…' : 'Reanudando…')
              : accionPrincipal === 'detener' ? 'Detener' : accionPrincipal === 'reanudar' ? 'Reanudar plan' : 'Reanudar fase'}
          </BotonPagina>
        {/if}
        {#if tieneDetenerSecundario}
          <BotonPagina variante="suave" disabled={ocupado} onclick={() => actuar(activo!.id)}>Detener</BotonPagina>
        {:else}
          <BotonPagina variante="suave" disabled={ocupado} onclick={nuevo}>Preparar otro pedido</BotonPagina>
        {/if}
        {#if accionPrincipal === 'continuar' || accionPrincipal === 'reanudar'}
          <p class="nota-cuota">Continuar puede consumir cuota.</p>
        {/if}
      {/snippet}
    </FocoPagina>
  </div>
{:else if parte === 'detalle'}
  {#key proyecto}
    <SeccionPagina titulo={activo ? 'Fases' : 'Seguimiento'}>
      {#snippet accion()}
        <BotonPagina tamano="fila" variante="discreto" disabled={ocupado || tareasUI.cargando} onclick={refrescar}>
          {tareasUI.cargando ? 'Actualizando…' : 'Actualizar estados'}
        </BotonPagina>
        {#if tieneDetenerSecundario}
          <BotonPagina tamano="fila" variante="discreto" disabled={ocupado} onclick={nuevo}>Preparar otro pedido</BotonPagina>
        {/if}
      {/snippet}
      {#if tareasUI.error}<p role="alert">{tareasUI.error}</p>{/if}
      {#if activo}
        {@render fases(activo)}
        {@render datos(activo)}
      {:else if !tareasUI.cargado && tareasUI.cargando}
        <CargaEscritorio mensaje="Cargando seguimiento…" />
      {:else if !vinculados.length && !tareasUI.error}
        <p role="status">Este proyecto todavía no tiene planes.</p>
      {/if}
      {#if vinculados.length}
        <p class="cuentas">{metricas.enCurso} en marcha · {metricas.necesitan} {metricas.necesitan === 1 ? 'fase que te necesita' : 'fases que te necesitan'} · {metricas.verificados} {metricas.verificados === 1 ? 'terminado' : 'terminados'}</p>
      {/if}
    </SeccionPagina>
    {#if otros.length}
      <SeccionPagina titulo="Otros planes" cuenta={otros.length} plegable bind:abierta={otrosAbiertos}>
        {@render planes(otros)}
      </SeccionPagina>
    {/if}
    {#if anteriores.length}
      <SeccionPagina titulo="Planes anteriores" cuenta={anteriores.length} plegable bind:abierta={anterioresAbiertos}>
        {@render planes(anteriores)}
      </SeccionPagina>
    {/if}
  {/key}
{/if}

<style>
  .foco-seguimiento { position:relative; padding-block:10px; }
  .foco-seguimiento.atencion { padding-block:44px; }
  .foco-seguimiento :global(.foco-pagina) { min-height:min(360px, 48vh); }
  .foco-seguimiento :global(.con-figura) { grid-template-columns:minmax(100px, .85fr) minmax(0, 1.65fr); }
  .foco-seguimiento :global(.figura) { inline-size:min(100%,340px,43vh); }
  .foco-seguimiento :global(.detalle) { font-weight:600; }
  .foco-seguimiento.trabaja :global(.detalle) { color:var(--hoy-verde); }
  .foco-seguimiento.atencion :global(.contexto) { color:var(--hoy-rojo-texto); }
  .motivo-foco, .nota-cuota { width:100%; }
  .nota-cuota { font-size:13px; }
  ol { display:grid; gap:1px; list-style:none; padding:0; margin:0 0 14px; }
  li { position:relative; min-width:0; }
  li:not(:last-child)::after { content:''; position:absolute; inset-block:36px -21px; inset-inline-start:20px; width:1px; background:var(--figura-pendiente); pointer-events:none; }
  .rombo { width:9px; height:9px; transform:rotate(45deg); background:var(--figura-pendiente); }
  .rombo.listo { background:var(--figura-lista); }
  .rombo.curso { background:var(--figura-curso); }
  .rombo.atencion { background:var(--figura-atencion); }
  .motivo-fase { margin-inline-start:58px; padding-bottom:8px; }
  .cuentas { margin-top:12px; font-size:13px; }
  small { font-size:14px; color:var(--txt2); }
  p, summary { margin:0; overflow-wrap:anywhere; }
  p { color:var(--txt2); }
  summary { padding-block:5px; font-size:16px; cursor:default; }
  [role="alert"] { color:var(--hoy-rojo-texto); }
  @container (max-width:640px) {
    .foco-seguimiento > :global(canvas) { display:none; }
    .foco-seguimiento.atencion { padding-block:10px; }
  }
  @container (max-width:520px) {
    .foco-seguimiento :global(.foco-pagina.con-figura) { grid-template-columns:65px minmax(0,1fr); align-items:start; min-height:0; }
  }
</style>
