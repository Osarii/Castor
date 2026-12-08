<script lang="ts">
  import { abrirRuta, copiar, menuEntidad } from '$lib/shell/menuEntidad';

  let { valor, tipo, rutaEditor }: {
    valor: string; tipo: 'comando' | 'ruta'; rutaEditor?: string;
  } = $props();

  function menu(evento: MouseEvent) {
    const entidad = { tipo: 'herramienta' } as const;
    if (tipo === 'comando') return menuEntidad(evento, { ...entidad, comando: valor });
    if (rutaEditor) return menuEntidad(evento, { ...entidad, ruta: rutaEditor });
    return menuEntidad(evento, {
      ...entidad, acciones: [{ id: 'ruta', text: 'Copiar ruta', action: () => void copiar(valor) }],
    });
  }
</script>

<span class="valor">
  {#if rutaEditor}
    <button type="button" class="enlace seleccionable" title="Abrir en el editor"
      aria-label={`Abrir ${valor} en el editor`} onclick={() => abrirRuta(rutaEditor!)} oncontextmenu={menu}><code>{valor}</code></button>
  {:else}
    <code class="seleccionable" oncontextmenu={menu}>{valor}</code>
  {/if}
  <button type="button" class="copiar" onclick={e => copiar(valor, e.currentTarget)}
    aria-label={`Copiar ${tipo} ${valor}`}>Copiar</button>
</span>

<style>
  .valor { display:inline; overflow-wrap:anywhere; }
  code { white-space:pre-wrap; color:var(--txt); font-size:12px; user-select:text; -webkit-user-select:text; }
  .enlace, .copiar { cursor:default; }
  .enlace {
    padding:0; border:0; color:var(--txt); background:none; text-align:left;
    text-decoration:underline; text-underline-offset:3px;
  }
  .copiar {
    padding:1px 5px; margin-inline:3px; min-height:20px;
    border:1px solid var(--linea2); border-radius:4px; background:var(--panel); color:var(--txt2); font-size:11px;
  }
  .copiar { opacity:0; }
  .valor:hover .copiar, .valor:focus-within .copiar { opacity:1; }
  @media (hover: none) { .copiar { opacity:1; } }
  .copiar:hover, .enlace:hover { background:var(--hover); }
  .copiar:active, .enlace:active { background:var(--sel); }
</style>
