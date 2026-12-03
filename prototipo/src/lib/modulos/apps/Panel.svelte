<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { apps, seleccionarCarpeta } from '$lib/servicios/apps';

  const tipos = [
    { id: 'web-servidor', nombre: 'Web con servidor' }, { id: 'web-estatica', nombre: 'Web estática' },
    { id: 'consola', nombre: 'Consola' }, { id: 'escritorio', nombre: 'Escritorio (Tauri)' }, { id: 'android', nombre: 'Android' },
  ];
  let tipo = $state('web-servidor');
  let rutaCrear = $state('');
  let repo = $state('');
  let autor = $state('');
  let nombre = $state('');
  let rama = $state('HEAD');
  let estado = $state('');
  let error = $state('');
  let manifiesto = $state<Record<string, any> | null>(null);
  let doctor = $state<Record<string, any> | null>(null);
  let resumen = $state<Record<string, any> | null>(null);
  let exploracion = $state<Record<string, any> | null>(null);
  let archivoRemoto = $state<{ruta: string; contenido: string} | null>(null);
  let salida = $state<string[]>([]);
  let corrida = $state<string | null>(null);
  let autorizaPrueba = $state(false);
  let autorizaTests = $state(false);
  let autorizaPreparacion = $state(false);
  let ocupado = $state(false);

  async function operar<T>(fn: () => Promise<T>, exito?: (resultado: T) => string) {
    ocupado = true; error = ''; estado = '';
    try { const resultado = await fn(); if (exito) estado = exito(resultado); return resultado; }
    catch (e) { error = e instanceof Error ? e.message : 'No se pudo completar la acción.'; return null; }
    finally { ocupado = false; }
  }
  async function carpeta(destino: 'crear' | 'repo') {
    error = '';
    try { const ruta = await seleccionarCarpeta(destino === 'crear' ? 'Elige una carpeta vacía para el proyecto' : 'Elige la carpeta del proyecto');
      if (ruta) destino === 'crear' ? rutaCrear = ruta : (repo = ruta, manifiesto = null, doctor = null, resumen = null); }
    catch { error = 'No se pudo abrir el selector de carpetas.'; }
  }
  async function cargarManifiesto() {
    if (!repo) { error = 'Elige primero una carpeta de proyecto.'; return; }
    const r = await operar(() => apps<{manifiesto: Record<string, any>}>('manifiesto', { repo }), () => 'Se leyó el manifiesto del commit actual.');
    if (r) { manifiesto = r.manifiesto; autorizaPrueba = false; autorizaPreparacion = false; }
  }
  async function probar() {
    if (!autorizaPrueba || !repo) return;
    salida = [];
    const r = await operar(() => apps<{id: string; url?: string}>('probar', { repo, base_commit: manifiesto?.base_commit, confirmado: true }), x => `Proceso iniciado: ${x.id}`);
    if (r) corrida = r.id;
  }
  async function probarTests() {
    if (!autorizaTests || !repo) return;
    const r = await operar(() => apps<{paso: boolean; codigo: number; stdout: string; stderr: string}>('probar_tests', { repo, base_commit: manifiesto?.base_commit, confirmado: true }));
    if (r) { salida = [...salida, r.stdout, r.stderr].filter(Boolean).slice(-20); estado = r.paso ? 'Las pruebas terminaron correctamente.' : `Las pruebas terminaron con código ${r.codigo}.`; autorizaTests = false; }
  }
  async function detener() {
    if (!corrida) return;
    await operar(() => apps('detener', { id: corrida }));
    corrida = null;
  }
  async function preparar() {
    if (!autorizaPreparacion || !repo) return;
    const r = await operar(() => apps<{mensaje: string}>('preparar', { repo, base_commit: manifiesto?.base_commit, confirmado: true }), x => x.mensaje);
    if (r) autorizaPreparacion = false;
  }
  async function explorar() {
    if (!autor || !nombre) return;
    const r = await operar(() => apps<Record<string, any>>('explorar', { autor, nombre, rama }), x => `Se leyeron ${x.archivos.length} rutas desde GitHub API.`);
    if (r) { exploracion = r; archivoRemoto = null; }
  }
  async function leerArchivo(ruta: string) {
    const r = await operar(() => apps<{ruta: string; contenido: string}>('leer_archivo', { autor, nombre, rama: exploracion?.rama ?? rama, ruta }));
    if (r) archivoRemoto = r;
  }

  onMount(() => {
    let desmontado = false;
    const escuchas: (() => void)[] = [];
    function registrar(quitar: () => void) {
      if (desmontado) quitar();
      else escuchas.push(quitar);
    }
    function avisarError() {
      if (!desmontado) error = 'No se pudieron escuchar los avisos de los procesos.';
    }
    void listen<{id: string; canal: string; texto: string}>('apps-salida', e => {
      if (e.payload.id === corrida || !corrida) salida = [...salida, `[${e.payload.canal}] ${e.payload.texto}`].slice(-200);
    }).then(registrar).catch(avisarError);
    void listen<{id: string}>('apps-fin', e => { if (e.payload.id === corrida) { corrida = null; estado = 'El proceso terminó.'; } }).then(registrar).catch(avisarError);
    return () => { desmontado = true; escuchas.forEach(quitar => quitar()); };
  });
</script>

<section aria-label="Apps">
  <header><h2>Apps</h2><p>Crea proyectos, revisa las herramientas de tu equipo y ejecuta los comandos del manifiesto solo después de revisarlos y aprobarlos.</p></header>

  <article>
    <h3>Crear proyecto</h3>
    <label>Tipo de app<select bind:value={tipo}>{#each tipos as t}<option value={t.id}>{t.nombre}</option>{/each}</select></label>
    <div class="fila"><label>Carpeta vacía de destino<input bind:value={rutaCrear} placeholder="Ruta de una carpeta vacía" /></label><button class="b" aria-label="Elegir carpeta de destino" onclick={() => carpeta('crear')}>Elegir carpeta</button></div>
    <button class="b principal" disabled={ocupado || !rutaCrear} onclick={() => operar(() => apps('crear', { tipo, destino: rutaCrear }), x => `Proyecto creado en ${(x as any).destino}.`)}>Crear desde plantilla</button>
    <p>Se copian archivos locales de la plantilla; no se instalan dependencias ni se ejecuta código.</p>
  </article>

  <article>
    <h3>Probar y preparar</h3>
    <div class="fila"><label>Carpeta del proyecto<input bind:value={repo} placeholder="Ruta del repositorio" onchange={() => { manifiesto = null; }} /></label><button class="b" aria-label="Elegir carpeta del proyecto" onclick={() => carpeta('repo')}>Elegir carpeta</button><button class="b" disabled={ocupado || !repo} onclick={cargarManifiesto}>Leer manifiesto</button></div>
    {#if manifiesto}
      <p>Manifiesto del commit base <code>{manifiesto.base_commit}</code>. Tipo: <strong>{manifiesto.manifiesto.tipo}</strong>. Red de la app: <strong>{manifiesto.manifiesto.red ? 'habilitada' : 'desactivada'}</strong>.</p>
      <h4>Preparación declarada</h4><pre>{JSON.stringify(manifiesto.manifiesto.preparar, null, 2)}</pre>
      <label class="consent"><input type="checkbox" bind:checked={autorizaPreparacion} /> Revisé el comando. Acepto instalar con lockfile, scripts de paquetes desactivados, red habilitada para descargar dependencias y aislamiento nativo.</label>
      <button class="b" disabled={ocupado || !autorizaPreparacion} onclick={preparar}>Preparar dependencias</button>
      <h4>Comando de pruebas</h4><pre>{JSON.stringify(manifiesto.manifiesto.probar, null, 2)}</pre>
      <label class="consent"><input type="checkbox" bind:checked={autorizaTests} /> Revisé el comando y autorizo ejecutarlo en aislamiento, sin red.</label>
      <button class="b" disabled={ocupado || !autorizaTests} onclick={probarTests}>Ejecutar pruebas</button>
      <h4>Comando para arrancar</h4><pre>{JSON.stringify(manifiesto.manifiesto.arrancar.argv, null, 2)}</pre>
      {#if manifiesto.manifiesto.arrancar.url}<p>Dirección local prevista: <code>{manifiesto.manifiesto.arrancar.url}</code>. Se permite únicamente localhost.</p>{/if}
      <label class="consent"><input type="checkbox" bind:checked={autorizaPrueba} /> Revisé este comando y autorizo ejecutarlo en aislamiento nativo{manifiesto.manifiesto.red ? ' con acceso a la red' : ' sin acceso a la red'} para probar la app.</label>
      <div class="fila"><button class="b principal" disabled={ocupado || !autorizaPrueba || !!corrida} onclick={probar}>Probar</button><button class="b" disabled={!corrida || ocupado} onclick={detener}>Detener</button></div>
      {#if corrida && manifiesto.manifiesto.arrancar.url}<button class="b" onclick={() => operar(() => apps('abrir_preview', { url: manifiesto?.manifiesto.arrancar.url }), () => 'Se abrió la app en el navegador predeterminado.')}>Abrir app en el navegador</button>{/if}
      {#if salida.length}<h4>Salida del proceso</h4><pre class="salida">{salida.join('\n')}</pre>{/if}
    {/if}
  </article>

  <article>
    <h3>Doctor</h3><label>Tipo de app<select bind:value={tipo}>{#each tipos as t}<option value={t.id}>{t.nombre}</option>{/each}</select></label>
    <button class="b" disabled={ocupado} onclick={async () => { doctor = await operar(() => apps<Record<string, any>>('doctor', { tipo })); }}>Revisar dependencias</button>
    {#if doctor}<p>{doctor.mensaje}</p><ul>{#each doctor.dependencias as d}<li><strong>{d.nombre}: {d.presente ? 'disponible' : d.recomendado ? 'falta' : 'opcional'}</strong>{#if !d.presente && d.recomendado}<p>{d.ayuda}</p>{/if}</li>{/each}</ul>{/if}
  </article>

  <article>
    <h3>Explicar cambios</h3><p>Resumen de nombres de archivo y estadísticas de Git, sin mostrar código.</p>
    <button class="b" disabled={ocupado || !repo} onclick={async () => { resumen = await operar(() => apps<Record<string, any>>('explicar', { repo })); }}>Resumir cambios</button>
    {#if resumen}<p>{resumen.resumen}</p>{#if resumen.archivos?.length}<ul>{#each resumen.archivos as archivo}<li><code>{archivo}</code></li>{/each}</ul>{/if}{/if}
  </article>

  <article>
    <h3>Explorar GitHub sin descargar</h3><p>Consulta solo el árbol de un repositorio público. Se muestran rutas; no se ejecuta contenido.</p>
    <div class="fila"><label>Autor<input bind:value={autor} maxlength="39" placeholder="organización" /></label><label>Repositorio<input bind:value={nombre} maxlength="100" placeholder="proyecto" /></label><label>Rama o commit<input bind:value={rama} maxlength="255" /></label><button class="b" disabled={ocupado || !autor || !nombre} onclick={explorar}>Leer árbol</button></div>
    {#if exploracion}<p>Fuente: {exploracion.fuente} · lectura {new Date(Number(exploracion.fecha) * 1000).toLocaleString('es')} · {exploracion.total} rutas{exploracion.truncado ? ' (resultado truncado)' : ''}.</p><ul class="arbol">{#each exploracion.archivos as archivo}<li>{#if archivo.tipo === 'blob'}<button class="ruta" onclick={() => leerArchivo(archivo.ruta)}>{archivo.ruta}</button>{:else}<code>{archivo.ruta}</code>{/if}<span>{archivo.tipo}{archivo.tamano != null ? ` · ${archivo.tamano} bytes` : ''}</span></li>{/each}</ul>{/if}
    {#if archivoRemoto}<h4>Archivo público: {archivoRemoto.ruta}</h4><pre>{archivoRemoto.contenido}</pre>{/if}
  </article>
  <div aria-live="polite">{#if estado}<p role="status">{estado}</p>{/if}{#if error}<p role="alert">{error}</p>{/if}</div>
</section>

<style>
  section { display:grid; gap:1rem; min-width:0; color:var(--txt); } h2,h3,h4,p { margin:0; } h2 { font-size:1.25rem; } h3 { font-size:1.05rem; } h4 { font-size:.95rem; margin-top:.25rem; }
  p { color:var(--txt2); line-height:1.5; overflow-wrap:anywhere; } header { display:grid; gap:.5rem; } article { display:grid; gap:.75rem; min-width:0; padding:1rem; background:var(--panel); border:1px solid var(--linea); border-radius:var(--r-md); }
  label { display:grid; gap:.375rem; min-width:0; font-size:var(--f-base); } input,select { min-width:0; width:100%; } .fila { display:flex; flex-wrap:wrap; gap:.5rem; align-items:end; } .fila label { flex:1 1 14rem; } .b { white-space:normal; } .principal { justify-self:start; }
  .consent { display:flex; align-items:flex-start; gap:.5rem; line-height:1.45; } .consent input { width:auto; margin-top:.25rem; flex:0 0 auto; } pre { margin:0; padding:.75rem; white-space:pre-wrap; overflow-wrap:anywhere; background:var(--fondo); border:1px solid var(--linea); border-radius:var(--r-sm); max-height:14rem; overflow:auto; } .salida { max-height:20rem; }
  ul { margin:0; padding-left:1.25rem; } .arbol { max-height:18rem; overflow:auto; } .arbol li { display:flex; justify-content:space-between; gap:.75rem; padding:.2rem 0; } .arbol span { color:var(--txt2); white-space:nowrap; } .ruta { text-align:left; border:0; padding:0; color:var(--pri-t); background:transparent; text-decoration:underline; cursor:pointer; overflow-wrap:anywhere; }
  @media(pointer:coarse) { .ruta { min-height:44px; } }
</style>
