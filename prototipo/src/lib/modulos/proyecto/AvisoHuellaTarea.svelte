<script lang="ts">
  import type { TareaObjetivo } from '$lib/servicios/objetivos';
  import { actividadCorrida, type RespuestaActividadCorrida } from '$lib/servicios/vistaFases';
  import { enTauri } from '$lib/util/tauri';
  import Icono from '$lib/ui/Icono.svelte';
  import { avisoHuella, juntarHuellas } from './huellaModelo';

  let { fases, abrir }: { fases: TareaObjetivo[]; abrir: (fase: string, evento: MouseEvent) => void } = $props();
  let avisos = $state<{ fase: string; aviso: string; bloqueo: boolean }[]>([]);
  $effect(() => {
    if (!enTauri()) return;
    const corridas = fases.filter(fase => fase.estado !== 'en_curso')
      .map(fase => ({ fase: fase.id, run: fase.mision ?? fase.historial_misiones?.at(-1) }));
    let vigente = true;
    void Promise.all(corridas.map(async ({ fase, run }) => {
      if (!run) return [];
      let resumen: RespuestaActividadCorrida['huella_sistema'];
      try { resumen = (await actividadCorrida(run, 0xffff_ffff)).huella_sistema; }
      catch {
        resumen = { escrituras_bloqueadas: 0, no_disponible: true };
      }
      const aviso = avisoHuella(resumen);
      return aviso ? [{ fase, aviso: aviso.texto, bloqueo: aviso.bloqueo }] : [];
    })).then(filas => { if (vigente) avisos = juntarHuellas(filas.flat()); });
    return () => { vigente = false; };
  });
</script>

{#each avisos as fila (fila.fase)}
  <div class="huella" class:bloqueo={fila.bloqueo} role="status">
    <Icono nombre="escudo" />
    <span>{fila.aviso}</span>
    <button class="control-vista" onclick={e => abrir(fila.fase, e)}>Ver fase</button>
  </div>
{/each}

<style>
  .huella { display: flex; gap: 10px; align-items: center; padding: 6px 0; color: var(--txt2); font-size: 14px; }
  .huella > span { flex: 1; }
  .bloqueo > span { color: var(--hoy-rojo-texto); font-weight: 600; }
</style>
