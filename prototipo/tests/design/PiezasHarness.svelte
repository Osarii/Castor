<script lang="ts">
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '$lib/estado/accesibilidad.svelte';
  import ListaFuentes from '$lib/shell/ListaFuentes.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { segmentado } from '$lib/ui/movimiento';
  iniciarAccesibilidad();
  const parametros = new URLSearchParams(location.search);
  document.documentElement.dataset.theme = parametros.get('tema') === 'light' ? 'light' : 'dark';
  let activa = $state(parametros.get('activa') ?? 'skills');
  let aviso = $state('Elegí una fila para abrirla.');
  let pestaña = $state('Uno');
  const grupos = [{ filas: [{ id:'hoy', nombre:'Hoy' }, { id:'apps', nombre:'Apps', icono:'mosaico' as const }] }];
  const herramientas = [
    { filas: [{ id:'coordinar', nombre:'Coordinar', icono:'nodo' as const }] },
    { titulo:'Capacidades', plegable:true, filas:[{ id:'skills', nombre:'Skills', icono:'herramienta' as const }, { id:'terminal', nombre:'Terminal', icono:'portatil' as const }] },
    { titulo:'Agentes', destino:'agentes', filas:[{ id:'agente:ana', nombre:'Ana', detalle:'Disponible' }] },
    { titulo:'Conocimiento', plegable:true, filas:[{ id:'notas', nombre:'Notas', icono:'notas' as const }] },
  ];
  const estados = [
    { tono:'listo', nombre:'Notas de la reunión', estado:'Listas', dato:'Hoy' },
    { tono:'trabaja', nombre:'La app está preparando tu resumen', estado:'Trabajando', dato:'3 de 6' },
    { tono:'atencion', nombre:'La revisión necesita tu decisión', estado:'Espera tu decisión', dato:'1 pendiente' },
    { tono:'pendiente', nombre:'Un nombre largo que sigue completo aunque la ventana tenga poco espacio para mostrarlo', estado:'Podés continuar cuando querás', dato:'Sin dato' },
    { tono:'error', nombre:'El cierre quedó incompleto', estado:'Revisá qué pasó', dato:'Hace un rato' },
  ] as const;
</script>
<div class="ensayo">
  <ListaFuentes {grupos} {herramientas} {activa} seleccionar={id => activa = id} />
  <PaginaQuimera etiqueta="Piezas comunes">
    {#snippet foco()}
      <FocoPagina titulo="Todo está a mano" contexto="Tu espacio" detalle="Revisá lo que sigue y continuá cuando querás." dato="Tres proyectos en marcha">
        {#snippet figura()}<FiguraProyecto lados={['lista','lista','curso','pendiente','pendiente','pendiente']} />{/snippet}
        {#snippet acciones()}<BotonPagina onclick={() => aviso = 'Continuaste el proyecto.'}>Continuar</BotonPagina><BotonPagina variante="suave" onclick={() => aviso = 'Abriste el resumen.'}>Ver resumen</BotonPagina>{/snippet}
      </FocoPagina>
    {/snippet}
    <SeccionPagina titulo="Tus pendientes" cuenta={5}>
      {#snippet accion()}<BotonPagina variante="discreto" tamano="fila" onclick={() => aviso = 'Mostrando todos.'}>Ver todos</BotonPagina>{/snippet}
      <div use:navegarFilas aria-label="Pendientes">
        {#each estados as fila}
          <FilaPagina {...fila} urge={fila.tono === 'atencion' || fila.tono === 'error'} onclick={() => aviso = `Abriste: ${fila.nombre}`} oncontextmenu={e => { e.preventDefault(); aviso = `Opciones de ${fila.nombre}`; }}>
            {#snippet marca()}<FiguraProyecto lados={['lista',fila.tono === 'trabaja' ? 'curso' : fila.tono === 'atencion' || fila.tono === 'error' ? 'atencion' : 'pendiente','pendiente']} tamano={42} />{/snippet}
            {#snippet acciones()}<BotonPagina variante="suave" tamano="fila" onclick={() => aviso = `Revisando: ${fila.nombre}`}>Revisar</BotonPagina>{/snippet}
          </FilaPagina>
        {/each}
      </div>
    </SeccionPagina>
    <SeccionPagina titulo="Sección plegable" plegable cuenta={1}>
      <p>Podés cerrar y abrir esta sección con el teclado.</p>
    </SeccionPagina>
    <SeccionPagina titulo="Foco compacto">
      <FocoPagina titulo="Podés seguir desde acá" contexto="Notas" tamano="compacto" detalle="La misma pieza, con menos alto.">
        {#snippet acciones()}<BotonPagina tamano="fila" variante="suave">Abrir notas</BotonPagina>{/snippet}
      </FocoPagina>
    </SeccionPagina>
    <SeccionPagina titulo="Acciones">
      <div class="botones">
        {#each ['portada','fila'] as tamano}
          {#each ['lleno','suave','discreto'] as variante}
            <BotonPagina tamano={tamano as 'portada' | 'fila'} variante={variante as 'lleno' | 'suave' | 'discreto'} onclick={() => aviso = 'Acción realizada.'}>Continuar</BotonPagina>
          {/each}
        {/each}
        <BotonPagina ocupado textoOcupado="Guardando…">Guardar</BotonPagina><BotonPagina disabled>Sin cambios</BotonPagina>
      </div>
    </SeccionPagina>
    <SeccionPagina titulo="Sin pendientes">
      <VacioPagina frase="Nada te necesita.">
        {#snippet accion()}<BotonPagina variante="suave" onclick={() => aviso = 'Creaste una nota.'}>Nueva nota</BotonPagina>{/snippet}
      </VacioPagina>
    </SeccionPagina>
    <SeccionPagina titulo="Selección común">
      <div class="seleccion" use:segmentado={pestaña}>{#each ['Uno','Dos'] as nombre}<button type="button" aria-pressed={pestaña === nombre} onclick={() => pestaña = nombre}>{nombre}</button>{/each}</div>
    </SeccionPagina>
    <p role="status">{aviso}</p>
  </PaginaQuimera>
</div>
<style>
  .ensayo { display:flex; height:100dvh; overflow:hidden; }
  .botones { display:flex; flex-wrap:wrap; gap:10px; align-items:center; }
  p { color:var(--txt2); }
  .seleccion { display:flex; width:max-content; gap:4px; }
  .seleccion button { padding:8px 18px; border-radius:9px; background:var(--hoy-suave); }
</style>
