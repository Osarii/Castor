<script lang="ts">
  import { getContext } from 'svelte';
  import { proyectos, chats, nav } from '$lib/estado';
  import { terminalesUI } from './estado.svelte';
  import { gestoHumano, tituloTerminal, type ProveedorTerminal } from './modelo';
  import { crearServicioCuentasAgente, type CuentaCodex } from '$lib/servicios/cuentasCodex';
  let { visible = true, id = 'terminal' }: { visible?: boolean; id?: string } = $props();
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
<section class="terminal-panel" aria-label="Terminal integrada">
  {#if actual?.solicitud}
    {#await import('./TerminalSesion.svelte')}
      <p role="status">Abriendo terminal…</p>
    {:then modulo}
      <modulo.default solicitud={actual.solicitud} visible={visible && (ventanaVisible?.() ?? true)} alEstado={(estado, titulo) => { if (actual) { actual.estado = estado; if (titulo) actual.titulo = titulo; } }} />
    {:catch}
      <p role="alert">No se pudo cargar la terminal.</p>
      <button class="b" onclick={() => { if (actual) { actual.solicitud = undefined; actual.estado = 'Sin iniciar'; actual.titulo = 'Nueva terminal'; } }}>Reintentar</button>
    {/await}
  {:else if !disponibles.length}
    <p role="status">Abre o crea un proyecto con una carpeta local para usar la terminal.</p>
  {:else}
    <form onsubmit={iniciar}>
      <label>Proyecto<select bind:value={proyectoId} required><option value="">Selecciona un proyecto</option>{#each disponibles as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}</select></label>
      <label>Proveedor<select bind:value={proveedor}><option value="">Terminal del proyecto</option><option value="codex">Codex</option><option value="claude">Claude</option></select></label>
      {#if proveedor}<label>Perfil<select bind:value={cuenta} disabled={cargando} required><option value="">{cargando ? 'Cargando perfiles…' : 'Selecciona un perfil'}</option>{#each cuentas as c (c.id)}<option value={c.id}>{c.nombre}</option>{/each}</select></label>{/if}
      {#if error}<p role="alert">{error}</p>{/if}
      <button class="b primario" type="submit" disabled={cargando || !proyectoId || (!!proveedor && !cuenta)}>Abrir terminal</button>
      <p>Cerrar esta ventana termina su proceso. Minimizar conserva la sesión.</p>
    </form>
  {/if}
</section>
<style>
  .terminal-panel{height:100%;min-height:0;display:flex;flex-direction:column}form{display:flex;flex-wrap:wrap;align-content:start;align-items:end;gap:12px;padding:8px}label{display:grid;flex:1 1 10rem;min-width:0;gap:6px;font-size:var(--f-sec);color:var(--txt2)}select{width:100%;min-height:36px;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);padding:8px;border-radius:var(--r-control);font:inherit}p{font-size:var(--f-sec);color:var(--txt2);margin:0;flex-basis:100%}select:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
  @media(pointer:coarse){select,form .b{min-height:44px}}
</style>
