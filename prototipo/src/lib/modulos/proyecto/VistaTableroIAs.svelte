<script lang="ts">
  import { tituloRonda } from '../tablero/tableroModelo';
  import { getContext } from 'svelte';
  import { leerDatosTablero, observarTablero, type TareaVisible } from '$lib/estado/tareas.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { reservaContinuarFase } from '../persistente/accionesFaseModelo';
  import { puedeIntegrarFase } from '../persistente/faseModelo';
  import { ejecucionAutomatica } from '../persistente/modelo';
  import { columnaFase, columnasTablero, type ColumnaTablero } from './tableroModelo';
  import type { PropuestaTablero, TarjetaManual } from './tarjetasManualesModelo';
  import TarjetaFaseTablero from './TarjetaFaseTablero.svelte';
  import TarjetasManualesTablero from './TarjetasManualesTablero.svelte';

  let { proyectoId, tareas, manuales, decisiones, error, guardarManuales, resolver, nuevaTarea, abrir }: {
    proyectoId: string; tareas: TareaVisible[]; manuales: TarjetaManual[]; decisiones: string[]; error: string;
    guardarManuales: (tarjetas: TarjetaManual[]) => void; resolver: (propuesta: PropuestaTablero, aceptar: boolean) => void;
    nuevaTarea: (texto: string) => void; abrir: (objetivo: string, fase: string, evento: MouseEvent) => void;
  } = $props();
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  $effect(() => { if (visible()) return observarTablero(proyectoId); });
  const columnas = Object.keys(columnasTablero) as ColumnaTablero[];
  const claveFase = (objetivo: string, fase: string) => JSON.stringify([objetivo, fase]);
  const lecturas = $derived(new Map(leerDatosTablero().map(lectura => [claveFase(lectura.objetivo_id, lectura.fase_id), lectura])));
  const fases = $derived(tareas.flatMap(tarea => {
    const { id, objetivo } = tarea;
    const titulo = tituloRonda(tarea);
    const requiereOperador = !objetivo.cancelado && !objetivo.vencido && !ejecucionAutomatica(objetivo);
    const verificadas = new Set(objetivo.tareas.filter(fase => fase.estado === 'verificada').map(fase => fase.id));
    return objetivo.tareas.flatMap(fase => {
      const clave = claveFase(id, fase.id);
      const datos = lecturas.get(clave);
      const lectura = datos && (datos.mision ?? null) !== (fase.mision ?? null)
        ? { ...datos, avance: null, revisando: false }
        : datos;
      const esperaDecision = requiereOperador && (puedeIntegrarFase(fase) ||
        (reservaContinuarFase(fase) && (fase.depende_de ?? []).every(id => verificadas.has(id))));
      const columna = columnaFase(fase.estado, lectura?.revisando, esperaDecision);
      return columna ? [{ id, clave, titulo, fase, lectura, columna }] : [];
    });
  }));
  const uid = $props.id();
  const porColumna = $derived(columnas.map(columna => {
    const tarjetas = fases.filter(fase => fase.columna === columna);
    return { columna, tarjetas, cuantas: tarjetas.length + (columna === 'pendiente' ? manuales.length : 0) };
  }));
  // Las columnas vacías se angostan y dejan el lugar a las que tienen algo.
  const anchos = $derived(porColumna.map(c => c.cuantas || c.columna === 'pendiente' || !fases.length ? 'minmax(176px, 1fr)' : 'minmax(84px, 128px)').join(' '));
</script>

{#if error}<EstadoVacio tipo="error" titulo={error} />{/if}
<!-- svelte-ignore a11y_no_noninteractive_tabindex (Permite desplazar las columnas con teclado.) -->
<div class="columnas" role="region" aria-label="Columnas del tablero" tabindex="0" style:grid-template-columns={anchos}>
  {#each porColumna as { columna, tarjetas, cuantas } (columna)}
    <section class="columna" class:nada={!cuantas} aria-labelledby={`${uid}-${columna}`}>
      <h3 id={`${uid}-${columna}`}>{columnasTablero[columna].titulo}{#if cuantas} <small>{cuantas}</small>{/if}</h3>
      {#if tarjetas.length}
        <ul aria-label="Fases">
          {#each tarjetas as { id, clave, titulo, fase, lectura } (clave)}
            <li>
              <TarjetaFaseTablero objetivoId={id} objetivoTitulo={tareas.length > 1 ? titulo : ''} {fase} {columna} {lectura} {decisiones} {resolver}
                abrir={evento => abrir(id, fase.id, evento)} />
            </li>
          {/each}
        </ul>
      {:else if !cuantas}
        <p class="solo-lector">{columnasTablero[columna].vacio}</p>
      {/if}
      {#if columna === 'pendiente'}
        <TarjetasManualesTablero tarjetas={manuales} guardar={guardarManuales} {nuevaTarea} />
      {/if}
    </section>
  {/each}
</div>

<style>
  .columnas { display:grid; gap:clamp(14px, 2cqi, 26px); align-items:start; min-width:0; overflow-x:auto; padding:2px 10px 12px; margin-inline:-10px; scrollbar-width:thin; }
  .columnas:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; border-radius:12px; }
  .columna { min-width:0; }
  h3 { margin:0 0 8px; color:var(--hoy-titulo); font-size:20px; font-weight:700; line-height:1.15; }
  h3 small { margin-inline-start:4px; color:var(--txt2); font:600 15px var(--sans); }
  .nada h3 { color:var(--txt2); }
  ul { display:grid; margin:0; padding:0; list-style:none; }
  .solo-lector { position:absolute; inline-size:1px; block-size:1px; overflow:hidden; clip-path:inset(50%); }
</style>
