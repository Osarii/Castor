<script lang="ts">
  import { cargarVistaChat } from './cargaVista';
  import LimiteVista from '$lib/shell/LimiteVista.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import type { MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  let { comentariosPasados }: { comentariosPasados?: MarcaConfirmacion } = $props();
</script>

<LimiteVista mensaje="No se pudo abrir el chat.">
  {#await cargarVistaChat()}
    <CargaEscritorio mensaje="Abriendo chat…" />
  {:then modulo}
    <modulo.default {comentariosPasados} />
  {/await}
</LimiteVista>
