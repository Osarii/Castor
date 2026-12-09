<script lang="ts">
  import { nav, proyectos } from '$lib/estado';
  import HerramientasDesarrollo from '$lib/modulos/integraciones/HerramientasDesarrollo.svelte';
  import ServiciosIngenieria from '$lib/modulos/integraciones/ServiciosIngenieria.svelte';
  import IntegracionesPanel from '$lib/modulos/integraciones/IntegracionesPanel.svelte';
  const repoActivo = $derived(proyectos.lista.find(p => p.id === nav.proyecto)?.repo ?? '');
</script>

<HerramientasDesarrollo repo={repoActivo} />
<ServiciosIngenieria />
<IntegracionesPanel />
