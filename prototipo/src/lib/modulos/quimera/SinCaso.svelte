<script lang="ts">
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';

  let { consulta }: { consulta: string } = $props();
</script>

<EstadoVacio icono="buscar" titulo="No encontramos un caso parecido"
  detalle={`Ningún caso coincide lo suficiente con «${consulta}». Los casos se guardan aquí al cerrar un trabajo con un cliente.`} />
