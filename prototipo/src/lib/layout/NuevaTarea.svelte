<script lang="ts">
  import { caja, alternarMovimiento, velo } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irTarea } = usarNavegacion();

  import { leerAlcance } from '$lib/modulos/persistente/alcance';
  import Portal from '$lib/ui/Portal.svelte';
  import SelectorPermisos from '$lib/modulos/permisos/SelectorPermisos.svelte';
  import { leerModoPredeterminado } from '$lib/modulos/permisos/servicio';
  import { proyectos, chats, agregarMensajeChat, cargarTareas, tareasUI } from '$lib/estado';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import { guardarContextoLocal, obtenerContextoLocal } from '$lib/estado/chats.svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { detectarRoles } from '$lib/modulos/persistente/detectarRoles';
  import { NOMBRE_AGENTE } from '$lib/util/rolesAgentes';
  import SelectorRoles from '$lib/modulos/persistente/SelectorRoles.svelte';
  import FasesPrevistas from '$lib/modulos/persistente/FasesPrevistas.svelte';
  import { crearObjetivoPorFases, type RevisionFases } from '$lib/servicios/vistaFases';
  import { crearProyectoPropio } from '$lib/estado/proyectos.svelte';
  import { pedidoAppEscritorio } from '$lib/modulos/apps/appsVistaModelo';
  import type { Proyecto } from '$lib/tipos';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import {
    aplicarRolesAManifiesto,
    crearConfigRolesPorDefecto,
    validarConfigRolesMision,
    type ConfigRolesMision,
  } from '$lib/util/rolesAgentes';

  let { abierto, proyectoInicial = '', tituloInicial = '', repoInicial = '', criterioInicial = '', appEscritorio = false, nuevoProyecto = false, alCerrar, origenMovimiento }: {
    abierto: boolean; proyectoInicial?: string; tituloInicial?: string; repoInicial?: string; criterioInicial?: string;
    appEscritorio?: boolean; nuevoProyecto?: boolean; alCerrar: () => void; origenMovimiento?: { x: number; y: number };
  } = $props();
  const efectoHoja = {
    ...caja, vars: { escala: .97, opacidad: 0 }, dur: .16, durSalida: .12, durReducida: .06,
    pivote: () => origenMovimiento,
  };
  const crearProyecto = $derived(appEscritorio || nuevoProyecto);
  let proyectoCreado = $state.raw<Proyecto>();
  let solicitudApp: string | undefined;
  let proyectoId = $state('');
  let titulo = $state('');
  let permisos = $state(leerModoPredeterminado());
  let roles = $state<ConfigRolesMision>(crearConfigRolesPorDefecto());
  let deteccion = $state<'cargando' | 'lista' | 'vacia' | 'error'>('cargando');
  let agentes = $state<ConfigRolesMision['implementador']['agente'][]>([]);
  let revisores = $state<import('$lib/util/rolesAgentes').AgenteRol[]>([]);
  function cargarAgentes() {
    deteccion = 'cargando';
    return detectarRoles().then(resultado => {
      agentes = resultado.agentes;
      revisores = resultado.revisores;
      if (!resultado.roles) { deteccion = 'vacia'; return; }
      roles = resultado.roles;
      cuentaCodex = resultado.cuentas.codex ?? '';
      cuentaClaude = resultado.cuentas.claude ?? '';
      cuentaAgy = resultado.cuentas.agy ?? '';
      deteccion = 'lista';
    }).catch(() => { deteccion = 'error'; });
  }
  $effect(() => { if (abierto) void cargarAgentes(); });
  let cuentaCodex = $state('');
  let cuentaClaude = $state('');
  let cuentaAgy = $state('');
  let criterio = $state('');
  const pedido = $derived(appEscritorio ? pedidoAppEscritorio(titulo.trim(), criterio) : criterio.trim() || titulo.trim());
  let repo = $state('');
  let base = $state('');
  let archivos = $state('');
  let pruebas = $state('');
  let comando = $state('');
  let error = $state('');
  $effect(() => { if (abierto) permisos = leerModoPredeterminado(); });
  const proyectoParaPlan = $derived(crearProyecto ? proyectoCreado : proyectos.lista.find(p => p.id === proyectoId));
  const repoDelProyecto = $derived.by(() => { const p = proyectos.lista.find((x) => x.id === proyectoId); return !!(p?.repo || (p && chats.contextos[p.id]?.repo)); });
  let ocupado = $state(false);

  function cerrar() {
    if (ocupado) return;
    alCerrar();
  }

  type EstadoCarpeta = 'repositorio' | 'sin_git' | 'vacia' | 'no_existe' | '';
  let estadoCarpeta = $state<EstadoCarpeta>('');
  let preparando = $state(false);
  $effect(() => {
    const ruta = repo.trim();
    estadoCarpeta = '';
    if (!abierto || !ruta) return;
    const t = setTimeout(() => {
      servicioObjetivos.estadoCarpeta(ruta).then((r) => { if (repo.trim() === ruta) estadoCarpeta = r.estado; }).catch(() => {});
    }, 300);
    return () => clearTimeout(t);
  });

  /** Con permiso del usuario: crea el repositorio Git y un primer commit con lo que ya hay. */
  async function prepararCarpeta() {
    preparando = true; error = '';
    try { await servicioObjetivos.prepararCarpeta(repo.trim()); estadoCarpeta = 'repositorio'; }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { preparando = false; }
  }

  /** Abre el explorador del sistema para elegir la carpeta del repositorio. */
  async function elegirCarpeta() {
    try {
      const elegida = await open({ directory: true, multiple: false, title: 'Carpeta del repositorio', defaultPath: repo.trim() || undefined });
      if (typeof elegida === 'string') repo = elegida;
    } catch (e) { error = `No se pudo abrir el explorador de archivos: ${e instanceof Error ? e.message : String(e)}`; }
  }

  $effect(() => {
    if (!abierto) return;
    if (crearProyecto) repo = repoInicial;
    else proyectoId = proyectoInicial || proyectos.lista[0]?.id || '';
    if (tituloInicial || criterioInicial) { titulo = tituloInicial; criterio = criterioInicial; }
  });
  $effect(() => {
    const p = proyectos.lista.find((item) => item.id === proyectoId);
    if (!p) return;
    const contexto = chats.contextos[p.id];
    repo = p.repo || contexto?.repo || '';
    base = p.base_commit || contexto?.base_commit || 'HEAD';
    archivos = '';
    pruebas = '';
    comando = contexto?.test_command || '';
  });

  async function crear(revision: RevisionFases) {
    const nombre = titulo.trim();
    let proyecto = crearProyecto ? proyectoCreado : proyectos.lista.find((p) => p.id === proyectoId);
    const ruta = repo.trim();
    const partida = base.trim() || 'HEAD';
    const alcance = leerAlcance(archivos);
    const aceptacion = pruebas.split('\n').map((x) => x.trim()).filter(Boolean);
    if ((!proyecto && !crearProyecto) || !nombre) { error = 'Escribe qué debe resolver la tarea.'; return; }
    if (crearProyecto && !criterio.trim()) { error = 'Describe qué debe hacer el proyecto.'; return; }
    if (!ruta) { error = 'Indica la carpeta del repositorio de este proyecto. Se guarda y no se vuelve a pedir.'; return; }
    if (estadoCarpeta === 'sin_git' || estadoCarpeta === 'vacia') { error = 'La carpeta todavía no usa Git. Pulsa «Preparar carpeta» para que Quimera la deje lista.'; return; }
    if (estadoCarpeta === 'no_existe') { error = 'La carpeta no existe. Elige otra con «Elegir…».'; return; }
    if (!alcance.length) { error = 'Indica al menos una carpeta o archivo que el agente pueda modificar.'; return; }
    if (aceptacion.some((x) => alcance.includes(x))) { error = 'Los archivos de pruebas no pueden estar en el alcance de escritura.'; return; }
    const valRoles = validarConfigRolesMision(roles);
    if (!valRoles.ok) { error = valRoles.error ?? 'Configuración de roles inválida.'; return; }
    ocupado = true;
    error = '';
    try {
      if (crearProyecto && !proyecto) {
        const carpeta = await servicioObjetivos.estadoCarpeta(ruta);
        estadoCarpeta = carpeta.estado;
        if (carpeta.estado !== 'repositorio') {
          error = carpeta.estado === 'no_existe' ? 'La carpeta no existe. Elige otra con «Elegir…».'
            : 'Prepara la carpeta como repositorio Git antes de crear el proyecto.';
          return;
        }
        proyecto = await crearProyectoPropio({ nombre, repo: ruta, base_commit: partida }, false);
        proyectoCreado = proyecto;
      }
      if (!proyecto) return;
      const idProyecto = proyecto.id;
      tareasUI.creando = { proyectoId: idProyecto, titulo: nombre };
      const manifiesto = aplicarRolesAManifiesto({
        schema: 'orchestor.mission/v1', name: nombre,
        project: { id: proyecto.trabajo_id ?? proyecto.id, repo: ruta, base_commit: partida, test_command: comando.trim() || undefined },
        objective: revision.prompt.slice(0, 1200), authorized_files: alcance,
        assignments: [{ id: 'principal', agent: roles.implementador.agente, write_scope: alcance }],
        budget: { max_provider_invocations: 3, max_repairs: 0 },
      }, roles);
      const objetivo = await crearObjetivoPorFases(revision.prompt, ruta, {
        permisos_confirmados: permisos === 'completo',
        solicitud_id: (solicitudApp ??= crypto.randomUUID()), titulo: nombre,
        ...(cuentaCodex ? { cuenta_codex: cuentaCodex } : {}),
        ...(cuentaClaude ? { cuenta_claude: cuentaClaude } : {}),
        ...(cuentaAgy ? { cuenta_agy: cuentaAgy } : {}),
        politica: { permisos, modo: permisos === 'estricto' ? 'supervisado' : 'autonomo_controlado', intentos_por_agente: 10, intentos_totales: 10, sustituciones: 0, estancamiento: 3 },
        tareas: [{ id: 'principal', criterio: revision.prompt.slice(0, 600), depende_de: [], revision_manual: true, archivos_aceptacion: aceptacion,
          variantes: [{ agente: roles.implementador.agente, manifiesto }],
        }],
      }, revision);
      if (!crearProyecto && !repoDelProyecto) guardarContextoLocal(idProyecto, { ...obtenerContextoLocal(idProyecto), repo: ruta });
      let mensaje = `Tarea «${nombre}» creada con ${objetivo.tareas.length} fases.`;
      try { await servicioObjetivos.continuar(objetivo.id, true, true); }
      catch (e) { mensaje += ` Quedó en pausa. ${String(e)}`; }
      agregarMensajeChat(idProyecto, { rol: 'sistema', texto: mensaje, objetivoId: objetivo.id });
      await cargarTareas(true);
      irTarea(idProyecto, objetivo.id, 'fases');
      solicitudApp = undefined;
      proyectoCreado = undefined;
      titulo = ''; criterio = '';
      alCerrar();
    } catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; tareasUI.creando = null; }
  }
</script>

{#if abierto}
<Portal>
  <div class="velo"><button class="fondo" transition:alternarMovimiento|global={{ ...velo, dur: .16, durReducida: .06 }} aria-label="Cerrar nueva tarea" onclick={cerrar}></button>
    <div role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="nueva-tarea-titulo" class="dialogo" transition:alternarMovimiento|global={efectoHoja} use:focoDialogo={cerrar}>
      <header><h2 id="nueva-tarea-titulo">{appEscritorio ? 'Nueva app' : nuevoProyecto ? 'Nuevo proyecto' : 'Nueva tarea'}</h2><button type="button" aria-label="Cerrar" onclick={cerrar} disabled={ocupado}>×</button></header>
      <form onsubmit={(evento) => evento.preventDefault()}>
        <SelectorPermisos valor={permisos} deshabilitado={ocupado} alCambiar={valor => { permisos = valor; }} />
        {#if !crearProyecto}<label>Proyecto<select bind:value={proyectoId} required disabled={ocupado}>{#each proyectos.lista as p}<option value={p.id}>{p.nombre}</option>{/each}</select></label>{/if}
        <label>{appEscritorio ? 'Nombre de la app' : nuevoProyecto ? 'Nombre del proyecto' : 'Nombre de la tarea'}<input name="titulo" bind:value={titulo} maxlength="200" required autocomplete="off" placeholder="Nombre" disabled={ocupado || !!proyectoCreado} /></label>
        {#if crearProyecto || !repoDelProyecto}<label>Carpeta del repositorio<span class="carpeta"><input bind:value={repo} autocomplete="off" disabled={ocupado || !!proyectoCreado} /><button type="button" onclick={elegirCarpeta} disabled={ocupado || !!proyectoCreado}>Elegir…</button></span><small class="ayuda">{crearProyecto ? 'Este repositorio se guarda con el proyecto.' : 'Este proyecto todavía no tiene carpeta. Se guarda para las próximas tareas.'}</small></label>{/if}
        {#if estadoCarpeta === 'sin_git' || estadoCarpeta === 'vacia'}<div class="aviso" role="status"><p>{#if estadoCarpeta === 'vacia'}Esta carpeta no tiene archivos. Si la preparas, Quimera crea un README.md y el primer commit para que los agentes tengan desde dónde partir.{:else}Esta carpeta todavía no usa Git. Quimera lo necesita para que cada agente trabaje en una copia aparte y para revisar y deshacer sus cambios. Si la preparas, se crea el repositorio y un primer commit con lo que ya tiene; tus archivos no cambian.{/if}</p><button type="button" onclick={prepararCarpeta} disabled={ocupado || preparando}>{preparando ? 'Preparando…' : 'Preparar carpeta'}</button></div>
        {:else if estadoCarpeta === 'no_existe'}<p class="ayuda">Esa carpeta no existe.</p>{/if}
        {#snippet campoCriterio()}
          <label>Criterio de aceptación<textarea bind:value={criterio} rows="3" placeholder="Si lo dejas vacío, se usa el nombre de la tarea" disabled={ocupado}></textarea></label>
        {/snippet}
        {#if crearProyecto}
          <label>¿Qué debe hacer {appEscritorio ? 'la app' : 'el proyecto'}?<textarea bind:value={criterio} rows="3" required disabled={ocupado}></textarea></label>
        {:else if criterioInicial}{@render campoCriterio()}{/if}
        <details use:plegable><summary>Opciones avanzadas</summary>
          <div class="avanzado">
            <p class="ayuda">Quimera usa el último commit y el alcance del proyecto si dejas esos campos vacíos.</p>
            <SelectorRoles bind:roles bind:cuentaCodex bind:cuentaClaude bind:cuentaAgy deshabilitado={ocupado || deteccion !== 'lista'} opciones={agentes} {revisores} compacto />
            {#if !criterioInicial && !crearProyecto}{@render campoCriterio()}{/if}
            <label>Partir de (rama o commit)<input bind:value={base} autocomplete="off" placeholder="HEAD" disabled={ocupado} /></label>
            <label>Archivos que puede modificar<textarea bind:value={archivos} rows="3" placeholder="Vacío: todo el proyecto. Para restringir: src/**, un patrón por línea" disabled={ocupado}></textarea></label>
            <label>Archivos de prueba<textarea bind:value={pruebas} rows="2" placeholder="Opcional, uno por línea" disabled={ocupado}></textarea></label>
            <label>Comando de pruebas<input bind:value={comando} autocomplete="off" placeholder="{comando ? 'Detectado automáticamente' : 'No se detectó; escribe el comando'}" disabled={ocupado} /></label>
            {#if !comando.trim()}<p class="ayuda" role="status">Este proyecto no tiene un comando de pruebas detectado. Escribe uno para ejecutar pruebas; si lo dejas vacío, el auditor verá que no se ejecutaron.</p>{/if}
          </div>
        </details>
        {#if error}<p role="alert" class="error">{error}</p>{/if}
        {#if proyectoCreado && error}<p class="ayuda">El proyecto «{proyectoCreado.nombre}» quedó guardado. Puedes reintentar la creación de la tarea aquí.</p>{/if}
        {#if deteccion === 'cargando'}<p role="status" class="ayuda">Detectando agentes…</p>
        {:else if deteccion === 'lista'}
          <p class="ayuda">{NOMBRE_AGENTE[roles.implementador.agente]} implementa · {NOMBRE_AGENTE[roles.supervisor.agente]} supervisa</p>
          {#if roles.auditor.agente === roles.implementador.agente}<p class="ayuda">Auditoría con el mismo proveedor (sesión aislada)</p>{/if}
        {:else}
          <p role="status" class="ayuda">{deteccion === 'vacia' ? 'Inicia sesión en un agente para continuar.' : 'No se pudieron consultar los agentes.'} <button type="button" class="control-vista" onclick={cargarAgentes}>Reintentar</button></p>
        {/if}
        {#if deteccion === 'lista' && repo.trim() && titulo.trim() && (!crearProyecto || criterio.trim())}
          <FasesPrevistas prompt={pedido} {repo} agente={roles.implementador.agente}
            proveedoresPermitidos={agentes} proyectoPlan={proyectoParaPlan?.trabajo_id ?? proyectoParaPlan?.id}
            concurrenciaMaximaFases={2} onCrear={crear} />
        {/if}
        <footer><button type="button" onclick={cerrar} disabled={ocupado}>Cancelar</button></footer>
      </form>
    </div>
  </div>
</Portal>
{/if}

<style>
  .velo{position:fixed;inset:0;z-index:60;display:grid;place-items:center;padding:16px}.fondo{background:rgba(0, 0, 0,.65);position:absolute;inset:0;width:100%;height:100%;cursor:default}.dialogo{position:relative;width:min(740px,100%);max-height:90vh;overflow:auto;padding:24px;background:var(--panel);border:1px solid var(--linea2);border-radius:16px;box-shadow:0 16px 36px rgba(0,0,0,.35)}header,footer{display:flex;align-items:center;justify-content:space-between;gap:12px}h2{margin:0;font-size: 1.375rem;font-weight:700}form,.avanzado{display:grid;gap:13px}label{display:grid;gap:5px;font-size: 0.8125rem;font-weight:600}input,select,textarea{width:100%;padding:10px 12px;background:var(--campo);border:1px solid var(--linea2);border-radius:9px;color:var(--txt);font: inherit}details{border-top:1px solid var(--linea);padding-top:12px}summary{cursor:default;color:var(--txt2);font-size: 0.8125rem}.avanzado{padding-top:12px}.carpeta{display:flex;gap:8px}.aviso{display:grid;gap:10px;padding:12px;border:1px solid var(--linea2);border-radius:10px;background:var(--campo)}.aviso p{margin:0;font-size: 0.75rem;line-height:1.45;color:var(--txt2)}.aviso button{justify-self:start;padding:8px 12px;border-radius:9px;border:1px solid var(--vidrio-pri-borde);background:var(--vidrio-pri-fondo);color:var(--vidrio-pri-texto);font-weight:650}.carpeta button{flex:none;padding:10px 14px;border-radius:9px;border:1px solid var(--linea2);background:var(--campo);color:var(--txt);font-weight:600}footer{margin-top:8px}footer button{padding:10px 14px;border-radius:9px;border:1px solid var(--linea2);background:var(--campo);color:var(--txt)}.error{color:var(--rojo)}.ayuda{margin:0;font-size: 0.75rem;font-weight:400;color:var(--txt3);line-height:1.45}button:focus-visible,input:focus-visible,select:focus-visible,textarea:focus-visible,summary:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
</style>
