<script lang="ts">
  import { caja, alternarMovimiento, relleno, velo } from '$lib/ui/movimiento';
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
  import { ESTADO_FASES_VACIO, type EstadoFasesPrevistas } from '$lib/modulos/persistente/planFasesModelo';
  import {
    datosListosParaPlan,
    etiquetaBotonPrincipal,
    pasoActualNuevaTarea,
    PASOS_NUEVA_TAREA,
    principalDeshabilitadoNuevaTarea,
    queFaltaNuevaTarea,
    type EstadoCarpeta,
    type EstadoDeteccion,
  } from './nuevaTareaModelo';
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
  let deteccion = $state<EstadoDeteccion>('cargando');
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
  let estadoPlan = $state<EstadoFasesPrevistas>(ESTADO_FASES_VACIO);
  let fasesRef = $state<ReturnType<typeof FasesPrevistas>>();

  let estadoCarpeta = $state<EstadoCarpeta>('');
  let preparando = $state(false);
  const estaOcupado = $derived(ocupado || preparando || estadoPlan.cargando || estadoPlan.creando);
  const datosEstado = $derived({
    crearProyecto,
    proyectoId,
    titulo,
    repo,
    criterio,
    estadoCarpeta,
    deteccion,
    faltaPlan: estadoPlan.faltaPlan,
    planListo: estadoPlan.planListo,
    planificando: estadoPlan.cargando,
    creando: ocupado || estadoPlan.creando,
    puedePlanificar: estadoPlan.puedePlanificar,
    puedeCrear: estadoPlan.puedeCrear && !ocupado,
  });
  const mostrarPlan = $derived(datosListosParaPlan(datosEstado));
  const pasoActual = $derived(pasoActualNuevaTarea(datosEstado));
  const faltaTexto = $derived(queFaltaNuevaTarea(datosEstado));
  const etiquetaPrincipal = $derived(etiquetaBotonPrincipal(datosEstado));
  const principalDeshabilitado = $derived(principalDeshabilitadoNuevaTarea(datosEstado));

  $effect(() => {
    if (!abierto || !mostrarPlan) estadoPlan = ESTADO_FASES_VACIO;
  });

  function cerrar() {
    if (estaOcupado) return;
    alCerrar();
  }

  function evitarEnvioConEnter(evento: KeyboardEvent) {
    if (evento.key === 'Enter' && evento.target instanceof HTMLInputElement && evento.target.type !== 'checkbox') {
      evento.preventDefault();
    }
  }

  function accionPrincipal() {
    if (principalDeshabilitado) return;
    if (estadoPlan.planListo) void fasesRef?.crear();
    else void fasesRef?.planificar();
  }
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
    <div role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="nueva-tarea-titulo" class="dialogo vista-escritorio" transition:alternarMovimiento|global={efectoHoja} use:focoDialogo={cerrar}>
      <header class="cabecera">
        <div class="cabecera-fila">
          <h2 id="nueva-tarea-titulo">{appEscritorio ? 'Nueva app' : nuevoProyecto ? 'Nuevo proyecto' : 'Nueva tarea'}</h2>
          <button type="button" class="control-vista icono-vista" aria-label="Cerrar" onclick={cerrar} disabled={estaOcupado}>×</button>
        </div>
        <ol class="pasos" aria-label="Pasos">
          {#each PASOS_NUEVA_TAREA as paso (paso.numero)}
            <li class="paso" class:activo={pasoActual === paso.numero} class:listo={pasoActual > paso.numero} aria-current={pasoActual === paso.numero ? 'step' : undefined}>
              <span class="paso-num">{paso.numero}</span>
              <span>{paso.etiqueta}</span>
            </li>
          {/each}
        </ol>
      </header>
      <form class="cuerpo" onsubmit={(evento) => evento.preventDefault()} onkeydown={evitarEnvioConEnter}>
        {#if !crearProyecto}<label>Proyecto<select bind:value={proyectoId} required disabled={estaOcupado}>{#each proyectos.lista as p}<option value={p.id}>{p.nombre}</option>{/each}</select></label>{/if}
        <label>{appEscritorio ? 'Nombre de la app' : nuevoProyecto ? 'Nombre del proyecto' : 'Nombre de la tarea'}<input name="titulo" bind:value={titulo} maxlength="200" required autocomplete="off" placeholder="Nombre" disabled={estaOcupado || !!proyectoCreado} /></label>
        {#if crearProyecto || !repoDelProyecto}<label>Carpeta del repositorio<span class="carpeta"><input bind:value={repo} autocomplete="off" disabled={estaOcupado || !!proyectoCreado} /><button type="button" class="control-vista" onclick={elegirCarpeta} disabled={estaOcupado || !!proyectoCreado}>Elegir…</button></span><small class="ayuda">{crearProyecto ? 'Este repositorio se guarda con el proyecto.' : 'Este proyecto todavía no tiene carpeta. Se guarda para las próximas tareas.'}</small></label>{/if}
        {#if estadoCarpeta === 'sin_git' || estadoCarpeta === 'vacia'}<div class="aviso" role="status"><p>{#if estadoCarpeta === 'vacia'}Esta carpeta no tiene archivos. Si la preparas, Quimera crea un README.md y el primer commit para que los agentes tengan desde dónde partir.{:else}Esta carpeta todavía no usa Git. Quimera lo necesita para que cada agente trabaje en una copia aparte y para revisar y deshacer sus cambios. Si la preparas, se crea el repositorio y un primer commit con lo que ya tiene; tus archivos no cambian.{/if}</p><button type="button" use:relleno class="control-vista primaria-vista" onclick={prepararCarpeta} disabled={estaOcupado}>{preparando ? 'Preparando…' : 'Preparar carpeta'}</button></div>
        {:else if estadoCarpeta === 'no_existe'}<p class="ayuda">Esa carpeta no existe.</p>{/if}
        {#snippet campoCriterio()}
          <label>Criterio de aceptación<textarea bind:value={criterio} rows="3" placeholder="Si lo dejas vacío, se usa el nombre de la tarea" disabled={estaOcupado}></textarea></label>
        {/snippet}
        {#if crearProyecto}
          <label>¿Qué debe hacer {appEscritorio ? 'la app' : 'el proyecto'}?<textarea bind:value={criterio} rows="3" required disabled={estaOcupado}></textarea></label>
        {:else if criterioInicial}{@render campoCriterio()}{/if}
        <SelectorPermisos valor={permisos} deshabilitado={estaOcupado} alCambiar={valor => { permisos = valor; }} />
        <details use:plegable><summary>Opciones avanzadas</summary>
          <div class="avanzado">
            <p class="ayuda">Quimera usa el último commit y el alcance del proyecto si dejas esos campos vacíos.</p>
            <SelectorRoles bind:roles bind:cuentaCodex bind:cuentaClaude bind:cuentaAgy deshabilitado={estaOcupado || deteccion !== 'lista'} opciones={agentes} {revisores} compacto />
            {#if !criterioInicial && !crearProyecto}{@render campoCriterio()}{/if}
            <label>Partir de (rama o commit)<input bind:value={base} autocomplete="off" placeholder="HEAD" disabled={estaOcupado} /></label>
            <label>Archivos que puede modificar<textarea bind:value={archivos} rows="3" placeholder="Vacío: todo el proyecto. Para restringir: src/**, un patrón por línea" disabled={estaOcupado}></textarea></label>
            <label>Archivos de prueba<textarea bind:value={pruebas} rows="2" placeholder="Opcional, uno por línea" disabled={estaOcupado}></textarea></label>
            <label>Comando de pruebas<input bind:value={comando} autocomplete="off" placeholder="{comando ? 'Detectado automáticamente' : 'No se detectó; escribe el comando'}" disabled={estaOcupado} /></label>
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
        {#if mostrarPlan}
          <FasesPrevistas bind:this={fasesRef} prompt={pedido} {repo} agente={roles.implementador.agente}
            proveedoresPermitidos={agentes} proyectoPlan={proyectoParaPlan?.trabajo_id ?? proyectoParaPlan?.id}
            concurrenciaMaximaFases={2} onCrear={crear} accionesExternas
            alCambiarEstado={(estado) => (estadoPlan = estado)} />
        {/if}
      </form>
      <footer class="pie">
        <p class="pie-estado" role="status">{faltaTexto}</p>
        <div class="pie-acciones">
          <button type="button" class="control-vista" onclick={cerrar} disabled={estaOcupado}>Cancelar</button>
          <button type="button" use:relleno class="control-vista primaria-vista" onclick={accionPrincipal} disabled={principalDeshabilitado}>{etiquetaPrincipal}</button>
        </div>
      </footer>
    </div>
  </div>
</Portal>
{/if}

<style>
  .velo { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; padding: var(--s4); }
  .fondo { background: var(--velo-escritorio); position: absolute; inset: 0; width: 100%; height: 100%; cursor: default; }
  .dialogo {
    position: relative;
    display: flex;
    flex-direction: column;
    width: min(640px, 100%);
    max-height: min(88vh, 760px);
    overflow: hidden;
    background: var(--panel);
    border: 1px solid var(--linea2);
    border-radius: var(--r-dialogo);
    box-shadow: var(--shadow-raised);
  }
  .cabecera {
    flex: none;
    display: grid;
    gap: 10px;
    padding: 16px 20px 12px;
    border-bottom: 1px solid var(--linea);
    background: var(--panel);
  }
  .cabecera-fila { display: flex; align-items: center; justify-content: space-between; gap: var(--s3); }
  h2 { margin: 0; font-size: var(--f-dialogo); font-weight: 700; }
  .pasos {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px;
    list-style: none;
    margin: 0;
    padding: 0;
    font-size: var(--f-sec);
    color: var(--txt3);
  }
  .paso { display: inline-flex; align-items: center; gap: 6px; }
  .paso-num {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    display: inline-grid;
    place-items: center;
    font-size: var(--f-etiqueta);
    font-weight: 600;
    border: 1px solid var(--linea2);
    color: var(--txt3);
  }
  .paso.activo { color: var(--txt); font-weight: 600; }
  .paso.activo .paso-num { background: var(--pri); border-color: var(--pri); color: var(--sobre-pri); }
  .paso.listo { color: var(--txt2); }
  .paso.listo .paso-num { background: var(--okf); border-color: var(--ok); color: var(--ok); }
  .cuerpo {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 16px 20px;
    display: grid;
    gap: 14px;
    align-content: start;
  }
  .avanzado { display: grid; gap: 12px; padding-top: 12px; }
  label { display: grid; gap: 5px; font-size: var(--f-base); font-weight: 600; }
  input, select, textarea {
    width: 100%;
    padding: 8px 10px;
    background: var(--campo);
    border: 1px solid var(--linea2);
    border-radius: var(--r-control);
    color: var(--txt);
    font: inherit;
  }
  details { border-top: 1px solid var(--linea); padding-top: 12px; }
  summary { cursor: default; color: var(--txt2); font-size: var(--f-base); }
  .carpeta { display: flex; gap: var(--s2); align-items: stretch; }
  .carpeta .control-vista { padding-inline: 12px; font-size: var(--f-base); font-weight: 600; }
  .aviso {
    display: grid;
    gap: 10px;
    padding: 12px;
    border: 1px solid var(--linea2);
    border-radius: var(--r-tarjeta);
    background: var(--campo);
  }
  .aviso p { margin: 0; font-size: var(--f-sec); line-height: 1.45; color: var(--txt2); }
  .aviso .control-vista { justify-self: start; padding-inline: 12px; font-weight: 600; }
  .pie {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    padding: 12px 20px;
    border-top: 1px solid var(--linea);
    background: var(--panel);
  }
  .pie-estado {
    margin: 0;
    min-width: 0;
    font-size: var(--f-sec);
    color: var(--txt3);
    line-height: 1.35;
  }
  .pie-acciones { display: flex; align-items: center; gap: var(--s2); flex: none; }
  .pie-acciones .control-vista { min-height: var(--h-control); padding: 0 14px; font-size: var(--f-base); font-weight: 600; }
  .error { margin: 0; color: var(--rojo); font-size: var(--f-sec); }
  .ayuda { margin: 0; font-size: var(--f-sec); font-weight: 400; color: var(--txt3); line-height: 1.45; }
  button:focus-visible, input:focus-visible, select:focus-visible, textarea:focus-visible, summary:focus-visible {
    outline: 2px solid var(--focus-line);
    outline-offset: 2px;
  }
</style>
