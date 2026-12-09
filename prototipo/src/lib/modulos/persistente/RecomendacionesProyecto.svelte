<script lang="ts">
  import { relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { enTauri } from '$lib/util/tauri';
  import { textoAutor, type ResumenElemento } from '$lib/modulos/skills/catalogoModelo';
  import { limpiarErrorBiblioteca, servicioCatalogo } from '$lib/modulos/skills/catalogoServicio';
  import type { ElementoInstalado, PropuestaInstalacion } from '$lib/modulos/skills/instalacionModelo';
  import { servicioInstalacion } from '$lib/modulos/skills/instalacionServicio';
  import ModalAprobacionInstalacion from '$lib/modulos/skills/ModalAprobacionInstalacion.svelte';
  import type { CambioSkillLocal, SkillDetectada } from '$lib/modulos/skills/skillsLocalesModelo';
  import {
    detectarContextoProyecto,
    redactarSkillProyecto,
    type AgentePlan,
    type CapaStack,
    type CapaStackNombre,
    type TecnologiaDetectada,
    type TipoProyecto,
  } from '$lib/servicios/vistaFases';
  import {
    detectarConflictosStack,
    editarTecnologiaStack,
    etiquetaCapaStack,
    quitarCapaStack,
    recomendarSkillsInstaladas,
    seleccionarSkillsCatalogo,
    stackParaEnvio,
    tituloRecomendaciones,
  } from './recomendacionesProyectoModelo';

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
  let buscandoSkills = $state(false);
  let errorAccion = $state('');
  let avisoGuardado = $state('');

  let preparandoId = $state<string | null>(null);
  let propuestaActiva = $state<PropuestaInstalacion | null>(null);

  let redactandoSkill = $state(false);
  let guardandoSkill = $state(false);
  let borradorSkill = $state('');
  let skillGuardadaNombre = $state('');

  const stackConConflictos = $derived(detectarConflictosStack(stack, stackDetectado));
  const skillsInstaladas = $derived(
    recomendarSkillsInstaladas({
      detectadas,
      instaladas,
      bloqueadasNombres,
      tipoProyecto,
      palabrasSkills,
    }),
  );
  const nombresExcluidos = $derived(
    new Set([
      ...skillsInstaladas.map(s => s.name.toLowerCase()),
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
      stack.length > 0 ||
      stackDetectado.length > 0 ||
      palabrasSkills.length > 0,
    ),
  );
  const puedeOfrecerCrearSkill = $derived(
    !buscandoSkills &&
      skillsInstaladas.length === 0 &&
      skillsCatalogo.length === 0 &&
      !skillGuardadaNombre &&
      Boolean(tipoProyecto || palabrasSkills.length > 0),
  );

  export function cambiosSkillsLocalesParaActivar(): CambioSkillLocal[] {
    const marcadas = new Set(skillsMarcadas.map(n => n.toLowerCase()));
    return detectadas
      .filter(s => !s.conflicto && marcadas.has(s.name.toLowerCase()))
      .map(s => ({ name: s.name, sha256Total: s.sha256Total }));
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
    if (!enTauri() || (!tipo && palabras.length === 0)) {
      detectadas = [];
      instaladas = [];
      candidatosCatalogo = [];
      buscandoSkills = false;
      return;
    }

    let cancelado = false;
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

    const cargaInstaladas = proy
      ? instSrv
          .listarInstalados(proy, { tipo: 'skills' })
          .then(res => {
            if (!cancelado) instaladas = res.elementos;
          })
          .catch(() => {
            if (!cancelado) instaladas = [];
          })
      : Promise.resolve().then(() => {
          if (!cancelado) instaladas = [];
        });

    const terminos = palabras.slice(0, 6);
    const cargaCatalogo = terminos.length
      ? Promise.allSettled(
          terminos.map(texto =>
            catSrv.consultarCatalogo({ tipo: 'skills', texto, limite: 5, mostrarBloqueadas: false }),
          ),
        ).then(resultados => {
          if (cancelado) return;
          const acumulados: ResumenElemento[] = [];
          for (const r of resultados) {
            if (r.status === 'fulfilled') acumulados.push(...r.value.items);
          }
          candidatosCatalogo = acumulados;
        })
      : Promise.resolve().then(() => {
          if (!cancelado) candidatosCatalogo = [];
        });

    Promise.allSettled([cargaLocales, cargaInstaladas, cargaCatalogo]).finally(() => {
      if (!cancelado) buscandoSkills = false;
    });

    return () => {
      cancelado = true;
    };
  });

  function actualizarCapa(capa: CapaStackNombre, valor: string) {
    stack = editarTecnologiaStack(stack, capa, valor);
  }

  function quitarCapa(capa: CapaStackNombre) {
    stack = quitarCapaStack(stack, capa);
  }

  async function alternarSkillLocal(name: string, sha256Total: string, marcada: boolean) {
    errorAccion = '';
    const siguiente = marcada
      ? [...new Set([...skillsMarcadas, name])]
      : skillsMarcadas.filter(n => n.toLowerCase() !== name.toLowerCase());
    skillsMarcadas = siguiente;

    const proy = proyectoPlan?.trim();
    if (!proy || !enTauri()) return;
    try {
      await servicioInstalacion().consultarSkillsLocales(proy, repo.trim() || null, [
        { name, sha256Total: marcada ? sha256Total : null },
      ]);
    } catch (e) {
      errorAccion = limpiarErrorBiblioteca(e, 'No se pudo actualizar la skill en este proyecto.');
    }
  }

  async function solicitarInstalacion(id: string) {
    if (preparandoId || deshabilitado) return;
    errorAccion = '';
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
      errorAccion = limpiarErrorBiblioteca(e, 'No se pudo preparar la instalación de la skill.');
    } finally {
      preparandoId = null;
    }
  }

  function alAprobarInstalacion(instalado: ElementoInstalado) {
    propuestaActiva = null;
    instaladas = [...instaladas.filter(i => i.id !== instalado.id), instalado];
    avisoGuardado = `Skill «${instalado.name}» instalada en este proyecto.`;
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
      errorAccion = e instanceof Error ? e.message : String(e);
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

      {#if stackConConflictos.length > 0}
        <section class="rec-seccion" aria-label="Stack recomendado">
          <h4>Stack recomendado</h4>
          <ul class="rec-lista-stack">
            {#each stackConConflictos as item (item.capa)}
              <li class="rec-stack-fila" class:conflicto={item.conflicto}>
                <div class="rec-stack-top">
                  <label class="rec-stack-campo">
                    <span class="rec-capa">{etiquetaCapaStack(item.capa)}</span>
                    <input
                      type="text"
                      value={item.tecnologia}
                      maxlength="80"
                      disabled={deshabilitado || redactandoSkill}
                      oninput={(e) => actualizarCapa(item.capa, e.currentTarget.value)}
                    />
                  </label>
                  <button
                    type="button"
                    class="control-vista rec-quitar"
                    disabled={deshabilitado || redactandoSkill}
                    onclick={() => quitarCapa(item.capa)}
                  >Quitar</button>
                </div>
                {#if item.motivo}
                  <p class="rec-motivo">{item.motivo}</p>
                {/if}
                {#if item.conflicto && item.detectado}
                  <p class="rec-conflicto" role="status">
                    Conflicto con lo que ya usa el proyecto ({item.detectado}).
                  </p>
                {/if}
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      {#if skillsInstaladas.length > 0}
        <section class="rec-seccion" aria-label="Skills instaladas recomendadas">
          <h4>Skills instaladas</h4>
          <ul class="rec-lista-skills">
            {#each skillsInstaladas as skill (skill.name)}
              {@const activa = skill.origen === 'proyecto' || skillsMarcadas.some(n => n.toLowerCase() === skill.name.toLowerCase())}
              <li class="rec-skill-item">
                <label class="rec-skill-check">
                  <input
                    type="checkbox"
                    checked={activa}
                    disabled={deshabilitado || skill.origen === 'proyecto' || skill.conflicto}
                    onchange={(e) => void alternarSkillLocal(skill.name, skill.sha256Total, e.currentTarget.checked)}
                  />
                  <span class="rec-skill-cuerpo">
                    <span class="rec-skill-titulo">
                      <strong>{skill.name}</strong>
                      <small class="rec-meta">{skill.etiquetaOrigen}</small>
                    </span>
                    {#if skill.description}
                      <span class="rec-motivo">{skill.description}</span>
                    {/if}
                  </span>
                </label>
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      {#if skillsCatalogo.length > 0}
        <section class="rec-seccion" aria-label="Skills recomendadas de la biblioteca">
          <h4>De la biblioteca de Quimera</h4>
          <ul class="rec-lista-skills">
            {#each skillsCatalogo as entrada (entrada.item.id)}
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
                </div>
                <button
                  type="button"
                  class="control-vista rec-instalar"
                  disabled={deshabilitado || preparandoId !== null}
                  onclick={() => void solicitarInstalacion(entrada.item.id)}
                >
                  {preparandoId === entrada.item.id ? 'Preparando…' : 'Instalar'}
                </button>
              </li>
            {/each}
          </ul>
        </section>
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
  .rec-lista-stack,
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
  .rec-stack-fila {
    display: grid;
    gap: 4px;
    padding: 6px 8px;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--panel);
    min-width: 0;
  }
  .rec-stack-fila.conflicto {
    border-color: var(--ambar, var(--rojo));
  }
  .rec-stack-top {
    display: flex;
    align-items: flex-end;
    gap: 6px;
    min-width: 0;
  }
  .rec-stack-campo {
    flex: 1;
    display: grid;
    gap: 3px;
    min-width: 0;
  }
  .rec-stack-campo input {
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
    padding: 5px 8px;
    background: var(--campo);
    border: 1px solid var(--linea2);
    border-radius: var(--r-sm);
    color: var(--txt);
    font: inherit;
    font-size: var(--f-sec);
  }
  .rec-capa {
    font-size: var(--f-etiqueta);
    font-weight: 600;
    color: var(--txt3);
  }
  .rec-quitar,
  .rec-instalar {
    flex: none;
    padding-inline: 10px;
    font-size: var(--f-sec);
  }
  .rec-motivo,
  .rec-aviso-seg,
  .rec-conflicto,
  .rec-ok,
  .rec-error {
    margin: 0;
    font-size: var(--f-etiqueta);
    line-height: 1.4;
    overflow-wrap: anywhere;
  }
  .rec-motivo { color: var(--txt2); }
  .rec-aviso-seg { color: var(--txt3); }
  .rec-conflicto { color: var(--ambar, var(--rojo)); font-weight: 600; }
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
  .rec-skill-check {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    min-width: 0;
  }
  .rec-skill-check input[type="checkbox"] {
    flex: none;
    margin-top: 2px;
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
    border-color: var(--ambar, var(--rojo));
    color: var(--ambar, var(--rojo));
  }
  .rec-crear-skill {
    justify-items: start;
  }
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
