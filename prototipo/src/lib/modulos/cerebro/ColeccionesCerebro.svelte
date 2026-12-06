<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from 'svelte';
  import { validarShaGit, type CasoMemoria } from '$lib/servicios/objetivos';
  import { leerCasosVerificados, resolverBaseCasos } from './casosVerificados';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones, relleno } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { activar, borrar, cancelarPregunta, cargar, preguntas, responder } from './servicio';
  import { caducidad, etiquetas, filtrar, tipos, type Memoria, type Nota } from './modelo';
  import { errorRespuesta, type Pregunta } from './preguntas';
  import { coincideConsulta, filaActual } from './cerebroVistaModelo';

  type Coleccion = 'Memoria' | 'Casos' | 'Preguntas';
  type Consulta<T> = { datos: T | null; hora: number; carga: boolean; error: string };
  type Fila = { id: string; titulo: string; meta: string } & (
    { clase: 'nota'; nota: Nota } | { clase: 'pregunta'; pregunta: Pregunta } | { clase: 'caso'; caso: CasoMemoria }
  );
  let { repo, proyecto, base = '', leerHead = false, activa, busqueda, controles, limpiarBusqueda }: {
    repo: string; proyecto: string; base?: string; leerHead?: boolean; activa: Coleccion; busqueda: string; controles?: Snippet; limpiarBusqueda?: () => void;
  } = $props();
  let memoria = $state<Consulta<Memoria>>({ datos: null, hora: 0, carga: false, error: '' });
  let pendientes = $state<Consulta<Pregunta[]>>({ datos: null, hora: 0, carga: false, error: '' });
  let casos = $state<Consulta<CasoMemoria[]>>({ datos: null, hora: 0, carga: false, error: '' });
  let entradaCommit = $state<HTMLInputElement>();
  let commitConsultado = $state('');
  let sha = $state(untrack(() => base));
  let seleccion = $state<Partial<Record<Coleccion, string>>>({});
  let conPuntero = $state(false), tipo = $state('');
  let confirmar = $state(''), respuestas = $state<Record<string, string>>({}), aviso = $state('');
  let montada = true;
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'short', timeStyle: 'short' });
  const notasVigentes = $derived(memoria.datos ? filtrar(memoria.datos.notas, '', '') : null);
  const consulta = $derived(activa === 'Memoria' ? memoria : activa === 'Preguntas' ? pendientes : casos);
  const puedeConsultarCasos = $derived(validarShaGit(sha.trim()) || (!sha.trim() && leerHead));
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
  const filas = $derived.by((): Fila[] => {
    switch (activa) {
      case 'Memoria':
        return (notasVigentes ?? []).filter(n => (!tipo || n.tipo === tipo) && coincideConsulta(busqueda, n.texto, n.tarea, etiquetas[n.tipo] ?? n.tipo, ...n.archivos))
          .map(nota => ({ id: nota.id, titulo: nota.texto, meta: etiquetas[nota.tipo] ?? nota.tipo, clase: 'nota' as const, nota }));
      case 'Preguntas':
        return (pendientes.datos ?? []).filter(p => coincideConsulta(busqueda, p.titulo, p.tarea, p.pregunta, p.mision))
          .map(pregunta => ({ id: pregunta.mision, titulo: pregunta.titulo, meta: pregunta.tarea, clase: 'pregunta' as const, pregunta }));
      case 'Casos':
        return (casos.datos ?? []).map((caso, i) => ({ id: `${caso.mision}:${i}`, titulo: caso.objetivo, meta: caso.mision, clase: 'caso' as const, caso }))
          .filter(({ caso }) => coincideConsulta(busqueda, caso.objetivo, caso.criterio, caso.mision, String(caso.tarea ?? '')));
      default: return [];
    }
  });
  const fila = $derived(filaActual(filas, activa ? seleccion[activa] : undefined));

  async function actualizar<T>(consulta: Consulta<T>, operacion: () => Promise<T>) {
    if (consulta.carga) return false;
    consulta.carga = true; consulta.error = '';
    try {
      const datos = await operacion();
      if (!montada) return false;
      consulta.datos = datos;
      consulta.hora = Date.now();
      return true;
    } catch (e) {
      if (montada) consulta.error = String(e);
      return false;
    } finally { if (montada) consulta.carga = false; }
  }
  onMount(() => {
    if (activa === 'Memoria') void actualizar(memoria, () => cargar(repo));
    if (activa === 'Preguntas') void actualizar(pendientes, () => preguntas(repo));
    if (activa === 'Casos' && (base || leerHead)) void consultarCasos();
    return () => { montada = false; };
  });
  async function consultarCasos(e?: SubmitEvent) {
    e?.preventDefault();
    if (!puedeConsultarCasos || !proyecto || casos.carga) return;
    const escrito = sha.trim();
    await actualizar(casos, async () => {
      const commit = await resolverBaseCasos(repo, escrito);
      if (!montada) return [];
      if (sha.trim() === escrito) sha = commit;
      const registros = await leerCasosVerificados(proyecto, commit);
      if (montada) commitConsultado = commit;
      return registros;
    });
  }
  async function resolver(p: Pregunta, cancelar = false) {
    const texto = respuestas[p.mision] ?? '';
    if (!cancelar && errorRespuesta(texto)) return;
    aviso = '';
    await actualizar(pendientes, async () => {
      if (cancelar) await cancelarPregunta(repo, p);
      else await responder(repo, p, texto);
      if (montada) {
        delete respuestas[p.mision];
        pendientes.datos = pendientes.datos?.filter(pendiente => pendiente.mision !== p.mision) ?? [];
        confirmar = '';
        aviso = cancelar ? 'Tarea cancelada. Se conserva su historial.' : 'Respuesta guardada. La tarea continuará cuando el trabajador pueda despacharla.';
      }
      return preguntas(repo);
    });
  }
  function seleccionar(id: string, puntero: boolean) {
    if (!activa) return;
    conPuntero = puntero; seleccion[activa] = id; confirmar = '';
    if (puntero) void tick().then(() => conPuntero = false);
  }
</script>

{#if activa === 'Casos'}
  <PaginaHerramienta titulo="Consultar casos por commit" descripcion="Busca los casos verificados que corresponden a un commit." {controles} ocupado={casos.carga}>
    {#snippet principal()}
      <button class="b primaria-vista" use:relleno form="casos-por-commit" type="submit" disabled={casos.carga || !puedeConsultarCasos}>
        {casos.carga ? 'Consultando…' : 'Consultar casos'}
      </button>
    {/snippet}
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Commit consultado" valor={commitConsultado ? commitConsultado.slice(0, 12) : undefined} detalle={commitConsultado || undefined} />
      <TarjetaMetrica etiqueta="Casos verificados" valor={casos.datos?.length} />
      <TarjetaMetrica etiqueta="Coincidencias" valor={casos.datos && filas.length} />
      <TarjetaMetrica etiqueta="Última lectura" valor={casos.hora ? fecha.format(casos.hora) : undefined} />
    {/snippet}
    <Tarjeta titulo="Commit base">
      <form id="casos-por-commit" onsubmit={consultarCasos}>
        <label>SHA de Git <input type="text" class="control-vista sha" bind:this={entradaCommit} bind:value={sha}
          maxlength="40" spellcheck="false" placeholder={leerHead ? 'HEAD del repositorio' : 'Ingresa el SHA completo'} disabled={casos.carga} /></label>
      </form>
    </Tarjeta>
    {#if casos.error}
      <Tarjeta>
        <EstadoVacio tipo="error" titulo={casos.hora ? 'Casos sin actualizar' : 'No se pudieron consultar los casos'} detalle={casos.error}>
          <button class="b control-vista" onclick={() => puedeConsultarCasos ? consultarCasos() : entradaCommit?.focus()}>Reintentar</button>
        </EstadoVacio>
      </Tarjeta>
    {/if}
    {#if fila?.clase === 'caso'}
      <div class="columnas-casos">
        <Tarjeta titulo="Casos verificados">
          {@render registros()}
        </Tarjeta>
        <Tarjeta titulo="Detalle del caso">
          {#key fila.id}
            <div class="ficha" in:alternarMovimiento={fundido}>
              <h3>{fila.caso.objetivo}</h3>
              <p class="texto">{fila.caso.criterio}</p>
              {#if typeof fila.caso.tarea === 'string'}<p class="ayuda">Tarea · {fila.caso.tarea}</p>{/if}
              <p class="ayuda">Misión · <code>{fila.caso.mision}</code></p>
            </div>
          {/key}
        </Tarjeta>
      </div>
    {:else if !casos.error}
      <Tarjeta titulo="Casos verificados">
        {#if casos.carga}
          <EstadoVacio tipo="cargando" titulo="Consultando casos…" />
        {:else if casos.datos?.length && busqueda.trim()}
          <EstadoVacio icono="buscar" titulo="El filtro no encontró casos">
            {#if limpiarBusqueda}<button class="b control-vista" onclick={limpiarBusqueda}>Limpiar búsqueda</button>{/if}
          </EstadoVacio>
        {:else}
          <EstadoVacio icono="libro" titulo={casos.datos ? 'El motor no registró casos para este commit' : 'Indica un commit para consultar sus casos'}>
            <button class="b control-vista" onclick={() => puedeConsultarCasos ? consultarCasos() : entradaCommit?.focus()}>
              {puedeConsultarCasos ? 'Consultar casos' : 'Ingresar commit'}
            </button>
          </EstadoVacio>
        {/if}
      </Tarjeta>
    {/if}
    <ComoFunciona>
      <p>La consulta usa el identificador del proyecto y un SHA completo de Git. Si está disponible la carpeta local y no hay un commit base registrado, dejar el campo vacío consulta HEAD.</p>
    </ComoFunciona>
  </PaginaHerramienta>
{:else}
  <div class="coleccion" aria-busy={consulta.carga}>
    <div class="barra-coleccion">
      {#if activa === 'Memoria'}
        <label>Tipo <select class="control-vista" bind:value={tipo} onchange={() => conPuntero = false}>
          <option value="">Todos</option>{#each tipos as t}<option value={t}>{etiquetas[t]}</option>{/each}
        </select></label>
        {#if memoria.datos}
          <span class="pildora-vista">{memoria.datos.activo ? 'Memoria activa' : 'Memoria desactivada'}</span>
          <button class="control-vista" disabled={memoria.carga} onclick={() => actualizar(memoria, () => activar(repo, !memoria.datos?.activo))}>
            {memoria.datos.activo ? 'Desactivar memoria' : 'Activar memoria'}
          </button>
        {/if}
        <button class="control-vista" aria-label="Actualizar notas" disabled={memoria.carga} onclick={() => actualizar(memoria, () => cargar(repo))}>
          {memoria.carga ? 'Cargando…' : 'Actualizar'}
        </button>
      {:else if activa === 'Preguntas'}
        <button class="control-vista" aria-label="Actualizar preguntas" disabled={pendientes.carga} onclick={() => actualizar(pendientes, () => preguntas(repo))}>
          {pendientes.carga ? 'Cargando…' : 'Actualizar'}
        </button>
      {/if}
    </div>
    {#if consulta.error}
      <div class="aviso">
        <EstadoVacio tipo="error" titulo={consulta.hora ? 'Datos sin actualizar' : 'No se pudo cargar la colección'} detalle={consulta.error}>
          <button class="control-vista" onclick={() => {
            if (activa === 'Memoria') return actualizar(memoria, () => cargar(repo));
            return actualizar(pendientes, () => preguntas(repo));
          }}>Reintentar</button>
        </EstadoVacio>
      </div>
    {/if}
    <div class="division-escritorio con-categorias">
      <aside class="lateral-escritorio" aria-label="Registros de la colección">
        <h3 class="titulo-lista-escritorio">
          {activa === 'Memoria' ? 'Notas' : 'Preguntas'}
          {#if consulta.datos} · {filas.length}{/if}
        </h3>
        {#if consulta.carga && !consulta.hora}<CargaEscritorio mensaje="Cargando registros…" />{/if}
        {@render registros()}
      </aside>
      <div class="inspector-escritorio">
        {#if aviso && activa === 'Preguntas'}<p role="status">{aviso}</p>{/if}
        {#if fila}
          {#key fila.id}
            <div class="ficha" in:alternarMovimiento={fundido}>
              {#if fila.clase === 'nota'}
                {@const nota = fila.nota}
                <h3>{fila.meta}</h3>
                <p class="texto">{nota.texto}</p>
                {#if nota.tarea}<p class="ayuda">Tarea · {nota.tarea}</p>{/if}
                {#if nota.caduca}<p class="ayuda">Lección automática · Caduca el {caducidad(nota.caduca)}</p>{/if}
                {#if nota.archivos.length}<h4>Archivos relacionados</h4><ul>{#each nota.archivos as archivo}<li><code>{archivo}</code></li>{/each}</ul>{/if}
                {#if confirmar === nota.id}
                  <p>{nota.caduca ? '¿Olvidar esta lección?' : '¿Borrar esta nota?'}</p>
                  <div class="acciones">
                    <button class="control-vista" disabled={memoria.carga} onclick={async () => {
                      if (await actualizar(memoria, () => borrar(repo, nota.id))) confirmar = '';
                    }}>{nota.caduca ? 'Sí, olvidar' : 'Sí, borrar'}</button>
                    <button class="control-vista" onclick={() => confirmar = ''}>Volver</button>
                  </div>
                {:else}
                  <button class="control-vista" disabled={memoria.carga} onclick={() => confirmar = nota.id}>{nota.caduca ? 'Olvidar lección' : 'Borrar nota'}</button>
                {/if}
              {:else if fila.clase === 'pregunta'}
                {@const p = fila.pregunta}
                <h3>{p.titulo}</h3>
                <p class="ayuda">Tarea · {p.tarea}</p>
                <p class="texto">{p.pregunta}</p>
                <form class="ficha" onsubmit={e => { e.preventDefault(); void resolver(p); }}>
                  <label>Tu respuesta <textarea rows="3" disabled={pendientes.carga} bind:value={respuestas[p.mision]} maxlength="900" required></textarea></label>
                  <p class="ayuda">Hasta 900 caracteres. Evita incluir claves o contraseñas.</p>
                  <div class="acciones">
                    <button class="control-vista primaria-vista" type="submit" use:relleno disabled={pendientes.carga || !!errorRespuesta(respuestas[p.mision] ?? '')}><EtiquetaRodante>Responder y continuar</EtiquetaRodante></button>
                    {#if confirmar === p.mision}
                      <span>¿Cancelar la tarea?</span>
                      <button class="control-vista" type="button" disabled={pendientes.carga} onclick={() => resolver(p, true)}>Sí, cancelar tarea</button>
                      <button class="control-vista" type="button" onclick={() => confirmar = ''}>Volver</button>
                    {:else}
                      <button class="control-vista" type="button" disabled={pendientes.carga} onclick={() => confirmar = p.mision}>Cancelar tarea</button>
                    {/if}
                  </div>
                </form>
              {/if}
            </div>
          {/key}
        {:else if !consulta.carga && !consulta.error}
          {#if consulta.datos && (busqueda.trim() || (activa === 'Memoria' && tipo))}
            <EstadoVacio icono="buscar" titulo="No hay coincidencias" detalle="Prueba con otro texto o tipo de nota." />
          {:else if activa === 'Memoria'}
            <EstadoVacio icono="libro" titulo="Sin notas guardadas" detalle="Las notas y lecciones aparecen cuando los agentes las dejan en su copia de trabajo." />
          {:else if activa === 'Preguntas'}
            <EstadoVacio icono="check" titulo="Sin preguntas pendientes" detalle="Las preguntas aparecen cuando un agente necesita tu respuesta para continuar." />
          {/if}
        {/if}
      </div>
    </div>
  </div>
{/if}

{#snippet registros()}
        <nav aria-label="Registros disponibles" use:navegarFilas>
          {#each filas as registro (registro.id)}
            {@const identificador = registro.clase === 'caso' ? registro.caso.mision : registro.id}
            <button class="fila-escritorio registro" data-fila aria-current={fila?.id === registro.id ? 'true' : undefined}
              onclick={e => seleccionar(registro.id, e.detail > 0)}>
              <span class="titulo-registro"><strong title={registro.titulo}>{registro.titulo}</strong>
                <code title={identificador}>{identificador.slice(0, 8)}</code></span>
              {#if registro.clase !== 'caso'}<small title={registro.meta}>{registro.meta}</small>{/if}
            </button>
          {/each}
        </nav>
{/snippet}

<style>
  .columnas-casos { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,18rem),1fr)); gap:14px; }
  .sha { max-width:33rem; font-family:var(--mono); }
  .titulo-registro { display:flex; min-width:0; justify-content:space-between; gap:6px; }
  .coleccion { display:flex; flex-direction:column; flex:1; min-height:0; min-width:0; }
  .barra-coleccion { display:flex; flex-wrap:wrap; align-items:center; gap:6px 10px; }
  .barra-coleccion { padding:6px var(--espacio-inspector); }
  .barra-coleccion label { display:flex; align-items:center; flex-wrap:wrap; gap:6px; }
  .aviso { padding:8px; }
  .registro,.ficha { display:grid; gap:5px; justify-items:start; }
  .registro :is(strong,small) { max-width:100%; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .registro { min-width:0; }
  .ficha { gap:8px; }
  .ficha label,.ficha textarea,.ficha form { width:100%; }
  .ficha textarea { display:block; padding:6px; margin-top:4px; border:1px solid var(--linea2); border-radius:var(--r-sm); background:var(--campo); color:var(--txt); font:inherit; resize:vertical; }
  .ficha li,.texto { overflow-wrap:anywhere; white-space:pre-wrap; }
  .lateral-escritorio { padding-block-end:8px; }
  @container aplicacion (max-width:540px) {
    .coleccion .division-escritorio { grid-template-columns:minmax(0,1fr); grid-template-rows:auto minmax(0,1fr); }
    .coleccion .lateral-escritorio { max-height:9rem; padding-block-end:4px; border-bottom:1px solid var(--linea); }
  }
</style>
