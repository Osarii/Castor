<script lang="ts">
  import { irVistaTrabajos, trabajos } from '$lib/estado';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import FiguraCamino from '$lib/modulos/ajustes/dibujo/FiguraCamino.svelte';

  let { cargando, alReintentar }: { cargando: boolean; alReintentar: () => void } = $props();
  const perfil = $derived(trabajos.perfil);
  const nota = new Intl.NumberFormat('es-CR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
</script>

{#snippet dibujo(ancho: number)}
  <!-- Cinco lados: uno por cada punto de la calificación. -->
  <FiguraCamino {ancho} lados={Array.from({ length: 5 }, (_, i) => perfil && i < Math.round(perfil.puntuacion) ? 'lista' as const : 'pendiente' as const)} numero={perfil && perfil.puntuacion > 0 ? nota.format(perfil.puntuacion) : ''}
    filas={perfil && perfil.puntuacion > 0 && perfil.senales.length ? perfil.senales.slice(0, 3).map(s => ({ titulo: s.valor, dice: s.etiqueta, tono: 'firme' as const })) : [{ titulo: 'Sin calificaciones', dice: 'Llegan al cerrar tu primer trabajo', tono: 'quieto' }]} />
{/snippet}

{#if perfil}
  <PantallaAjuste titulo={perfil.nombre} {dibujo} encabezado="Perfil de consultor" estado={perfil.verificado ? 'Verificado' : 'Sin verificar'} ocupado={cargando}
    detalle={[perfil.especialidad, perfil.pais].filter(Boolean).join(' · ') || undefined}
    datos={[['Calificación', perfil.puntuacion > 0 ? `${nota.format(perfil.puntuacion)} de 5` : 'Sin dato'], ['Trabajos recientes', String(perfil.recientes.length)]]}>
    {#snippet acciones()}
      <button type="button" class="aj-b grande" onclick={() => irVistaTrabajos('tablero')}>Ver trabajos disponibles</button>
      <button type="button" class="aj-b grande suelto" disabled={cargando} onclick={alReintentar}>Actualizar</button>
    {/snippet}
    {#each perfil.recientes as r (r.titulo)}
      <LineaAjuste titulo={r.titulo} detalle={r.sector}>{#snippet control()}<span class="aj-valor">{nota.format(r.estrellas)} de 5</span>{/snippet}</LineaAjuste>
    {:else}
      <LineaAjuste titulo="Trabajos recientes" detalle="Todavía no hay trabajos cerrados." />
    {/each}
  </PantallaAjuste>
{:else}
  <PantallaAjuste titulo={cargando ? 'Leyendo tu perfil' : 'No hay perfil para mostrar'} detalle={trabajos.error || undefined} alerta={!!trabajos.error} ocupado={cargando}>
    {#snippet acciones()}{#if !cargando}<button type="button" class="aj-b grande" onclick={alReintentar}>Actualizar</button>{/if}{/snippet}
  </PantallaAjuste>
{/if}
