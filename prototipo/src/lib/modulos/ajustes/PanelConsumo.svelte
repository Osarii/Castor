<script lang="ts">
  import CostosApi from './CostosApi.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import BarraUso from '$lib/ui/BarraUso.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones, relleno } from '$lib/ui/movimiento';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { conPlazo } from '$lib/util/conPlazo';
  import { consumoDelDia, diasRegistrados, llamadasProveedor, resumirConsumo } from './consumoVistaModelo';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import { METRICAS, abreviarTokens, tarifaModelo, type ListadoConsumo, type Metrica, type Precios, type Total } from '$lib/servicios/consumo';

  const moneda = new Intl.NumberFormat('es-CR', { style: 'currency', currency: 'USD', currencyDisplay: 'code', minimumFractionDigits: 4, maximumFractionDigits: 4 });
  let listado = $state<ListadoConsumo>({ filas: [], ilegibles: 0 });
  let precios = $state<Precios>({});
  let modeloEditar = $state('');
  let error = $state('');
  let cargando = $state(false);
  let iniciado = $state(false);
  let disponible = $state(false);
  let verLlamadas = $state(false);
  let firmaListado = '';
  const etiquetas: Record<string, string> = { 'sin proveedor': 'Proveedor sin identificar', codex: 'Codex', claude: 'Claude', agy: 'Antigravity', antigravity: 'Antigravity' };
  const roles: Record<string, string> = { implementer: 'Implementador', supervisor: 'Supervisor', auditor: 'Auditor', redactor: 'Redactor', planificador: 'Planificador' };
  const nombres: Record<Metrica, string> = { entrada: 'leídos', salida: 'escritos', cache_lectura: 'reutilizados (caché)', cache_escritura: 'guardados en caché' };

  function detalle(total: Total): string {
    return METRICAS.filter((m) => total.valores[m] != null)
      .map((m) => `${nombres[m]}: ${total.valores[m]!.toLocaleString('es-CR')}`).join(' · ');
  }
  let seleccion = $state<string | null>(null);
  let teclado = $state(false);
  let errorPrecios = $state('');
  const valores = new Map<string, number>();
  let dia = $state('');
  const dias = $derived(diasRegistrados(listado.filas));
  const filas = $derived(consumoDelDia(listado.filas, dia));
  const resumen = $derived(resumirConsumo(filas, precios));
  const activo = $derived(resumen.agentes.find(grupo => grupo.clave === seleccion) ?? resumen.agentes[0]);
  const recibosActivos = $derived(activo && verLlamadas ? llamadasProveedor(filas, activo.clave, precios) : []);
  const inspector = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => !teclado };

  function seleccionarProveedor(clave: string, desdeTeclado: boolean) {
    teclado = desdeTeclado;
    if (activo?.clave !== clave) verLlamadas = false;
    seleccion = clave;
  }

  onMount(() => {
    try { precios = JSON.parse(localStorage.getItem('castor.consumo.modelos.v1') ?? '{}'); }
    catch { precios = {}; errorPrecios = 'No se pudieron leer los precios guardados.'; }
  });
  sondearVisible(actualizar, 5000);
  async function actualizar() {
    if (cargando) return;
    cargando = true;
    try {
      const nuevo = await conPlazo(invoke<ListadoConsumo>('listar_consumo'), 'La lectura del consumo tardó demasiado.');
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
    try { localStorage.setItem('castor.consumo.modelos.v1', JSON.stringify(precios)); errorPrecios = ''; }
    catch { errorPrecios = 'No se pudieron guardar los precios en este dispositivo.'; }
  }

</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Consumo">
  <PaginaHerramienta titulo="Consumo medido" soloBarra>
    {#snippet controles()}
    <label class="periodo">Período <select class="control-vista" bind:value={dia}>
      <option value="">Historial completo</option>
      {#if dia && !dias.includes(dia)}<option value={dia}>{dia}</option>{/if}
      {#each dias as fecha (fecha)}<option value={fecha}>{fecha}</option>{/each}
    </select></label>
    <button class="control-vista" onclick={() => irSeccion('cuotas')}>Ver cuotas</button>
    <button class="control-vista primaria-vista" use:relleno aria-label={error ? 'Reintentar lectura de consumo' : 'Actualizar consumo'} disabled={cargando} onclick={actualizar}><Icono nombre="girando" />{error ? 'Reintentar' : 'Actualizar'}</button>
    {/snippet}
  </PaginaHerramienta>


  <PaginaHerramienta expandir ocupado={cargando}>
    {#snippet tarjetaEstado()}
      {#if error}<Tarjeta><p class="estado-escritorio" role="alert">{error}{disponible ? ' · Sin actualizar' : ''}</p></Tarjeta>{/if}
    {/snippet}
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Llamadas" valor={disponible ? resumen.llamadas : null} />
      <TarjetaMetrica etiqueta="Tokens informados" valor={disponible && resumen.tokens != null ? abreviarTokens(resumen.tokens) : null} />
      <TarjetaMetrica etiqueta="Proveedores registrados" valor={disponible ? resumen.proveedores : null} />
      <TarjetaMetrica etiqueta={resumen.costo.parcial ? "Costo estimado parcial" : "Costo estimado"} valor={resumen.costo.disponible ? moneda.format(resumen.costo.valor) : null} />
    {/snippet}
  <div class="columnas-herramienta">
    {#if resumen.agentes.length || !iniciado}
    <Tarjeta titulo="Llamadas por proveedor">
    <aside aria-label="Llamadas por proveedor" use:navegarFilas>
      {#if !iniciado}<CargaEscritorio mensaje="Leyendo el consumo local…" />{/if}
      {#each resumen.agentes as agente (agente.clave)}
        {@const nombre = etiquetas[agente.nombre] ?? agente.nombre}
        <button class="fila-escritorio" data-fila aria-current={activo?.clave === agente.clave ? 'true' : undefined}
          onclick={e => seleccionarProveedor(agente.clave, e.detail === 0)}
          oncontextmenu={e => void menuEntidad(e, { tipo: 'herramienta', acciones: [
            { id: 'proveedor', text: `Ver consumo de ${nombre}`, action: () => seleccionarProveedor(agente.clave, false) },
          ] })}>
          {#if agente.nombre === 'codex' || agente.nombre === 'claude' || agente.nombre === 'agy'}
            <IconoIa proveedor={agente.nombre === 'agy' ? 'antigravity' : agente.nombre} tamano={17} />
          {:else}<Icono nombre="onda" />{/if}
          <span class="fila-principal">{nombre}</span><span class="cantidad">{agente.total.invocaciones.toLocaleString('es-CR')}</span>
        </button>
        <div class="uso-fila"><BarraUso etiqueta={`Llamadas registradas de ${nombre}`} maximo={resumen.llamadas} valor={agente.total.invocaciones} id={agente.clave} {valores} /></div>
      {/each}
    </aside>
    </Tarjeta>
    {/if}
    <div class="detalle-consumo">
      {#if activo}
        {#key activo.clave}
          <article aria-label="Detalle del proveedor seleccionado" in:alternarMovimiento={inspector}>
            <Tarjeta titulo={etiquetas[activo.nombre] ?? activo.nombre}>
            <div class="metricas-proveedor">
              <TarjetaMetrica etiqueta="Llamadas" valor={activo.total.invocaciones} />
              <TarjetaMetrica etiqueta="Tokens informados" valor={activo.tokens != null ? abreviarTokens(activo.tokens) : null} />
              <TarjetaMetrica etiqueta={activo.costo.parcial ? 'Costo estimado parcial' : 'Costo estimado'} valor={activo.costo.disponible ? moneda.format(activo.costo.valor) : null} />
            </div>
            {#if activo.clave === 'sin proveedor'}
              <ComoFunciona><p>El contador del motor incluye intentos que pueden detenerse al preparar el agente. Los registros de este grupo no identifican un proveedor con certeza.</p></ComoFunciona>
            {/if}
            <dl class="datos">
              <div><dt>Llamadas</dt><dd>{activo.total.invocaciones.toLocaleString('es-CR')} de {resumen.llamadas.toLocaleString('es-CR')}</dd></div>
              {#each METRICAS as m}
                <div><dt>Tokens {nombres[m]}</dt><dd>{activo.total.valores[m]?.toLocaleString('es-CR') ?? 'Sin dato'}</dd></div>
              {/each}
              {#if activo.costo.disponible}<div><dt>Costo estimado{activo.costo.parcial ? ' · parcial' : ''}</dt><dd>{moneda.format(activo.costo.valor)}</dd></div>{/if}
            </dl>
            </Tarjeta>
            <Tarjeta titulo="Recibos"><details use:plegable ontoggle={(e) => { verLlamadas = e.currentTarget.open; }}>
              <summary>Recibos del proveedor</summary>
              {#if verLlamadas && !recibosActivos.length}<p>Las llamadas de este grupo no tienen recibos detallados.</p>{/if}
              {#each recibosActivos as { fila, recibo, total, costo }}
                {@const textoDetalle = detalle(total)}
                <div class="fila"><strong>{roles[recibo.role] ?? (recibo.role || 'Rol sin identificar')}</strong>
                  {#if recibo.fecha_ms}<span>{new Date(recibo.fecha_ms).toLocaleString('es-CR')}</span>{/if}
                  <span>{fila.objetivo_titulo ?? 'Corrida directa'}{fila.fase ? ` · ${fila.fase}` : ''}</span>
                  {#if recibo.modelo}<span>{recibo.modelo}</span>{/if}
                  {#if costo.disponible}<span>{moneda.format(costo.valor)}</span>{/if}
                  {#if textoDetalle}<p>{textoDetalle}</p>{/if}
                  {#if !recibo.uso && recibo.exit_code && recibo.exit_code !== 0}<p>La llamada terminó con error.</p>{/if}
                </div>
              {/each}
            </details></Tarjeta>
          </article>
        {/key}
      {:else if disponible}
        <Tarjeta><EstadoVacio icono="onda" titulo={dia ? 'Sin llamadas en este día' : 'Todavía no hay llamadas registradas'}>
          {#if dia}<button class="control-vista" onclick={() => dia = ''}>Ver historial completo</button>
          {/if}
        </EstadoVacio></Tarjeta>
      {/if}

      {#if resumen.llamadas}
        <ComoFunciona><p>
          {#if resumen.conTokens < resumen.llamadas}Solo {resumen.conTokens.toLocaleString('es-CR')} de {resumen.llamadas.toLocaleString('es-CR')} llamadas informaron tokens. {/if}
          {#if resumen.conTokens && METRICAS.some((m) => resumen.total.faltantes[m])}Los totales de tokens suman solo los valores informados. {/if}
          {#if resumen.sinAgente}{resumen.sinAgente.toLocaleString('es-CR')} llamadas sin agente identificado. {/if}
          {#if resumen.sinModelo}{resumen.sinModelo.toLocaleString('es-CR')} llamadas sin modelo identificado. {/if}
          {#if resumen.sinFecha}{resumen.sinFecha.toLocaleString('es-CR')} llamadas sin fecha. {/if}
          {#if !resumen.costo.disponible && resumen.conTokens}Falta el modelo o su precio para estimar el costo. {/if}
          {#if resumen.costo.disponible && resumen.costo.parcial}El costo suma solo los tokens con dato y precio. {/if}
          {#if listado.ilegibles}{listado.ilegibles.toLocaleString('es-CR')} archivos de evidencia no se pudieron leer. {/if}
          El costo es una estimación con precios de API; no es una factura ni la cuota restante de la suscripción.
        </p></ComoFunciona>
      {:else if listado.ilegibles}<p class="nota">{listado.ilegibles.toLocaleString('es-CR')} archivos de evidencia no se pudieron leer.</p>{/if}

      <CostosApi />
      <Tarjeta titulo="Desglose y precios">
      {#if resumen.modelos.length}<details use:plegable><summary>Por modelo</summary>
        {#each resumen.modelos as grupo (grupo.clave)}<div class="fila"><strong>{grupo.nombre}</strong><span>{grupo.total.invocaciones.toLocaleString('es-CR')} llamadas</span>{#if grupo.tokens != null}<span title={`${grupo.tokens.toLocaleString('es-CR')} tokens`}>{abreviarTokens(grupo.tokens)} tokens</span>{/if}{#if grupo.costo.disponible}<span>{moneda.format(grupo.costo.valor)}</span>{/if}<p>{detalle(grupo.total)}</p></div>{/each}
      </details>{/if}
      {#if !dia && resumen.dias.length}<details use:plegable><summary>Por día</summary>
        {#each resumen.dias as grupo (grupo.clave)}<div class="fila"><strong>{grupo.nombre}</strong><span>{grupo.total.invocaciones.toLocaleString('es-CR')} llamadas</span>{#if grupo.tokens != null}<span title={`${grupo.tokens.toLocaleString('es-CR')} tokens`}>{abreviarTokens(grupo.tokens)} tokens</span>{/if}{#if grupo.costo.disponible}<span>{moneda.format(grupo.costo.valor)}</span>{/if}<p>{detalle(grupo.total)}</p></div>{/each}
      </details>{/if}
      <details use:plegable><summary>Editar precios por modelo</summary>
        <p>USD por millón de tokens. Escribe el identificador exacto del modelo. El precio local reemplaza el automático.</p>
        <label>Modelo <input value={modeloEditar} oninput={(e) => modeloEditar = e.currentTarget.value} placeholder="ID del modelo" /></label>
        {#if modeloEditar.trim()}
          {#each METRICAS as m}<label>{nombres[m]} <input aria-label={`${modeloEditar} ${nombres[m]}`} type="number" min="0" step="any" value={precios[modeloEditar.trim()]?.[m] ?? tarifaModelo(modeloEditar.trim())?.[m] ?? ''} oninput={(e) => ponerPrecio(m, e.currentTarget.value)} /></label>{/each}
        {/if}
      </details>
      {#if errorPrecios}<p class="estado-escritorio" role="alert">{errorPrecios}</p>{/if}
    </Tarjeta>
    </div>
  </div>
  </PaginaHerramienta>
</section>

<style>
  .detalle-consumo,article { display:grid; gap:14px; min-width:0; }
  .panel-aplicacion :global(.tarjeta-herramienta) { border:0; border-block-start:1px solid var(--linea); border-radius:0; background:transparent; padding:12px 0; }
  .panel-aplicacion :global(.metricas > dl), .metricas-proveedor :global(dl) {
    padding:8px 12px; border:0; border-inline-start:1px solid var(--linea); border-radius:0; background:transparent;
  }
  .metricas-proveedor { display:grid; gap:8px; grid-template-columns:repeat(auto-fit,minmax(min(100%, 125px),1fr)); }
  p { margin:0; color:var(--txt2); line-height:1.5; }
  .periodo { display:flex; align-items:center; gap:6px; color:var(--txt2); }
  select { background:var(--campo); color:var(--txt); }
  .cantidad,.datos dd { font-variant-numeric:tabular-nums; }
  .uso-fila { padding:3px 8px 8px 32px; }
  .datos { margin:8px 0; background:var(--panel-2); border:1px solid var(--linea); border-radius:var(--r-control); }
  .datos div { display:flex; flex-wrap:wrap; justify-content:space-between; gap:4px 12px; padding:7px 9px; }
  .datos div + div { border-top:1px solid var(--linea); }
  .datos dt { color:var(--txt2); }
  .datos dd { margin:0; font-weight:650; }
  .nota { padding:8px 10px; margin:10px 0; background:var(--panel-2); border-radius:var(--r-control); }
  details { border-top:1px solid var(--linea); min-width:0; }
  summary { cursor:default; padding:8px 0; font-weight:650; }
  .fila { display:flex; flex-wrap:wrap; gap:2px 10px; padding:7px 0; border-bottom:1px solid var(--linea); overflow-wrap:anywhere; }
  .fila strong,.fila p { flex-basis:100%; }
  .fila span { color:var(--txt2); }
  details label { display:inline-grid; gap:4px; margin:8px 8px 8px 0; }
  input { width:160px; max-width:100%; }
</style>
