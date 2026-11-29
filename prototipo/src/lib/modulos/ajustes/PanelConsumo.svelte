<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  import { consultarLimitesConfirmados, presentarVentana, type ConsultaLimites, type LimitesCodex } from './limitesConsumo';
  import { METRICAS, abreviarTokens, agrupar, costoEstimado, sumar, tarifaModelo, type ListadoConsumo, type Metrica, type Precios, type Total } from '$lib/servicios/consumo';

  let listado = $state<ListadoConsumo>({ filas: [], ilegibles: 0 });
  let precios = $state<Precios>({});
  let modeloEditar = $state('');
  let error = $state('');
  let cargando = $state(false);
  let iniciado = $state(false);
  let disponible = $state(false);
  let firmaListado = '';
  let consulta = $state<ConsultaLimites>({ cargando: false, error: '', lectura: null });
  const etiquetas: Record<string, string> = { codex: 'Codex', claude: 'Claude', agy: 'Antigravity', antigravity: 'Antigravity' };
  const roles: Record<string, string> = { implementer: 'Implementador', supervisor: 'Supervisor', auditor: 'Auditor', redactor: 'Redactor', planificador: 'Planificador' };
  const nombres: Record<Metrica, string> = { entrada: 'leídos', salida: 'escritos', cache_lectura: 'reutilizados (caché)', cache_escritura: 'guardados en caché' };

  function tokens(total: Total): number | null {
    return METRICAS.some((m) => total.valores[m] != null)
      ? METRICAS.reduce((suma, m) => suma + (total.valores[m] ?? 0), 0) : null;
  }
  function detalle(total: Total): string {
    return METRICAS.filter((m) => total.valores[m] != null)
      .map((m) => `${nombres[m]}: ${total.valores[m]!.toLocaleString('es')}`).join(' · ');
  }
  const resumen = $derived.by(() => {
    const agentes = agrupar(listado.filas, 'proveedor');
    const recibos = agentes.flatMap((grupo) => grupo.recibos);
    const total = sumar(recibos);
    const llamadas = recibos.length;
    const conTokens = recibos.filter((r) => r.uso && METRICAS.some((m) => {
      const valor = r.uso?.[m];
      return typeof valor === 'number' && Number.isFinite(valor) && valor >= 0;
    })).length;
    const sinAgente = recibos.filter((r) => !r.agent).length;
    const sinModelo = recibos.filter((r) => !r.modelo).length;
    const sinFecha = recibos.filter((r) => !r.fecha_ms).length;
    const costo = costoEstimado(recibos, precios);
    const compactar = (grupos: typeof agentes) => grupos.map((grupo) => {
      const total = sumar(grupo.recibos);
      return { ...grupo, total, tokens: tokens(total), costo: costoEstimado(grupo.recibos, precios) };
    });
    return {
      llamadas, total, tokens: tokens(total), costo, conTokens, sinAgente, sinModelo, sinFecha,
      agentes: compactar(agentes.filter((g) => g.clave !== 'sin proveedor')),
      modelos: compactar(agrupar(listado.filas, 'modelo').filter((g) => g.clave !== 'Modelo sin dato')),
      dias: compactar(agrupar(listado.filas, 'dia').filter((g) => g.clave !== 'Fecha sin dato')),
      llamadasDetalle: listado.filas.flatMap((fila) => fila.recibos.map((recibo) => ({ fila, recibo, total: sumar([recibo]), costo: costoEstimado([recibo], precios) })))
        .sort((a, b) => (b.recibo.fecha_ms ?? 0) - (a.recibo.fecha_ms ?? 0))
    };
  });

  onMount(() => {
    try { precios = JSON.parse(localStorage.getItem('castor.consumo.modelos.v1') ?? '{}'); }
    catch { precios = {}; }
  });
  sondearVisible(actualizar, 5000);
  async function actualizar() {
    if (cargando) return;
    cargando = true;
    try {
      const nuevo = await invoke<ListadoConsumo>('listar_consumo');
      const firma = JSON.stringify(nuevo);
      if (firma !== firmaListado) { listado = nuevo; firmaListado = firma; }
      disponible = true;
      error = '';
    } catch (e) { error = String(e); }
    finally { cargando = false; iniciado = true; }
  }
  function ponerPrecio(metrica: Metrica, valor: string) {
    const modelo = modeloEditar.trim();
    if (!modelo) return;
    const nuevo = { ...precios[modelo] };
    if (valor === '') delete nuevo[metrica];
    else if (Number.isFinite(Number(valor)) && Number(valor) >= 0) nuevo[metrica] = Number(valor);
    precios = { ...precios, [modelo]: nuevo };
    try { localStorage.setItem('castor.consumo.modelos.v1', JSON.stringify(precios)); }
    catch { error = 'No se pudieron guardar los precios en este dispositivo.'; }
  }
  function consultarLimites() {
    return consultarLimitesConfirmados(consulta, (mensaje) => window.confirm(mensaje), () => invoke<LimitesCodex>('limites_codex'));
  }
</script>

<section aria-labelledby="consumo">
  <header><h2 id="consumo">Consumo medido</h2><p>Lo que informaron los agentes en este dispositivo.</p></header>
  {#if !iniciado}<p role="status">Cargando consumo…</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}

  {#if disponible}
  <div class="cifras">
    <div><span>Llamadas</span><strong title={String(resumen.llamadas)}>{resumen.llamadas.toLocaleString('es')}</strong></div>
    <div><span>Tokens informados</span><strong title={resumen.tokens?.toLocaleString('es') ?? 'Sin dato'}>{resumen.tokens == null ? 'Sin dato' : abreviarTokens(resumen.tokens)}</strong></div>
    {#if resumen.costo.disponible}<div><span>Costo estimado</span><strong>USD {resumen.costo.valor.toFixed(4)}</strong></div>{/if}
  </div>

  {#if resumen.agentes.length}
    <div class="agentes" aria-label="Llamadas por agente">
      <p>Proporción de llamadas registradas</p>
      {#each resumen.agentes as agente (agente.clave)}
        <div class="agente">
          <div class="agente-cabecera"><h3>{#if agente.nombre === 'codex' || agente.nombre === 'claude' || agente.nombre === 'agy' || agente.nombre === 'antigravity'}<IconoIa proveedor={agente.nombre === 'agy' || agente.nombre === 'antigravity' ? 'antigravity' : agente.nombre} tamano={20} />{/if}{etiquetas[agente.nombre] ?? agente.nombre}</h3><strong title={`${agente.total.invocaciones} llamadas`}>{agente.total.invocaciones.toLocaleString('es')} <small>llamadas</small></strong></div>
          <div class="barra" role="meter" aria-label={`Proporción de llamadas registradas de ${etiquetas[agente.nombre] ?? agente.nombre}`} aria-valuemin="0" aria-valuemax={resumen.llamadas} aria-valuenow={agente.total.invocaciones}><span style:width={`${resumen.llamadas ? agente.total.invocaciones / resumen.llamadas * 100 : 0}%`}></span></div>
          {#if agente.tokens != null}<p title={`${agente.tokens.toLocaleString('es')} tokens`}>{abreviarTokens(agente.tokens)} tokens informados</p>{/if}
        </div>
      {/each}
    </div>
  {/if}

  {#if iniciado && !resumen.llamadas && !error}<p>No hay llamadas registradas todavía.</p>{/if}
  {#if resumen.llamadas}
    <p class="nota">
      {#if resumen.conTokens < resumen.llamadas}Solo {resumen.conTokens.toLocaleString('es')} de {resumen.llamadas.toLocaleString('es')} llamadas informaron tokens. {/if}
      {#if resumen.conTokens && METRICAS.some((m) => resumen.total.faltantes[m])}Los totales de tokens suman solo los valores informados. {/if}
      {#if resumen.sinAgente}{resumen.sinAgente.toLocaleString('es')} llamadas sin agente identificado. {/if}
      {#if resumen.sinModelo}{resumen.sinModelo.toLocaleString('es')} llamadas sin modelo identificado. {/if}
      {#if resumen.sinFecha}{resumen.sinFecha.toLocaleString('es')} llamadas sin fecha. {/if}
      {#if !resumen.costo.disponible && resumen.conTokens}Falta el modelo o su precio para estimar el costo. {/if}
      {#if resumen.costo.disponible && resumen.costo.parcial}El costo suma solo los tokens con dato y precio. {/if}
      {#if listado.ilegibles}{listado.ilegibles.toLocaleString('es')} archivos de evidencia no se pudieron leer. {/if}
      El costo es una estimación con precios de API; no es una factura ni la cuota restante de la suscripción.
    </p>
  {:else if listado.ilegibles}<p class="nota">{listado.ilegibles.toLocaleString('es')} archivos de evidencia no se pudieron leer.</p>{/if}
  {/if}

  {#if resumen.modelos.length}<details><summary>Por modelo</summary>
    {#each resumen.modelos as grupo (grupo.clave)}<div class="fila"><strong>{grupo.nombre}</strong><span>{grupo.total.invocaciones.toLocaleString('es')} llamadas</span>{#if grupo.tokens != null}<span title={`${grupo.tokens.toLocaleString('es')} tokens`}>{abreviarTokens(grupo.tokens)} tokens</span>{/if}{#if grupo.costo.disponible}<span>USD {grupo.costo.valor.toFixed(4)}</span>{/if}<p>{detalle(grupo.total)}</p></div>{/each}
  </details>{/if}
  {#if resumen.dias.length}<details><summary>Por día</summary>
    {#each resumen.dias as grupo (grupo.clave)}<div class="fila"><strong>{grupo.nombre}</strong><span>{grupo.total.invocaciones.toLocaleString('es')} llamadas</span>{#if grupo.tokens != null}<span title={`${grupo.tokens.toLocaleString('es')} tokens`}>{abreviarTokens(grupo.tokens)} tokens</span>{/if}{#if grupo.costo.disponible}<span>USD {grupo.costo.valor.toFixed(4)}</span>{/if}<p>{detalle(grupo.total)}</p></div>{/each}
  </details>{/if}
  <details><summary>Por llamada</summary>
    {#each resumen.llamadasDetalle as { fila, recibo, total, costo }}
      <div class="fila"><strong>{etiquetas[recibo.agent] ?? recibo.agent} · {roles[recibo.role] ?? recibo.role}</strong>{#if recibo.fecha_ms}<span>{new Date(recibo.fecha_ms).toLocaleString('es')}</span>{/if}<span>{fila.objetivo_titulo ?? 'Corrida directa'}{fila.fase ? ` · ${fila.fase}` : ''}</span>{#if recibo.modelo}<span>{recibo.modelo}</span>{/if}{#if costo.disponible}<span>USD {costo.valor.toFixed(4)}</span>{/if}{#if detalle(total)}<p>{detalle(total)}</p>{/if}
      {#if !recibo.uso && recibo.exit_code && recibo.exit_code !== 0}<p>La llamada terminó con error.</p>{/if}</div>
    {/each}
  </details>
  <details><summary>Editar precios por modelo</summary>
    <p>USD por millón de tokens. Escribe el identificador exacto del modelo. El precio local reemplaza el automático.</p>
    <label>Modelo <input value={modeloEditar} oninput={(e) => modeloEditar = e.currentTarget.value} placeholder="ID del modelo" /></label>
    {#if modeloEditar.trim()}
      {#each METRICAS as m}<label>{nombres[m]} <input aria-label={`${modeloEditar} ${nombres[m]}`} type="number" min="0" step="any" value={precios[modeloEditar.trim()]?.[m] ?? tarifaModelo(modeloEditar.trim())?.[m] ?? ''} oninput={(e) => ponerPrecio(m, e.currentTarget.value)} /></label>{/each}
    {/if}
  </details>
  <details><summary>Límites de suscripción de Codex</summary>
    <p>Consulta experimental: abrirá el CLI de Codex y consultará a OpenAI, previa confirmación. La lectura corresponde a la cuenta elegida al consultar; la respuesta no identifica una cuenta concreta.</p>
    <p>Los recibos históricos no tienen identidad de cuenta suficiente y no se atribuyen a la cuenta elegida hoy.</p>
    <button class="b" onclick={consultarLimites} disabled={consulta.cargando}>Consultar límites de Codex</button>
    <p role="status">{consulta.cargando ? 'Consultando límites…' : ''}</p>
    {#if consulta.error}<p role="alert">{consulta.error}</p>{/if}
    {#if consulta.lectura}
      <p>{consulta.error || consulta.cargando ? 'Lectura anterior' : 'Lectura recibida'}. Hora local de consulta (recepción): {new Date(consulta.lectura.consultadoEn).toLocaleString('es')}. No garantiza la hora de medición del proveedor.</p>
      <p>Plan informado: {consulta.lectura.datos.planType || 'Sin dato'}</p>
      {#each [{ nombre: 'principal', dato: consulta.lectura.datos.primary }, { nombre: 'secundaria', dato: consulta.lectura.datos.secondary }] as ventana}
        {@const vista = presentarVentana(ventana.dato)}
        <div class="ventana-cuota">
          <h3>Ventana {ventana.nombre}</h3>
          {#if vista.restante !== null}
            <p>{vista.restante.toLocaleString('es')}% restante · {vista.usado?.toLocaleString('es')}% usado informado</p>
            <div class="barra" role="meter" aria-label={`Porcentaje restante de la ventana ${ventana.nombre}`} aria-valuemin="0" aria-valuemax="100" aria-valuenow={vista.restante}><span style:width={`${vista.restante}%`}></span></div>
          {:else}<p>Porcentaje restante: Sin dato</p>{/if}
          <p>Duración: {vista.duracion} · Reinicio informado: {vista.reinicio}</p>
          {#if vista.reinicioPasado}<p>El reinicio informado ya pasó; falta consultar otra vez para conocer la cuota. Esta fecha no confirma que se haya repuesto.</p>{/if}
        </div>
      {/each}
    {/if}
  </details>
</section>

<style>
  section { display: grid; gap: 16px; font-size: var(--f-vista); line-height: 1.5; min-width: 0; }
  h2, h3, p { margin: 0; }
  h2 { font-size: 1.25rem; }
  h3 { display:flex; align-items:center; gap:8px; font-size: 1rem; }
  p { color: var(--txt2); }
  .cifras { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 170px), 1fr)); gap: 10px; }
  .cifras > div { display: grid; align-content: space-between; gap: 8px; padding: 16px; border: 1px solid var(--borde); border-radius: var(--r-control); background: var(--panel-2); }
  .cifras span { color: var(--txt2); }
  .cifras strong { font-size: clamp(1.5rem, 3vw, 2rem); line-height: 1.1; font-variant-numeric: tabular-nums; overflow-wrap: anywhere; }
  .agentes { display: grid; gap: 10px; }
  .agente { padding: 14px 16px; border: 1px solid var(--borde); border-radius: var(--r-control); background: var(--superficie); }
  .agente-cabecera { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: baseline; gap: 4px 12px; }
  .agente-cabecera strong { font-size: 1.5rem; font-variant-numeric: tabular-nums; }
  .agente-cabecera small { font-size: .875rem; font-weight: 400; color: var(--txt2); }
  .barra { height: 8px; margin: 8px 0; border-radius: 9px; background: var(--acento-fondo); overflow: hidden; }
  .barra span { display: block; height: 100%; border-radius: inherit; background: var(--acento); }
  .nota { padding: 12px 14px; border: 1px solid var(--borde);border-radius:var(--r-control); background: var(--superficie-secundaria); }
  details { border-top: 1px solid var(--borde); padding-top: 10px; min-width: 0; }
  summary { cursor: pointer; font-weight: 700; }
  details > p, details > button { margin-top: 10px; }
  .fila { display: flex; flex-wrap: wrap; gap: 2px 12px; padding: 10px 0; border-bottom: 1px solid var(--borde); overflow-wrap: anywhere; }
  .fila strong { flex-basis: 100%; }
  .fila span { color: var(--txt2); }
  .fila p { flex-basis: 100%; }
  details label { display: inline-grid; gap: 4px; margin: 10px 12px 0 0; }
  input { max-width: 180px; }
  .ventana-cuota { margin-top: 12px; overflow-wrap: anywhere; }
  .ventana-cuota p { margin-top: 4px; }
</style>
