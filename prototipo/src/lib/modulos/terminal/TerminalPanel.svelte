<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { getContext } from 'svelte';
  import { proyectos, chats, nav } from '$lib/estado';
  import { terminalesUI } from './estado.svelte';
  import { gestoHumano, tituloTerminal, type ProveedorTerminal } from './modelo';
  import { crearServicioCuentasAgente, type CuentaCodex } from '$lib/servicios/cuentasCodex';
  let { visible = true, id = 'terminal' }: { visible?: boolean; id?: string } = $props();
  const formularioId = $props.id();
  const ventanaVisible = getContext<(() => boolean) | undefined>('quimera:ventana-visible');
  const actual = $derived(terminalesUI.solicitudes.find(s => s.clave === id));
  let proyectoId = $state(nav.proyecto ?? '');
  let proveedor = $state<'' | ProveedorTerminal>('');
  let cuenta = $state('');
  let cuentas = $state<CuentaCodex[]>([]);
  let cargando = $state(false);
  let error = $state('');
  const disponibles = $derived(proyectos.lista.filter(p => p.repo || chats.contextos[p.id]?.repo));
  $effect(() => {
    const elegido = proveedor;
    let vigente = true;
    cuenta = ''; cuentas = []; error = ''; cargando = !!elegido;
    if (elegido) {
      const servicio = crearServicioCuentasAgente(elegido);
      void servicio.listar().then(lista => { if (vigente) { cuentas = lista; cuenta = lista.find(c => c.elegida)?.id ?? lista[0]?.id ?? ''; } })
        .catch(() => { if (vigente) error = 'No se pudieron cargar los perfiles. Vuelve a seleccionar el proveedor para reintentar.'; })
        .finally(() => { if (vigente) cargando = false; });
    }
    return () => { vigente = false; };
  });
  function iniciar(e: SubmitEvent) {
    e.preventDefault();
    if (!gestoHumano(e) || !actual || actual.solicitud) return;
    const p = proyectos.lista.find(p => p.id === proyectoId);
    const repo = p?.repo || chats.contextos[proyectoId]?.repo;
    if (!repo) { error = 'Selecciona un proyecto con carpeta local.'; return; }
    if (proveedor && !cuentas.some(c => c.id === cuenta)) { error = 'Selecciona un perfil del proveedor.'; return; }
    actual.solicitud = { clave: id, repo, ...(proveedor ? { proveedor, cuenta, nombreCuenta: cuentas.find(c => c.id === cuenta)!.nombre } : {}) };
    actual.titulo = tituloTerminal(actual.solicitud); actual.estado = 'Abriendo'; error = '';
  }
</script>
<section class="terminal-panel vista-escritorio" aria-label="Terminal integrada">
  {#if actual?.solicitud}
    {#await import('./TerminalSesion.svelte')}
      <EstadoVacio tipo="cargando" titulo="Abriendo terminal…" />
    {:then modulo}
      <modulo.default solicitud={actual.solicitud} visible={visible && (ventanaVisible?.() ?? true)} alEstado={(estado, titulo) => { if (actual) { actual.estado = estado; if (titulo) actual.titulo = titulo; } }} />
    {:catch}
      <EstadoVacio tipo="error" titulo="No se pudo cargar la terminal.">
        <button class="b" onclick={() => { if (actual) { actual.solicitud = undefined; actual.estado = 'Sin iniciar'; actual.titulo = 'Nueva terminal'; } }}>Reintentar</button>
      </EstadoVacio>
    {/await}
  {:else}
    <header class="barra-vista-app">
      <Icono nombre="portatil" /><h2 class="titulo-vista-app">Nueva terminal</h2>
      <span class="relleno-vista"></span>
      {#if disponibles.length}<button class="control-vista primaria-vista" type="submit" form={formularioId} disabled={cargando || !proyectoId || (!!proveedor && !cuenta)}>Abrir terminal</button>{/if}
    </header>
    <div class="desplazable-vista">
      {#if proyectos.error && !disponibles.length}
        <EstadoVacio tipo="error" titulo="No se pudieron cargar los proyectos" detalle={proyectos.error.mensaje} />
      {:else if !proyectos.cargado && !disponibles.length}
        <EstadoVacio tipo="cargando" titulo="Cargando proyectos…" />
      {:else if !disponibles.length}
        <EstadoVacio icono="maletin" titulo="Hace falta una carpeta local" detalle="Abre o crea un proyecto con una carpeta local para usar la terminal." />
      {:else}
        <form id={formularioId} onsubmit={iniciar}>
          <label>Proyecto<select bind:value={proyectoId} required><option value="">Selecciona un proyecto</option>{#each disponibles as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}</select></label>
          <label>Proveedor<select bind:value={proveedor}><option value="">Terminal del proyecto</option><option value="codex">Codex</option><option value="claude">Claude</option></select></label>
          {#if proveedor}
            <label>Perfil<select bind:value={cuenta} disabled={cargando} required><option value="">{cargando ? 'Cargando perfiles…' : 'Selecciona un perfil'}</option>{#each cuentas as c (c.id)}<option value={c.id}>{c.nombre}</option>{/each}</select></label>
          {/if}
          {#if error}<EstadoVacio tipo="error" titulo={error} />{/if}
          <p>Cerrar esta ventana termina su proceso. Minimizar conserva la sesión.</p>
        </form>
      {/if}
    </div>
  {/if}
</section>

<style>
  .terminal-panel { display:flex; flex-direction:column; height:100%; container-type:inline-size; }
  form { display:grid; gap:var(--s2); max-width:30rem; padding:12px; }
  label { display:grid; gap:4px; font-size:var(--f-sec); color:var(--txt2); }
  select { width:100%; min-height:var(--h-control); border-radius:var(--r-sm); }
  p { font-size:var(--f-sec); color:var(--txt2); margin:0; }
  @media (any-pointer:coarse) { select { min-height:44px; } }
</style>
