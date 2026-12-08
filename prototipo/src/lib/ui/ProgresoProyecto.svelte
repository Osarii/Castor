<script lang="ts">
  import { numeroCR } from '$lib/shell/navegacionModelo';
  let { hechas, total }: { hechas: number; total: number } = $props();
</script>

<span class="pastel" role="img" aria-label={total ? `${numeroCR.format(hechas)} de ${numeroCR.format(total)} fases verificadas` : 'Sin fases registradas'}
  style:--avance={`${total ? hechas / total * 100 : 0}%`}></span>

<style>
  .pastel { display:inline-block; flex:none; width:13px; height:13px; border-radius:50%;
    background:conic-gradient(var(--progreso-tinta) var(--avance), var(--panel-2) var(--avance) 100%);
    box-shadow:inset 0 0 0 1px color-mix(in srgb, var(--txt2) 45%, transparent); }
</style>
