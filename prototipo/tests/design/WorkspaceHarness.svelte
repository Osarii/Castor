<script lang="ts">
  import DesignMode from "../../src/lib/modulos/design/DesignMode.svelte";
  import { proyectos } from "../../src/lib/estado/proyectos.svelte";
  import { nav } from "../../src/lib/estado/navegacion.svelte";
  import type { Proyecto } from "../../src/lib/tipos";
  proyectos.lista = [
    {
      id: "fixture",
      nombre: "Estudio Roble",
      repo: "/proyecto",
      etapas: [],
      tareas: [],
    } as unknown as Proyecto,
  ];
  nav.pantalla = "design";
</script>

<DesignMode />
