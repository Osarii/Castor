<script lang="ts">
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import FiguraProyecto from './FiguraProyecto.svelte';
  import { FILAS_HOY, ladosReposo } from './portadaHoyModelo';

  let { desde }: { desde: number } = $props();
  const lados = ladosReposo(0, 0);
</script>

<!-- Repite las medidas de la portada y la lista para que nada salte cuando llegan los datos. -->
<CargaEscritorio mensaje="Cargando proyectos…" {desde}>
  <div class="portada">
    <div class="figura"><FiguraProyecto {lados} /></div>
    <div class="texto">
      <i class="proyecto"></i><i class="titulo"></i><i class="linea"></i><i class="linea corta"></i>
      <div class="acciones"><i></i><i></i></div>
    </div>
  </div>
  <div class="contenido">
    <div>
      <i class="encabezado"></i>
      {#each { length: FILAS_HOY } as _, i (i)}
        <div class="fila"><FiguraProyecto {lados} tamano={42} /><span><i style:inline-size="{150 - i % 3 * 24}px"></i><i class="menor"></i></span></div>
      {/each}
    </div>
    <div>
      <i class="encabezado"></i>
      {#each { length: 3 } as _, i (i)}<div class="cuota"><i></i><i class="pista"></i></div>{/each}
    </div>
  </div>
</CargaEscritorio>

<style>
  i { display:block; height:14px; border-radius:7px; background:var(--hoy-suave); }
  .portada { display:grid; grid-template-columns:minmax(0, 480fr) minmax(0, 688fr); align-items:center; gap:clamp(20px, 3cqi, 40px); min-height:min(492px, 56vh); padding:20px clamp(24px, 5cqi, 64px) 20px clamp(20px, 3cqi, 40px); }
  .figura { justify-self:center; inline-size:min(100%, 440px, 50vh); }
  .proyecto { width:130px; margin-bottom:14px; }
  .titulo { width:min(100%, 340px); height:clamp(30px, 4.6cqi, 54px); border-radius:12px; }
  .linea { width:min(100%, 480px); margin-top:20px; }
  .corta { width:min(70%, 320px); margin-top:10px; }
  .acciones { display:flex; gap:10px; margin-top:clamp(18px, 2.6cqi, 30px); }
  .acciones i { width:132px; height:50px; border-radius:25px; }
  .contenido { display:grid; grid-template-columns:minmax(0, 1fr) 300px; align-items:start; gap:32px 56px; padding:26px clamp(20px, 5cqi, 64px) 32px clamp(20px, 3.6cqi, 48px); }
  .encabezado { width:110px; height:20px; margin-bottom:14px; }
  .fila { display:flex; align-items:center; gap:16px; min-height:58px; }
  .menor { width:180px; height:10px; margin-top:8px; }
  .cuota { margin-bottom:22px; }
  .cuota i { width:90px; }
  .cuota .pista { width:100%; height:9px; margin-top:9px; border-radius:3px; }
  @container (max-width: 860px) { .contenido { gap:32px 36px; grid-template-columns:minmax(0, 1fr) 240px; } }
  @container (max-width: 680px) { .contenido { grid-template-columns:minmax(0, 1fr); } }
</style>
