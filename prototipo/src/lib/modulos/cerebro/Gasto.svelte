<script lang="ts">
  let { diario = $bindable(''), invocacion = $bindable(''), aceptado = $bindable(false) }: {
    diario: string; invocacion: string; aceptado: boolean;
  } = $props();
</script>

<label>Presupuesto diario en USD<input type="text" inputmode="decimal" maxlength="10" required bind:value={diario} /></label>
<label>Máximo estimado por invocación en USD<input type="text" inputmode="decimal" maxlength="10" required bind:value={invocacion} /></label>
<label class="opcion"><input type="checkbox" required bind:checked={aceptado} />Acepto que el límite es estimado, puede superarse y no cubre cobros externos.</label>

<style>
  label.opcion { display:flex; align-items:center; gap:10px; min-height:var(--h-control); color:var(--txt); }
</style>
