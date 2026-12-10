<script lang="ts">
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { nombresEstado, textoDisparador, textoProxima, type Automatizacion, type Corrida } from './motor/modelo';

  let { lista, proyectos, corridas, seleccion, abrir, elemento = $bindable() }: {
    lista: Automatizacion[];
    proyectos: { id: string; nombre: string }[];
    corridas: Record<string, Corrida[]>;
    seleccion: string | null;
    abrir: (a: Automatizacion) => void;
    elemento?: HTMLElement;
  } = $props();
  const grupos = $derived.by(() => {
    const porProyecto = new Map<string, Automatizacion[]>();
    for (const a of lista) {
      const grupo = porProyecto.get(a.proyecto_id);
      if (grupo) grupo.push(a);
      else porProyecto.set(a.proyecto_id, [a]);
    }
    return [...porProyecto].map(([id, filas]) => ({
      id, filas, nombre: proyectos.find(p => p.id === id)?.nombre ?? 'Proyecto no disponible',
    })).sort((a, b) => a.nombre.localeCompare(b.nombre, 'es-CR'));
  });
</script>

<div bind:this={elemento} use:navegarFilas>
  {#each grupos as grupo (grupo.id)}
    <section aria-label={grupo.nombre}>
      <h3>{grupo.nombre}</h3>
      {#each grupo.filas as a (a.id)}
        {@const ultima = corridas[a.id]?.[0]}
        {@const estado = ultima ? nombresEstado[ultima.estado] : (corridas[a.id] ? 'Sin corridas' : 'Estado sin consultar')}
        <button class="fila-vista fila" data-fila data-automatizacion={a.id} aria-current={seleccion === a.id ? 'true' : undefined}
          onclick={() => abrir(a)}
          oncontextmenu={e => menuEntidad(e, { tipo: 'automatización', abrir: () => abrir(a) })}>
          <span class="punto" data-estado={ultima?.estado} aria-hidden="true"></span>
          <span class="nombre" title={a.nombre}>{a.nombre}</span>
          <span class="estado">{estado}</span>
          <small>{textoDisparador(a.disparador)} · {textoProxima(a)}</small>
        </button>
      {/each}
    </section>
  {/each}
</div>

<style>
  h3 { margin:0; padding:9px 12px 4px; color:var(--txt2); font-size:12px; font-weight:600; }
  section + section { border-top:1px solid var(--linea); }
  .fila {
    display:grid; grid-template-columns:7px minmax(0,1fr) auto; align-items:center;
    width:100%; padding:5px 12px; gap:2px 8px; min-height:36px; text-align:start;
    border:0; border-radius:0; cursor:default; font-size:13px;
  }
  .nombre, small { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .nombre { font-weight:600; }
  small,.estado { color:var(--txt2); font-size:11px; font-variant-numeric:tabular-nums; }
  small { grid-column:2 / -1; }
  .punto { width:7px; height:7px; border-radius:50%; background:var(--linea2); }
  [data-estado="lista"] { background:var(--ok); }
  [data-estado="error"] { background:var(--rojo); }
  [data-estado="corriendo"] { background:var(--traza-en-curso); }
</style>
