<script lang="ts">
  import { relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { enTauri } from '$lib/util/tauri';
  import { textoAutor, type ResumenElemento } from '$lib/modulos/skills/catalogoModelo';
  import { limpiarErrorBiblioteca, servicioCatalogo } from '$lib/modulos/skills/catalogoServicio';
  import type { ElementoInstalado, PropuestaInstalacion } from '$lib/modulos/skills/instalacionModelo';
  import { servicioInstalacion } from '$lib/modulos/skills/instalacionServicio';
  import { estadoTamanoInstalacion } from '$lib/modulos/skills/instalacionLimitesModelo';
  import ModalAprobacionInstalacion from '$lib/modulos/skills/ModalAprobacionInstalacion.svelte';
  import type { SkillDetectada } from '$lib/modulos/skills/skillsLocalesModelo';
  import {
    detectarContextoProyecto,
    redactarSkillProyecto,
    type AgentePlan,
    type CapaStack,
    type TecnologiaDetectada,
    type TipoProyecto,
  } from '$lib/servicios/vistaFases';
  import {
    etiquetaCapaStack,
    hayOtrasRecomendaciones,
    recomendarSkillsInstaladas,
    type SkillInstaladaRecomendada,
    seleccionarSkillsCatalogo,
    stackParaEnvio,
    tituloRecomendaciones,
  } from './recomendacionesProyectoModelo';
  import StackProyecto from './StackProyecto.svelte';

  let {
    prompt,
    repo,
    agentePlan,
    cuentaConsulta,
    confirmado,
    modeloPlan = '',
    proyectoPlan,
    tipoProyecto,
    stack = $bindable<CapaStack[]>([]),
    stackSugerido,
    mostrarStack = false,
    palabrasSkills = [],
    skillsMarcadas = $bindable<string[]>([]),
    deshabilitado = false,
    asegurarProyecto,
    alCambiarRedactando,
  }: {
    prompt: string;
    repo: string;
    agentePlan: AgentePlan;
    cuentaConsulta: string;
    confirmado: boolean;
    modeloPlan?: string;
    proyectoPlan?: string;
    tipoProyecto?: TipoProyecto;
    stack?: CapaStack[];
    stackSugerido?: readonly CapaStack[];
    mostrarStack?: boolean;
    palabrasSkills?: string[];
    skillsMarcadas?: string[];
    deshabilitado?: boolean;
    asegurarProyecto?: () => Promise<{ id: string; nombre: string } | null>;
    alCambiarRedactando?: (redactando: boolean) => void;
  } = $props();

  let stackDetectado = $state<TecnologiaDetectada[]>([]);
  let detectadas = $state<SkillDetectada[]>([]);
  let instaladas = $state<ElementoInstalado[]>([]);
  let bloqueadasNombres = $state<Set<string>>(new Set());
  let candidatosCatalogo = $state<ResumenElemento[]>([]);
  // «Usar siempre»: ids de instaladas y nombres de detectadas que valen para todos los proyectos.
  let siempreIds = $state.raw<ReadonlySet<string>>(new Set());
  let siempreLocales = $state.raw<ReadonlySet<string>>(new Set());
  let buscandoSkills = $state(false);
  let errorAccion = $state('');
  let erroresSkills = $state<Record<string, string>>({});
  let avisoGuardado = $state('');

  let preparandoId = $state<string | null>(null);
  let propuestaActiva = $state<PropuestaInstalacion | null>(null);

  let redactandoSkill = $state(false);
  let guardandoSkill = $state(false);
  let borradorSkill = $state('');
  let skillGuardadaNombre = $state('');

  // «Actualizar» oculta lo mostrado y no elegido; las elegidas se quedan.
  let descartadas = $state.raw<ReadonlySet<string>>(new Set());
  // Instaladas en esta sesión desde las recomendaciones: van primero y marcadas.
  let recientes = $state.raw<ReadonlySet<string>>(new Set());
  let filtroSkills = $state('');
  let recarga = $state(0);
  let actualizando = $state(false);
  let avisoRecomendaciones = $state('');
  let rondaPendiente: { visibles: string[]; descartadas: ReadonlySet<string> } | undefined;
  let claveRonda = '';

  const tieneStack = $derived(mostrarStack || stackSugerido !== undefined || stack.length > 0);
  const candidatasInstaladas = $derived(
    recomendarSkillsInstaladas({
      detectadas,
      instaladas,
      bloqueadasNombres,
      elegidas: new Set([...skillsMarcadas.map(n => n.toLowerCase()), ...siempreLocales]),
      tipoProyecto,
      palabrasSkills,
    }),
  );
  const skillsInstaladas = $derived(
    candidatasInstaladas.filter(s => usaSiempre(s) || estaMarcada(s.name) || !descartadas.has(s.name.toLowerCase())),
  );
  const filtroNormalizado = $derived(filtroSkills.trim().toLowerCase());
  const skillsFiltradas = $derived(
    filtroNormalizado
      ? skillsInstaladas.filter(s => `${s.name} ${s.description ?? ''}`.toLowerCase().includes(filtroNormalizado))
      : skillsInstaladas,
  );
  const esReciente = (s: SkillInstaladaRecomendada) => recientes.has(s.name.toLowerCase());
  // Las principales no dependen de la casilla, para que una fila no salte de grupo al marcarla.
  const skillsPrincipales = $derived(
    [...skillsFiltradas.filter(esReciente), ...skillsFiltradas.filter(s => !esReciente(s) && (s.recomendada || usaSiempre(s)))],
  );
  const skillsOtras = $derived(skillsFiltradas.filter(s => !esReciente(s) && !s.recomendada && !usaSiempre(s)));
  const otrasConMarcadas = $derived(skillsOtras.filter(s => estaMarcada(s.name)).length);

  function origenCorto(skill: SkillInstaladaRecomendada) {
    return skill.origen === 'instalada' ? 'Biblioteca' : skill.etiquetaOrigen.split(' · ')[0];
  }

  const nombresExcluidos = $derived(
    new Set([
      ...descartadas,
      ...candidatasInstaladas.map(s => s.name.toLowerCase()),
      ...instaladas.map(i => i.name.toLowerCase()),
    ]),
  );
  const skillsCatalogo = $derived(
    seleccionarSkillsCatalogo({
      candidatos: candidatosCatalogo,
      excluidosNombres: nombresExcluidos,
      tipoProyecto,
      palabrasSkills,
      limite: 5,
    }),
  );
  const tieneContenido = $derived(
    Boolean(
      tipoProyecto ||
      tieneStack ||
      stackDetectado.length > 0 ||
      palabrasSkills.length > 0,
    ),
  );
  const puedeOfrecerCrearSkill = $derived(
    !buscandoSkills &&
      !skillsInstaladas.some(s => s.recomendada) &&
      skillsCatalogo.length === 0 &&
      !skillGuardadaNombre &&
      Boolean(tipoProyecto || palabrasSkills.length > 0),
  );

  function estaMarcada(name: string) {
    return skillsMarcadas.some(n => n.toLowerCase() === name.toLowerCase());
  }

  function usaSiempre(skill: SkillInstaladaRecomendada) {
    return skill.id ? siempreIds.has(skill.id) : siempreLocales.has(skill.name.toLowerCase());
  }

  function nombresVisibles() {
    return [...skillsInstaladas.map(s => s.name), ...skillsCatalogo.map(e => e.item.name)].map(n => n.toLowerCase());
  }

  function actualizarRecomendaciones() {
    if (buscandoSkills) return;
    const visibles = nombresVisibles();
    rondaPendiente = { visibles, descartadas };
    descartadas = new Set([...descartadas, ...visibles.filter(n => !estaMarcada(n) && !skillsInstaladas.some(s => usaSiempre(s) && s.name.toLowerCase() === n))]);
    avisoRecomendaciones = '';
    actualizando = true;
    recarga += 1;
  }

  function cerrarRonda(falloBiblioteca: boolean) {
    const ronda = rondaPendiente;
    if (!ronda) return;
    rondaPendiente = undefined;
    actualizando = false;
    if (hayOtrasRecomendaciones(ronda.visibles, nombresVisibles())) return;
    descartadas = ronda.descartadas;
    avisoRecomendaciones = falloBiblioteca
      ? 'No se pudo consultar la biblioteca. Inténtalo de nuevo.'
      : 'No hay otras recomendaciones para este pedido.';
  }

  /** Aplica al proyecto recién creado las skills marcadas antes de que existiera. */
  export async function activarSkillsElegidas(proyectoId: string, ruta: string) {
    const locales = detectadas
      .filter(s => !s.conflicto && estaMarcada(s.name))
      .map(s => ({ name: s.name, sha256Total: s.sha256Total }));
    if (locales.length) await servicioInstalacion().consultarSkillsLocales(proyectoId, ruta, locales);
    const ids = instaladas
      .filter(s => s.tipo === 'skills' && estaMarcada(s.name))
      .map(s => ({ id: s.id, marcada: true }));
    if (ids.length) await servicioInstalacion().skillsMarcadas(proyectoId, ids);
  }

  $effect(() => {
    alCambiarRedactando?.(redactandoSkill);
  });

  $effect(() => {
    const ruta = repo.trim();
    if (!ruta || !enTauri()) {
      stackDetectado = [];
      return;
    }
    let cancelado = false;
    detectarContextoProyecto(ruta)
      .then(ctx => {
        if (!cancelado) stackDetectado = ctx.stack_detectado ?? [];
      })
      .catch(() => {
        if (!cancelado) stackDetectado = [];
      });
    return () => {
      cancelado = true;
    };
  });

  $effect(() => {
    const ruta = repo.trim();
    const proy = proyectoPlan?.trim() || null;
    const palabras = [...palabrasSkills];
    const tipo = tipoProyecto;
    const clave = `${tipo ?? ''}|${palabras.join(',')}`;
    void recarga;
    if (clave !== claveRonda) {
      claveRonda = clave;
      descartadas = new Set();
      rondaPendiente = undefined;
      actualizando = false;
      avisoRecomendaciones = '';
    }
    if (!enTauri() || (!tipo && palabras.length === 0)) {
      detectadas = [];
      instaladas = [];
      candidatosCatalogo = [];
      buscandoSkills = false;
      return;
    }

    let cancelado = false;
    let falloBiblioteca = false;
    buscandoSkills = true;
    const instSrv = servicioInstalacion();
    const catSrv = servicioCatalogo();

    const cargaLocales = instSrv
      .consultarSkillsLocales(proy, ruta || null)
      .then(res => {
        if (cancelado) return;
        detectadas = res.skills;
        const bloq = new Set(
          (res.seguridad?.revisiones ?? [])
            .filter(r => r.tipo === 'skills' && r.bloqueada)
            .map(r => r.nombre.toLowerCase()),
        );
        bloqueadasNombres = bloq;
        if (res.activas.length > 0) {
          const activas = res.activas.map(a => a.name);
          skillsMarcadas = [...new Set([...skillsMarcadas, ...activas])];
        }
      })
      .catch(() => {
        if (!cancelado) detectadas = [];
      });

    // Las instaladas para todo Quimera se ofrecen también antes de que el proyecto exista.
    const cargaInstaladas = Promise.all([
      Promise.all([proy, 'equipo'].filter((id): id is string => Boolean(id))
        .map(id => instSrv.listarInstalados(id, { tipo: 'skills' }))),
      instSrv.skillsMarcadas(proy ?? 'equipo'),
    ])
      .then(([listas, marcas]) => {
        if (cancelado) return;
        instaladas = [...new Map(listas.flatMap(l => l.elementos).map(e => [e.id, e])).values()];
        siempreIds = new Set(marcas.siempre);
        const propias = proy ? instaladas.filter(e => marcas.marcadas.includes(e.id)).map(e => e.name) : [];
        if (propias.length) skillsMarcadas = [...new Set([...skillsMarcadas, ...propias])];
      })
      .catch(() => {
        if (!cancelado) instaladas = [];
      });

    const cargaSiempre = instSrv
      .consultarSkillsLocales('equipo', ruta || null)
      .then(res => {
        if (!cancelado) siempreLocales = new Set(res.activas.map(a => a.name.toLowerCase()));
      })
      .catch(() => {
        if (!cancelado) siempreLocales = new Set();
      });

    const terminos = palabras.slice(0, 6);
    const cargaCatalogo = terminos.length
      ? Promise.allSettled(
          terminos.map(texto =>
            catSrv.consultarCatalogo({ tipo: 'skills', texto, limite: 20, mostrarBloqueadas: false }),
          ),
        ).then(resultados => {
          if (cancelado) return;
          falloBiblioteca = resultados.some(r => r.status === 'rejected');
          // Sin respuesta de la biblioteca se conserva lo que ya se veía.
          if (resultados.every(r => r.status === 'rejected')) return;
          const acumulados: ResumenElemento[] = [];
          for (const r of resultados) {
            if (r.status === 'fulfilled') acumulados.push(...r.value.items);
          }
          candidatosCatalogo = acumulados;
        })
      : Promise.resolve().then(() => {
          if (!cancelado) candidatosCatalogo = [];
        });

    Promise.allSettled([cargaLocales, cargaInstaladas, cargaSiempre, cargaCatalogo]).finally(() => {
      if (cancelado) return;
      buscandoSkills = false;
      cerrarRonda(falloBiblioteca);
    });

    return () => {
      cancelado = true;
    };
  });

  async function guardarEleccion(proyecto: string, skill: SkillInstaladaRecomendada, marcada: boolean) {
    if (skill.id) await servicioInstalacion().skillsMarcadas(proyecto, [{ id: skill.id, marcada }]);
    else await servicioInstalacion().consultarSkillsLocales(proyecto, repo.trim() || null, [
      { name: skill.name, sha256Total: marcada ? skill.sha256Total : null },
    ]);
  }

  async function alternarSkill(skill: SkillInstaladaRecomendada, marcada: boolean) {
    errorAccion = '';
    erroresSkills[skill.name] = '';
    skillsMarcadas = marcada
      ? [...new Set([...skillsMarcadas, skill.name])]
      : skillsMarcadas.filter(n => n.toLowerCase() !== skill.name.toLowerCase());

    const proy = proyectoPlan?.trim();
    if (!proy || !enTauri()) return;
    try {
      await guardarEleccion(proy, skill, marcada);
    } catch (e) {
      erroresSkills[skill.name] = limpiarErrorBiblioteca(e, 'No se pudo actualizar la skill en este proyecto.');
    }
  }

  async function alternarSiempre(skill: SkillInstaladaRecomendada, siempre: boolean) {
    erroresSkills[skill.name] = '';
    try {
      await guardarEleccion('equipo', skill, siempre);
      const actual = new Set(skill.id ? siempreIds : siempreLocales);
      const clave = skill.id ?? skill.name.toLowerCase();
      if (siempre) actual.add(clave);
      else actual.delete(clave);
      if (skill.id) siempreIds = actual;
      else siempreLocales = actual;
    } catch (e) {
      erroresSkills[skill.name] = limpiarErrorBiblioteca(e, 'No se pudo cambiar «usar siempre».');
    }
  }

  async function solicitarInstalacion(id: string) {
    if (preparandoId || deshabilitado) return;
    const item = candidatosCatalogo.find(item => item.id === id);
    if (!item || estadoTamanoInstalacion(item).deshabilitado) return;
    erroresSkills[id] = '';
    avisoGuardado = '';
    preparandoId = id;
    try {
      const destino = proyectoPlan?.trim()
        ? { id: proyectoPlan.trim(), nombre: proyectoPlan.trim() }
        : await asegurarProyecto?.();
      if (!destino) return;
      propuestaActiva = await servicioInstalacion().prepararInstalacion(destino.id, id, {
        proyectoNombre: destino.nombre,
      });
    } catch (e) {
      erroresSkills[id] = limpiarErrorBiblioteca(e, 'No se pudo preparar la instalación de la skill.');
    } finally {
      preparandoId = null;
    }
  }

  function alAprobarInstalacion(instalado: ElementoInstalado) {
    propuestaActiva = null;
    instaladas = [...instaladas.filter(i => i.id !== instalado.id), instalado];
    recientes = new Set([...recientes, instalado.name.toLowerCase()]);
    filtroSkills = '';
    avisoGuardado = '';
    // Quien pulsa «Instalar» quiere usarla: queda marcada para este proyecto.
    void alternarSkill({
      id: instalado.id,
      name: instalado.name,
      description: instalado.description,
      origen: 'instalada',
      etiquetaOrigen: 'Instalada desde la biblioteca',
      sha256Total: instalado.sha256Total,
      conflicto: false,
      puntaje: 0,
      recomendada: false,
    }, true);
  }

  async function redactarSkill() {
    errorAccion = '';
    avisoGuardado = '';
    if (!confirmado) {
      errorAccion = 'Marca la casilla de autorización de consumo arriba antes de redactar la skill.';
      return;
    }
    if (!repo.trim() || !prompt.trim() || !cuentaConsulta) {
      errorAccion = 'Completa el pedido, la carpeta y la cuenta de planificación antes de redactar la skill.';
      return;
    }
    redactandoSkill = true;
    try {
      const generada = await redactarSkillProyecto(
        prompt.trim(),
        repo.trim(),
        agentePlan,
        cuentaConsulta,
        confirmado,
        modeloPlan || undefined,
        proyectoPlan,
        tipoProyecto,
        stackParaEnvio(stack),
      );
      borradorSkill = generada.contenido;
    } catch (e) {
      errorAccion = limpiarErrorBiblioteca(e, 'No se pudo redactar la skill.');
    } finally {
      redactandoSkill = false;
    }
  }

  async function guardarSkillGenerada() {
    if (guardandoSkill || !borradorSkill.trim()) return;
    errorAccion = '';
    guardandoSkill = true;
    try {
      const destino = proyectoPlan?.trim()
        ? { id: proyectoPlan.trim(), nombre: proyectoPlan.trim() }
        : await asegurarProyecto?.();
      if (!destino) return;
      const guardada = await servicioInstalacion().guardarSkillLocal(destino.id, borradorSkill);
      skillGuardadaNombre = guardada.name;
      skillsMarcadas = [...new Set([...skillsMarcadas, guardada.name])];
      borradorSkill = '';
      avisoGuardado = `Skill «${guardada.name}» guardada y activada (${guardada.origen}).`;
    } catch (e) {
      errorAccion = limpiarErrorBiblioteca(e, 'No se pudo guardar la skill.');
    } finally {
      guardandoSkill = false;
    }
  }
</script>

{#if tieneContenido}
  <details class="rec-bloque" use:plegable open>
    <summary class="rec-resumen">{tituloRecomendaciones(tipoProyecto)}</summary>
    <div class="rec-contenido">
      {#if stackDetectado.length > 0}
        <section class="rec-seccion" aria-label="Tecnologías ya detectadas en la carpeta">
          <h4>Lo que ya usa este proyecto</h4>
          <ul class="rec-lista-compacta">
            {#each stackDetectado as det (det.capa)}
              <li class="rec-detectado">
                <span class="rec-capa">{etiquetaCapaStack(det.capa)}</span>
                <strong>{det.tecnologia}</strong>
                <small class="rec-meta">{det.evidencia}</small>
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      {#if tieneStack}
        <StackProyecto bind:stack recomendado={stackSugerido ?? []} detectado={stackDetectado}
          deshabilitado={deshabilitado || redactandoSkill} />
      {/if}

      {#snippet filaSkill(skill: SkillInstaladaRecomendada)}
        {@const siempre = usaSiempre(skill)}
        {@const activa = siempre || estaMarcada(skill.name)}
        <li class="rec-fila" class:activa>
          <label class="rec-fila-check" title={skill.description || skill.name}>
            <input
              type="checkbox"
              checked={activa}
              disabled={deshabilitado || siempre || skill.conflicto}
              onchange={(e) => void alternarSkill(skill, e.currentTarget.checked)}
            />
            <span class="rec-fila-texto">
              <span class="rec-fila-nombre">
                <strong>{skill.name}</strong>
                <small class="rec-meta">{origenCorto(skill)}</small>
                {#if esReciente(skill)}<span class="rec-insignia trabajando">Recién instalada</span>{/if}
                {#if skill.conflicto}<span class="rec-insignia necesita">Conflicto</span>{/if}
              </span>
              {#if skill.description}
                <span class="rec-fila-desc">{skill.description}</span>
              {/if}
            </span>
          </label>
          <label class="rec-fila-siempre" title="Usar en todos los proyectos">
            <input type="checkbox" role="switch" checked={siempre} disabled={deshabilitado || skill.conflicto}
              aria-label={`Usar siempre ${skill.name}`}
              onchange={(e) => void alternarSiempre(skill, e.currentTarget.checked)} />
            <span>Siempre</span>
          </label>
          {#if erroresSkills[skill.name]}
            <div class="rec-error rec-fila-error" role="alert">
              <span>{erroresSkills[skill.name]}</span>
              <button type="button" class="control-vista" aria-label={`Cerrar error de ${skill.name}`}
                onclick={() => { erroresSkills[skill.name] = ''; }}>Cerrar</button>
            </div>
          {/if}
        </li>
      {/snippet}

      {#if skillsInstaladas.length > 0}
        <section class="rec-seccion" aria-label="Skills instaladas">
          <div class="rec-skills-cabecera">
            <h4>Skills instaladas</h4>
            <span class="rec-meta">Solo se usan las que marques.</span>
            {#if skillsInstaladas.length > 8}
              <input class="rec-filtro" type="search" placeholder="Buscar skill" aria-label="Buscar entre las skills instaladas"
                bind:value={filtroSkills} />
            {/if}
          </div>
          {#if skillsPrincipales.length > 0}
            <ul class="rec-filas">
              {#each skillsPrincipales as skill (skill.name)}
                {@render filaSkill(skill)}
              {/each}
            </ul>
          {/if}
          {#if skillsOtras.length > 0}
            <details class="rec-otras" use:plegable open={skillsPrincipales.length === 0 || otrasConMarcadas > 0 || Boolean(filtroNormalizado)}>
              <summary class="rec-otras-resumen">
                Otras instaladas ({skillsOtras.length}){otrasConMarcadas ? ` · ${otrasConMarcadas} marcada${otrasConMarcadas === 1 ? '' : 's'}` : ''}
              </summary>
              <ul class="rec-filas">
                {#each skillsOtras as skill (skill.name)}
                  {@render filaSkill(skill)}
                {/each}
              </ul>
            </details>
          {/if}
          {#if skillsFiltradas.length === 0}
            <p class="rec-meta">Ninguna skill coincide con «{filtroSkills.trim()}».</p>
          {/if}
        </section>
      {/if}

      {#if skillsCatalogo.length > 0}
        <section class="rec-seccion" aria-label="Skills recomendadas de la biblioteca">
          <h4>De la biblioteca de Quimera</h4>
          <ul class="rec-lista-skills">
            {#each skillsCatalogo as entrada (entrada.item.id)}
              {@const tamano = estadoTamanoInstalacion(entrada.item)}
              <li class="rec-skill-item rec-catalogo-fila">
                <div class="rec-skill-cuerpo">
                  <div class="rec-skill-titulo">
                    <strong>{entrada.item.name}</strong>
                    <small class="rec-meta">{textoAutor(entrada.item.author)}</small>
                    {#if entrada.verificado}
                      <span class="rec-insignia verificada">Verificado</span>
                    {/if}
                    <span class={`rec-insignia ${entrada.claseSeguridad}`} title={entrada.avisoSeguridad}>
                      {entrada.etiquetaSeguridad}
                    </span>
                  </div>
                  {#if entrada.item.resumenEs || entrada.item.descriptionCorta}
                    <p class="rec-motivo">{entrada.item.resumenEs || entrada.item.descriptionCorta}</p>
                  {/if}
                  <p class="rec-aviso-seg">{entrada.avisoSeguridad}</p>
                  {#if tamano.deshabilitado}
                    <p class="rec-error" title={tamano.motivo}>{tamano.etiqueta}</p>
                  {/if}
                  {#if erroresSkills[entrada.item.id]}
                    <div class="rec-error" role="alert">
                      <span>Skill «{entrada.item.name}»: {erroresSkills[entrada.item.id]}</span>
                      <button type="button" class="control-vista" aria-label={`Cerrar error de ${entrada.item.name}`}
                        onclick={() => { erroresSkills[entrada.item.id] = ''; }}>Cerrar</button>
                    </div>
                  {/if}
                </div>
                <button
                  type="button"
                  class="control-vista rec-instalar"
                  disabled={deshabilitado || preparandoId !== null || tamano.deshabilitado}
                  title={tamano.motivo || 'Revisar los archivos antes de instalar'}
                  onclick={() => void solicitarInstalacion(entrada.item.id)}
                >
                  {preparandoId === entrada.item.id ? 'Preparando…' : 'Instalar'}
                </button>
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      {#if tipoProyecto || palabrasSkills.length > 0}
        <div class="rec-actualizar">
          <button type="button" class="control-vista" disabled={deshabilitado || buscandoSkills || preparandoId !== null}
            aria-busy={actualizando} onclick={actualizarRecomendaciones}>
            {actualizando ? 'Buscando otras…' : 'Actualizar recomendaciones'}
          </button>
          <span class="rec-meta" role="status">{avisoRecomendaciones || 'Busca otras skills. No consume cuota.'}</span>
        </div>
      {/if}

      {#if puedeOfrecerCrearSkill && !borradorSkill}
        <section class="rec-seccion rec-crear-skill" aria-label="Crear una skill para este proyecto">
          <p class="rec-motivo">
            No encontramos skills instaladas ni en la biblioteca para este tipo de proyecto.
          </p>
          <button
            type="button"
            class="control-vista"
            disabled={deshabilitado || redactandoSkill}
            onclick={() => void redactarSkill()}
          >
            {redactandoSkill ? 'Redactando skill…' : 'Crear una skill para este proyecto'}
          </button>
        </section>
      {/if}

      {#if borradorSkill}
        <section class="rec-seccion rec-editor-skill" aria-label="Revisar skill propuesta">
          <h4>Revisa y edita el SKILL.md antes de guardarlo</h4>
          <p class="rec-motivo">
            Nada se guarda hasta que pulses «Guardar skill». Quedará activada como «creada por Quimera para este proyecto».
          </p>
          <textarea
            class="rec-textarea-skill"
            rows="10"
            bind:value={borradorSkill}
            disabled={guardandoSkill}
            aria-label="Contenido de SKILL.md"
          ></textarea>
          <div class="rec-acciones-skill">
            <button
              type="button"
              class="control-vista primaria-vista"
              use:relleno
              disabled={guardandoSkill || !borradorSkill.trim()}
              onclick={() => void guardarSkillGenerada()}
            >
              {guardandoSkill ? 'Guardando…' : 'Guardar skill'}
            </button>
            <button
              type="button"
              class="control-vista"
              disabled={guardandoSkill}
              onclick={() => { borradorSkill = ''; errorAccion = ''; }}
            >Descartar</button>
          </div>
        </section>
      {/if}

      {#if avisoGuardado}
        <p class="rec-ok" role="status">{avisoGuardado}</p>
      {/if}
      {#if errorAccion}
        <p class="rec-error" role="alert">{errorAccion}</p>
      {/if}
    </div>
  </details>
{/if}

{#if propuestaActiva}
  <ModalAprobacionInstalacion
    propuesta={propuestaActiva}
    alAprobar={alAprobarInstalacion}
    alCancelar={() => (propuestaActiva = null)}
    alError={(id, mensaje) => { erroresSkills[id] = mensaje; }}
  />
{/if}

<style>
  .rec-bloque {
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--campo);
    padding: 8px 10px;
    min-width: 0;
  }
  .rec-resumen {
    cursor: default;
    font-size: var(--f-base);
    font-weight: 600;
    color: var(--txt);
  }
  .rec-contenido {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    padding-top: 10px;
    min-width: 0;
  }
  .rec-seccion {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    min-width: 0;
  }
  h4 {
    margin: 0;
    font-size: var(--f-sec);
    font-weight: 600;
    color: var(--txt2);
  }
  .rec-lista-compacta,
  .rec-lista-skills {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 6px;
    min-width: 0;
  }
  .rec-detectado {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px;
    font-size: var(--f-sec);
  }
  .rec-capa {
    font-size: var(--f-etiqueta);
    font-weight: 600;
    color: var(--txt3);
  }
  .rec-instalar {
    flex: none;
    padding-inline: 10px;
    font-size: var(--f-sec);
  }
  .rec-motivo,
  .rec-aviso-seg,
  .rec-ok,
  .rec-error {
    margin: 0;
    font-size: var(--f-etiqueta);
    line-height: 1.4;
    overflow-wrap: anywhere;
  }
  .rec-motivo { color: var(--txt2); }
  .rec-aviso-seg { color: var(--txt3); }
  .rec-ok { color: var(--ok); }
  .rec-error { color: var(--rojo); }
  .rec-meta { color: var(--txt3); font-size: var(--f-etiqueta); }
  .rec-skill-item {
    padding: 6px 8px;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--panel);
    min-width: 0;
  }
  .rec-catalogo-fila {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  .rec-skill-cuerpo {
    display: grid;
    gap: 2px;
    min-width: 0;
    flex: 1;
  }
  .rec-skill-titulo {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    font-size: var(--f-sec);
  }
  .rec-insignia {
    display: inline-block;
    padding: 1px 6px;
    border-radius: var(--r-capsula);
    font-size: var(--f-etiqueta);
    border: 1px solid var(--linea2);
    color: var(--txt2);
  }
  .rec-insignia.verificada,
  .rec-insignia.trabajando {
    border-color: var(--ok);
    color: var(--ok);
  }
  .rec-insignia.necesita {
    border-color: var(--atencion);
    color: var(--atencion);
  }
  .rec-skills-cabecera {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 10px;
  }
  .rec-filtro {
    margin-left: auto;
    width: min(180px, 100%);
    padding: 3px 8px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    border-radius: var(--r-sm);
    color: var(--txt);
    font-size: var(--f-etiqueta);
  }
  .rec-filas {
    list-style: none;
    margin: 0;
    padding: 0;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--panel);
    min-width: 0;
  }
  .rec-fila {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 2px 10px;
    padding: 5px 8px;
    min-width: 0;
  }
  .rec-fila + .rec-fila { border-top: 1px solid var(--linea); }
  .rec-fila.activa { background: color-mix(in srgb, var(--txt) 4%, transparent); }
  .rec-fila-check {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    cursor: pointer;
  }
  .rec-fila-check input { flex: none; margin: 0; }
  .rec-fila-texto {
    display: grid;
    min-width: 0;
  }
  .rec-fila-nombre {
    display: flex;
    align-items: baseline;
    gap: 6px;
    min-width: 0;
    font-size: var(--f-sec);
    white-space: nowrap;
  }
  .rec-fila-nombre strong { overflow: hidden; text-overflow: ellipsis; }
  .rec-fila-desc {
    font-size: var(--f-etiqueta);
    color: var(--txt3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .rec-fila-siempre {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: var(--f-etiqueta);
    color: var(--txt3);
    cursor: pointer;
  }
  .rec-fila-siempre input[role="switch"] {
    appearance: none;
    flex: none;
    position: relative;
    width: 24px;
    height: 14px;
    margin: 0;
    border-radius: var(--r-capsula);
    background: var(--linea2);
    cursor: pointer;
  }
  .rec-fila-siempre input[role="switch"]::after {
    content: '';
    position: absolute;
    top: 2px;
    left: 2px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--txt2);
  }
  .rec-fila-siempre input[role="switch"]:checked { background: var(--ok); }
  .rec-fila-siempre input[role="switch"]:checked::after { transform: translateX(10px); background: var(--panel); }
  .rec-fila-siempre input[role="switch"]:disabled { opacity: .5; cursor: default; }
  .rec-fila-error { grid-column: 1 / -1; display: flex; gap: 8px; align-items: center; }
  .rec-otras { min-width: 0; }
  .rec-otras-resumen {
    cursor: pointer;
    padding: 2px 0 6px;
    font-size: var(--f-sec);
    color: var(--txt2);
  }
  .rec-otras[open] > .rec-otras-resumen { padding-bottom: 6px; }
  .rec-crear-skill {
    justify-items: start;
  }
  .rec-actualizar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .rec-actualizar .control-vista { flex: none; padding-inline: 10px; font-size: var(--f-sec); }
  .rec-textarea-skill {
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
    padding: 8px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    border-radius: var(--r-sm);
    color: var(--txt);
    font: 400 0.78rem/1.45 var(--mono);
    resize: vertical;
  }
  .rec-acciones-skill {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
