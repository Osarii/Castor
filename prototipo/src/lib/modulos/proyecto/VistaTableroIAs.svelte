<script lang="ts">
  import { getContext } from 'svelte';
  import { leerDatosTablero, observarTablero, type TareaVisible } from '$lib/estado/tareas.svelte';
  import { colorEstado } from '$lib/ui/estadoColorModelo';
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
  const fases = $derived(tareas.flatMap(({ id, titulo, objetivo }) => {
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
</script>

{#if error}<EstadoVacio tipo="error" titulo={error} />{/if}
<!-- svelte-ignore a11y_no_noninteractive_tabindex (Permite desplazar las columnas con teclado.) -->
<div class="columnas" role="region" aria-label="Columnas del tablero" tabindex="0">
  {#each columnas as columna (columna)}
    {@const tarjetas = fases.filter(fase => fase.columna === columna)}
    <section class="columna" aria-labelledby={`${uid}-${columna}`} style:--estado={colorEstado(columna === 'revisando' ? 'requiere_revision' : columna)}>
      <h3 id={`${uid}-${columna}`}>{columnasTablero[columna].titulo}</h3>
      {#if columna === 'pendiente'}
        <TarjetasManualesTablero tarjetas={manuales} guardar={guardarManuales} {nuevaTarea} />
      {/if}
      {#if tarjetas.length}
        <ul aria-label="Fases">
          {#each tarjetas as { id, clave, titulo, fase, lectura } (clave)}
            <li>
              <TarjetaFaseTablero objetivoId={id} objetivoTitulo={titulo} {fase} {columna} {lectura} {decisiones} {resolver}
                abrir={evento => abrir(id, fase.id, evento)} />
            </li>
          {/each}
        </ul>
      {:else if columna !== 'pendiente' || !manuales.length}
        <p>{columnasTablero[columna].vacio}</p>
      {/if}
    </section>
  {/each}
</div>

<style>
  .columnas { display:grid; grid-template-columns:repeat(5, minmax(216px, 1fr)); gap:10px; overflow-x:auto; align-items:start; padding:2px 2px 12px; }
  .columna { display:grid; align-content:start; gap:8px; min-height:116px; min-width:0; border:1px solid var(--linea); border-radius:var(--r-tarjeta); padding:10px; background:var(--superficie-secundaria); font-size:var(--f-cuerpo); }
  h3 { margin:0; font-size:var(--f-cuerpo); color:var(--estado); }
  ul { margin:0; padding:0; display:grid; gap:8px; list-style:none; }
  li { border:1px solid var(--linea); border-radius:var(--r-tarjeta); background:var(--superficie); }
  p { margin:4px 0; color:var(--txt2); }
</style>
