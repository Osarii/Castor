<script lang="ts">
  import { avisos, limpiarAvisosLocales, limpiarDatosLocalesDispositivos, limpiarDatosLocalesTrabajos, trabajos } from '$lib/estado';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import FiguraCamino from '$lib/modulos/ajustes/dibujo/FiguraCamino.svelte';
  import { seisLados } from '$lib/modulos/ajustes/dibujo/piezas';

  let { telefonos }: { telefonos: number } = $props();
  let borrado = $state(false);

  function borrarDatosLocales() {
    limpiarDatosLocalesTrabajos();
    limpiarDatosLocalesDispositivos();
    limpiarAvisosLocales();
    borrado = true;
  }
</script>

{#snippet dibujo(ancho: number)}
  <FiguraCamino {ancho} lados={seisLados('lista')} filas={[{ titulo: 'Tu audio', dice: 'No se comparte', tono: 'quieto' }, { titulo: 'Analíticas', dice: 'No hay', tono: 'quieto' }]} />
{/snippet}

<PantallaAjuste titulo="Sin analíticas" detalle="Tu audio no se comparte." {dibujo} encabezado="Privacidad" estado="Protegida"
  datos={[['Trabajos cargados', trabajos.cargado ? String(trabajos.lista.length) : 'Sin dato'], ['Avisos cargados', avisos.cargado ? String(avisos.lista.length) : 'Sin dato'], ['Teléfonos', String(telefonos)]]}>
  <LineaAjuste titulo="Qué guarda la app" detalle="El estado reciente de los trabajos, los avisos pendientes y la lista de equipos vinculados." />
  <LineaAjuste titulo="Datos de esta compu" detalle="Limpia los filtros, los avisos temporales y los vínculos guardados acá.">
    {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b" onclick={borrarDatosLocales}>Borrar datos locales</button>{/snippet}
    {#if borrado || trabajos.datosBorrados}<p class="aj-aviso" role="status">Listo. Se limpiaron los filtros, los avisos temporales y los teléfonos guardados acá.</p>{/if}
  </LineaAjuste>
</PantallaAjuste>
