<script lang="ts">
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { borradorBot } from './borradorBot.svelte';
  import Asistente from './Asistente.svelte';
  let { visible = true }: { visible?: boolean } = $props();

</script>

{#key authFde.usuario?.id}
  <Asistente historial={authFde.usuario?.id ?? 'local'} {visible} solicitud={borradorBot.texto} alRecibirSolicitud={() => { borradorBot.texto = ''; }} />
{/key}
