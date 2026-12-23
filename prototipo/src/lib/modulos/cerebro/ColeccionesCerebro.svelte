<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from 'svelte';
  import { validarShaGit, type CasoMemoria } from '$lib/servicios/objetivos';
  import { leerCasosVerificados, resolverBaseCasos } from './casosVerificados';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import { contarTareasConPreguntas, resumirMemoria } from '$lib/ui/pagina/metricasHerramientasModelo';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones } from '$lib/ui/movimiento';
  import { activar, borrar, cancelarPregunta, cargar, preguntas, responder } from './servicio';
  import { caducidad, etiquetas, filtrar, tipos, type Memoria, type Nota } from './modelo';
  import { errorRespuesta, type Pregunta } from './preguntas';
  import { coincideConsulta, filaActual } from './cerebroVistaModelo';

  type Coleccion = 'Memoria' | 'Casos' | 'Preguntas';
  type Consulta<T> = { datos: T | null; hora: number; carga: boolean; error: string };
  type Fila = { id: string; titulo: string; meta: string } & (
    { clase: 'nota'; nota: Nota } | { clase: 'pregunta'; pregunta: Pregunta } | { clase: 'caso'; caso: CasoMemoria }
  );
  let { repo, proyecto, nombreProyecto = '', base = '', leerHead = false, activa, busqueda, controles, limpiarBusqueda }: {
    repo: string; proyecto: string; nombreProyecto?: string; base?: string; leerHead?: boolean; activa: Coleccion; busqueda: string; controles?: Snippet; limpiarBusqueda?: () => void;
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
  let avanzadoAbierto = $state(false);
  let montada = true;
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'short', timeStyle: 'short' });
  const notasVigentes = $derived(memoria.datos ? filtrar(memoria.datos.notas, '', '') : null);
  const resumenMemoria = $derived(notasVigentes && resumirMemoria(notasVigentes));
  const consulta = $derived(activa === 'Memoria' ? memoria : activa === 'Preguntas' ? pendientes : casos);
  const puedeConsultarCasos = $derived(validarShaGit(sha.trim()) || (!sha.trim() && leerHead));
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
  const origenTexto = $derived(nombreProyecto || proyecto);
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
  const otrasPreguntas = $derived(activa === 'Preguntas' ? filas.filter(r => r.id !== fila?.id) : []);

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
        aviso = cancelar ? 'Tarea cancelada. Se conserva su historial.' : 'Respuesta guardada. La tarea va a continuar cuando el agente pueda tomarla.';
      }
      return preguntas(repo);
    });
  }
  function alternarMemoria() {
    return actualizar(memoria, () => activar(repo, !memoria.datos?.activo));
  }
  async function confirmarBorrado(nota: Nota) {
    if (await actualizar(memoria, () => borrar(repo, nota.id))) confirmar = '';
  }

  export function recargar() {
    return activa === 'Memoria' ? actualizar(memoria, () => cargar(repo)) : actualizar(pendientes, () => preguntas(repo));
  }
  function seleccionar(id: string, puntero: boolean) {
    if (!activa) return;
    conPuntero = puntero; seleccion[activa] = id; confirmar = '';
    if (puntero) void tick().then(() => conPuntero = false);
  }
</script>

{#snippet resumenCallado()}
  {#if activa === 'Memoria' && resumenMemoria}
    <p class="resumen-callado">
      {resumenMemoria.notas} {resumenMemoria.notas === 1 ? 'nota' : 'notas'} · {resumenMemoria.lecciones} {resumenMemoria.lecciones === 1 ? 'lección' : 'lecciones'} · {resumenMemoria.archivos} {resumenMemoria.archivos === 1 ? 'archivo relacionado' : 'archivos relacionados'}{consulta.hora ? ` · Actualizado ${fecha.format(consulta.hora)}` : ''}
    </p>
  {:else if activa === 'Preguntas' && pendientes.datos}
    <p class="resumen-callado">
      {pendientes.datos.length} {pendientes.datos.length === 1 ? 'abierta' : 'abiertas'} · {contarTareasConPreguntas(pendientes.datos)} {contarTareasConPreguntas(pendientes.datos) === 1 ? 'tarea esperando' : 'tareas esperando'}{busqueda.trim() ? ` · ${filas.length} ${filas.length === 1 ? 'coincidencia' : 'coincidencias'}` : ''}
    </p>
  {:else if activa === 'Casos' && casos.datos}
    <p class="resumen-callado">
      {casos.datos.length} {casos.datos.length === 1 ? 'caso verificado' : 'casos verificados'}{busqueda.trim() ? ` · ${filas.length} ${filas.length === 1 ? 'coincidencia' : 'coincidencias'}` : ''}{consulta.hora ? ` · ${fecha.format(consulta.hora)}` : ''}
    </p>
  {/if}
{/snippet}

{#snippet focoMemoria()}
  <FocoPagina tamano="compacto" contexto={origenTexto} titulo="Lo que Quimera recuerda"
    detalle={memoria.datos ? (memoria.datos.activo ? 'Los agentes pueden guardar notas y consultar la memoria de este proyecto.' : 'La memoria está en pausa para este proyecto.') : undefined}>
    {#snippet acciones()}
      {#if memoria.datos}
        <BotonPagina tamano="fila" variante={memoria.datos.activo ? 'suave' : 'lleno'} disabled={memoria.carga} onclick={alternarMemoria}>
          {memoria.datos.activo ? 'Pausar memoria' : 'Activar memoria'}
        </BotonPagina>
      {/if}
      <label class="filtro-inline">
        <span class="solo-lectores">Tipo de nota</span>
        <select aria-label="Tipo de nota" bind:value={tipo} onchange={() => conPuntero = false}>
          <option value="">Todos los tipos</option>
          {#each tipos as t}<option value={t}>{etiquetas[t]}</option>{/each}
        </select>
      </label>
    {/snippet}
  </FocoPagina>
{/snippet}

{#snippet focoPregunta()}
  {#if fila?.clase === 'pregunta'}
    {@const p = fila.pregunta}
    <section class="foco-pregunta" aria-label={p.titulo} in:alternarMovimiento={fundido}>
      <p class="contexto-foco">{origenTexto}{p.tarea ? ` · ${p.tarea}` : ''}</p>
      <h1 class="titulo-pregunta" tabindex="-1">{p.titulo}</h1>
      <p class="cuerpo-pregunta">{p.pregunta}</p>
      <form class="form-respuesta" onsubmit={e => { e.preventDefault(); void resolver(p); }}>
        <label class="campo-respuesta">
          <span>Tu respuesta</span>
          <textarea rows="3" disabled={pendientes.carga} bind:value={respuestas[p.mision]} maxlength="900"
            placeholder="Escribí lo que necesita saber el agente…" required></textarea>
        </label>
        <p class="nota-callada">Hasta 900 caracteres. Evitá incluir claves o contraseñas.</p>
        <div class="acciones-pregunta">
          <BotonPagina type="submit" variante="lleno" disabled={pendientes.carga || !!errorRespuesta(respuestas[p.mision] ?? '')}
            ocupado={pendientes.carga} textoOcupado="Guardando…">Responder y continuar</BotonPagina>
          {#if confirmar === p.mision}
            <span class="confirmacion-texto">¿Cancelar la tarea?</span>
            <BotonPagina tamano="fila" variante="suave" disabled={pendientes.carga} onclick={() => resolver(p, true)}>Sí, cancelar tarea</BotonPagina>
            <BotonPagina tamano="fila" variante="discreto" onclick={() => confirmar = ''}>Volver</BotonPagina>
          {:else}
            <BotonPagina variante="suave" disabled={pendientes.carga} onclick={() => confirmar = p.mision}>Cancelar tarea</BotonPagina>
          {/if}
        </div>
      </form>
    </section>
  {:else if pendientes.datos && !pendientes.carga && !consulta.error && !busqueda.trim()}
    <FocoPagina tamano="compacto" titulo="Sin preguntas pendientes" detalle="Cuando un agente necesite una decisión tuya, va a aparecer acá." />
  {/if}
{/snippet}

{#snippet focoCasos()}
  <FocoPagina tamano="compacto" contexto={origenTexto} titulo="Casos verificados"
    detalle="Consultá los casos verificados que se guardaron en este proyecto.">
    {#snippet acciones()}
      {#if controles}{@render controles()}{/if}
      <BotonPagina tamano="fila" variante="lleno" form="casos-por-commit" type="submit"
        disabled={casos.carga || !puedeConsultarCasos} ocupado={casos.carga} textoOcupado="Consultando…">Consultar casos</BotonPagina>
    {/snippet}
  </FocoPagina>
{/snippet}

{#if activa === 'Casos'}
  <PaginaQuimera etiqueta="Casos verificados" foco={focoCasos}>
    {@render resumenCallado()}
    {#if casos.error}
      <div role="alert">
        <VacioPagina frase={`${casos.hora ? 'Casos sin actualizar' : 'No se pudieron consultar los casos'} · ${casos.error}`}>
          {#snippet accion()}
            <BotonPagina tamano="fila" variante="suave" onclick={() => puedeConsultarCasos ? consultarCasos() : (avanzadoAbierto = true, tick().then(() => entradaCommit?.focus()))}>Reintentar</BotonPagina>
          {/snippet}
        </VacioPagina>
      </div>
    {/if}
    {#if fila?.clase === 'caso'}
      <SeccionPagina titulo="Resultados" cuenta={filas.length}>
        <nav aria-label="Registros disponibles" use:navegarFilas>
          {#each filas as registro (registro.id)}
            {#if registro.clase === 'caso'}
              <div class="fila-envuelta" class:activa={fila.id === registro.id}>
                <FilaPagina nombre={registro.caso.objetivo}
                  estado={typeof registro.caso.tarea === 'string' ? `${origenTexto} · ${registro.caso.tarea}` : origenTexto}
                  tono="listo" onclick={e => seleccionar(registro.id, e.detail > 0)} />
              </div>
            {/if}
          {/each}
        </nav>
      </SeccionPagina>
      <section class="detalle-abierto" aria-label="Detalle del caso" in:alternarMovimiento={fundido}>
        <h3>{fila.caso.objetivo}</h3>
        <p class="texto-detalle">{fila.caso.criterio}</p>
        {#if typeof fila.caso.tarea === 'string'}<p class="nota-callada">Tarea · {fila.caso.tarea}</p>{/if}
      </section>
    {:else if !casos.error}
      {#if casos.carga}
        <CargaEscritorio mensaje="Consultando casos…" />
      {:else if casos.datos?.length && busqueda.trim()}
        <VacioPagina frase="El filtro no encontró casos">
          {#snippet accion()}{#if limpiarBusqueda}<BotonPagina tamano="fila" variante="suave" onclick={limpiarBusqueda}>Limpiar búsqueda</BotonPagina>{/if}{/snippet}
        </VacioPagina>
      {:else}
        <VacioPagina frase={casos.datos ? 'No hay casos registrados para este commit' : 'Indicá un commit en Avanzado para consultar sus casos'}>
          {#snippet accion()}
            <BotonPagina tamano="fila" variante="suave" onclick={() => puedeConsultarCasos ? consultarCasos() : (avanzadoAbierto = true, tick().then(() => entradaCommit?.focus()))}>
              {puedeConsultarCasos ? 'Consultar casos' : 'Abrir Avanzado'}
            </BotonPagina>
          {/snippet}
        </VacioPagina>
      {/if}
    {/if}
    <SeccionPagina titulo="Avanzado" plegable bind:abierta={avanzadoAbierto}>
      <form id="casos-por-commit" class="form-avanzado" onsubmit={consultarCasos}>
        <label class="campo-respuesta">
          <span>SHA de Git</span>
          <input type="text" class="sha" bind:this={entradaCommit} bind:value={sha}
            maxlength="40" spellcheck="false" placeholder={leerHead ? 'HEAD del repositorio' : 'Ingresá el SHA completo'} disabled={casos.carga} />
        </label>
        {#if commitConsultado}<p class="nota-callada">Commit consultado: <code>{commitConsultado}</code></p>{/if}
        <p class="nota-callada">La consulta usa el identificador del proyecto y un SHA completo de Git. Si dejás el campo vacío y hay carpeta local, usa HEAD.</p>
      </form>
    </SeccionPagina>
  </PaginaQuimera>
{:else}
  <PaginaQuimera etiqueta={activa === 'Memoria' ? 'Memorias' : 'Preguntas'} foco={activa === 'Memoria' ? focoMemoria : focoPregunta}>
    {#if aviso && activa === 'Preguntas'}<p class="aviso-estado" role="status">{aviso}</p>{/if}
    {@render resumenCallado()}
    {#if consulta.error}
      <div role="alert">
        <VacioPagina frase={`${consulta.hora ? 'Datos sin actualizar' : 'No se pudo cargar la colección'} · ${consulta.error}`}>
          {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={recargar}>Reintentar</BotonPagina>{/snippet}
        </VacioPagina>
      </div>
    {/if}

    {#if activa === 'Memoria' && filas.length}
      <SeccionPagina titulo="Notas y lecciones" cuenta={filas.length}>
        <nav aria-label="Registros disponibles" use:navegarFilas>
          {#each filas as registro (registro.id)}
            {#if registro.clase === 'nota'}
              {@const nota = registro.nota}
              {@const activaFila = fila?.id === registro.id}
              <div class="fila-envuelta" class:activa={activaFila}>
                <FilaPagina nombre={nota.texto}
                  estado={`${origenTexto} · ${registro.meta}${nota.tarea ? ` · ${nota.tarea}` : ''}${nota.caduca ? ` · Caduca el ${caducidad(nota.caduca)}` : ''}`}
                  tono="pendiente" onclick={e => seleccionar(registro.id, e.detail > 0)}>
                  {#snippet acciones()}
                    {#if confirmar === nota.id}
                      <BotonPagina tamano="fila" variante="suave" disabled={memoria.carga} onclick={() => confirmarBorrado(nota)}>
                        {nota.caduca ? 'Sí, olvidar' : 'Sí, borrar'}
                      </BotonPagina>
                      <BotonPagina tamano="fila" variante="discreto" onclick={() => confirmar = ''}>Volver</BotonPagina>
                    {:else}
                      <BotonPagina tamano="fila" variante="discreto" disabled={memoria.carga} onclick={() => confirmar = nota.id}>
                        {nota.caduca ? 'Olvidar lección' : 'Borrar nota'}
                      </BotonPagina>
                    {/if}
                  {/snippet}
                </FilaPagina>
              </div>
            {/if}
          {/each}
        </nav>
      </SeccionPagina>
      {#if fila?.clase === 'nota'}
        {@const nota = fila.nota}
        <section class="detalle-abierto" aria-label="Detalle de la nota" in:alternarMovimiento={fundido}>
          <p class="contexto-detalle">{origenTexto} · {fila.meta}</p>
          <p class="texto-detalle">{nota.texto}</p>
          {#if nota.tarea}<p class="nota-callada">Tarea · {nota.tarea}</p>{/if}
          {#if nota.caduca}<p class="nota-callada">Lección automática · Caduca el {caducidad(nota.caduca)}</p>{/if}
          {#if nota.archivos.length}
            <div class="archivos-nota">
              <p class="nota-callada">Archivos relacionados</p>
              <ul>{#each nota.archivos as archivo}<li><code>{archivo}</code></li>{/each}</ul>
            </div>
          {/if}
          <div class="acciones-detalle">
            {#if confirmar === nota.id}
              <span class="confirmacion-texto">{nota.caduca ? '¿Olvidar esta lección?' : '¿Borrar esta nota?'}</span>
              <BotonPagina tamano="fila" variante="suave" disabled={memoria.carga} onclick={() => confirmarBorrado(nota)}>
                {nota.caduca ? 'Sí, olvidar' : 'Sí, borrar'}
              </BotonPagina>
              <BotonPagina tamano="fila" variante="discreto" onclick={() => confirmar = ''}>Volver</BotonPagina>
            {:else}
              <BotonPagina tamano="fila" variante="suave" disabled={memoria.carga} onclick={() => confirmar = nota.id}>
                {nota.caduca ? 'Olvidar lección' : 'Borrar nota'}
              </BotonPagina>
            {/if}
          </div>
        </section>
      {/if}
    {:else if activa === 'Preguntas' && otrasPreguntas.length}
      <SeccionPagina titulo="Otras preguntas" cuenta={otrasPreguntas.length}>
        <nav aria-label="Registros disponibles" use:navegarFilas>
          {#each otrasPreguntas as registro (registro.id)}
            {#if registro.clase === 'pregunta'}
              <div class="fila-envuelta">
                <FilaPagina nombre={registro.pregunta.titulo}
                  estado={`${origenTexto} · ${registro.pregunta.tarea}`}
                  tono="atencion" onclick={e => seleccionar(registro.id, e.detail > 0)} />
              </div>
            {/if}
          {/each}
        </nav>
      </SeccionPagina>
    {:else if !consulta.error && !fila}
      {#if consulta.carga || !consulta.datos}
        <CargaEscritorio mensaje="Cargando registros…" />
      {:else if busqueda.trim() || (activa === 'Memoria' && tipo)}
        <VacioPagina frase="No hay coincidencias">
          {#snippet accion()}
            <BotonPagina tamano="fila" variante="suave" onclick={() => { tipo = ''; limpiarBusqueda?.(); }}>Limpiar filtros</BotonPagina>
          {/snippet}
        </VacioPagina>
      {:else if activa === 'Memoria'}
        <VacioPagina frase="Quimera todavía no recuerda nada de este proyecto">
          {#snippet accion()}
            {#if memoria.datos && !memoria.datos.activo}
              <BotonPagina tamano="fila" variante="suave" onclick={alternarMemoria}>Activar memoria</BotonPagina>
            {:else}
              <BotonPagina tamano="fila" variante="suave" onclick={recargar}>Actualizar</BotonPagina>
            {/if}
          {/snippet}
        </VacioPagina>
      {:else}
        <VacioPagina frase="Sin preguntas pendientes">
          {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={recargar}>Actualizar</BotonPagina>{/snippet}
        </VacioPagina>
      {/if}
    {/if}

    <p class="nota-pie">
      {#if activa === 'Memoria'}
        Los agentes guardan notas y lecciones en su copia de trabajo. Las lecciones automáticas dejan de aparecer cuando caducan.
      {:else}
        Una pregunta aparece cuando el agente necesita una respuesta para continuar.
      {/if}
    </p>
  </PaginaQuimera>
{/if}

<style>
  .solo-lectores { position: absolute; inline-size: 1px; block-size: 1px; overflow: hidden; clip-path: inset(50%); }
  .resumen-callado { margin: 0; color: var(--txt2); font-size: 14px; }
  .filtro-inline select {
    box-sizing: border-box;
    min-height: 34px;
    padding: 6px 28px 6px 12px;
    border: 0;
    border-radius: 17px;
    background: var(--hoy-suave);
    color: var(--txt);
    font: 14px var(--sans);
  }
  .foco-pregunta { display: grid; gap: 12px; max-width: 720px; padding-block: 10px 6px; }
  .contexto-foco { margin: 0; color: var(--txt2); font-size: 16px; font-weight: 600; }
  .titulo-pregunta {
    margin: 0;
    color: var(--hoy-titulo);
    font: 700 clamp(30px, 4.6cqi, 52px)/1.06 var(--titulo);
    letter-spacing: -0.03em;
    text-wrap: balance;
    overflow-wrap: anywhere;
  }
  .cuerpo-pregunta { margin: 0; max-width: 38em; color: var(--txt); font-size: clamp(16px, 1.5cqi, 19px); line-height: 1.5; white-space: pre-wrap; overflow-wrap: anywhere; }
  .form-respuesta { display: grid; gap: 10px; margin-top: 8px; }
  .campo-respuesta { display: grid; gap: 6px; color: var(--txt2); font-size: 14px; }
  .campo-respuesta textarea {
    box-sizing: border-box;
    width: 100%;
    padding: 12px 14px;
    border: 0;
    border-radius: 12px;
    background: var(--hoy-suave);
    color: var(--txt);
    font: 15px/1.45 var(--sans);
    resize: vertical;
  }
  .campo-respuesta .sha {
    box-sizing: border-box;
    max-width: 36rem;
    min-height: 40px;
    padding: 8px 14px;
    border: 0;
    border-radius: 12px;
    background: var(--hoy-suave);
    color: var(--txt);
    font: 14px var(--mono);
  }
  .acciones-pregunta, .acciones-detalle { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-top: 4px; }
  .confirmacion-texto { color: var(--hoy-rojo-texto); font-size: 14px; font-weight: 600; }
  .aviso-estado { margin: 0; color: var(--hoy-verde); font-size: 15px; font-weight: 500; }
  .nota-callada { margin: 0; color: var(--txt2); font-size: 13px; overflow-wrap: anywhere; }
  .nota-pie { margin: 8px 0 0; max-width: 60ch; color: var(--txt3); font-size: 13px; }
  .fila-envuelta { border-radius: 12px; }
  .fila-envuelta.activa :global(.fila-pagina) { background: var(--hoy-fila); }
  .fila-envuelta :global(.fila-pagina strong) { font-size: 16px; font-weight: 500; line-height: 1.4; }
  .fila-envuelta :global(.fila-pagina .acciones) { max-width: 320px; }
  .detalle-abierto { display: grid; gap: 10px; max-width: 720px; padding-block: 16px 6px; border-top: 1px solid var(--linea); }
  .detalle-abierto h3 { margin: 0; color: var(--hoy-titulo); font: 700 22px/1.2 var(--titulo); }
  .contexto-detalle { margin: 0; color: var(--txt2); font-size: 14px; font-weight: 600; }
  .texto-detalle { margin: 0; color: var(--txt); font-size: 16px; line-height: 1.55; white-space: pre-wrap; overflow-wrap: anywhere; }
  .archivos-nota { display: grid; gap: 4px; }
  .archivos-nota ul { display: grid; gap: 4px; margin: 0; padding: 0; list-style: none; }
  .form-avanzado { display: grid; gap: 10px; max-width: 640px; padding-block: 6px; }
</style>
