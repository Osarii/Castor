<script lang="ts">
  import type { Snippet } from 'svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import TarjetaEstado from '$lib/ui/pagina/TarjetaEstado.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { onMount } from 'svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { hallazgosSeguridad } from './herramientasModelo';
  import { plegable } from '$lib/ui/transicion';
  import { activarSeguridad, analizarSeguridad, estadoSeguridad } from './servicio';
  import { resumenSeguridad, type EstadoSeguridad, type InformeSeguridad } from './seguridad';
  let { repo, controles }: { repo: string; controles?: Snippet } = $props();
  let estado = $state<EstadoSeguridad | null>(null);
  let informe = $state<InformeSeguridad | null>(null);
  const hallazgos = $derived(informe ? hallazgosSeguridad(informe) : []);
  const gravedad = { rompe: 'Crítico', revisar: 'Revisar', bien: 'Bien' };
  let ocupado = $state(false);
  let error = $state('');
  let montado = true;
  async function ejecutar(operacion: () => Promise<void>) {
    if (ocupado) return;
    ocupado = true; error = '';
    try { await operacion(); }
    catch (e) { if (montado) error = String(e); }
    finally { if (montado) ocupado = false; }
  }
  async function consultar() {
    const nuevo = await estadoSeguridad(repo);
    if (montado) estado = nuevo;
  }
  async function activar() {
    const nuevo = await activarSeguridad(repo, !estado?.activo);
    if (montado) estado = nuevo;
  }
  async function analizar(red: boolean) {
    if (montado) informe = null;
    const nuevo = await analizarSeguridad(repo, red);
    if (montado) informe = nuevo;
  }
  onMount(() => { void ejecutar(consultar); return () => { montado = false; }; });
</script>

<PaginaHerramienta titulo="Seguridad" descripcion="Revisa posibles secretos y dependencias modificadas." {controles} {ocupado}>
  {#snippet principal()}
    <button class="b primaria-vista" use:relleno disabled={ocupado} onclick={() => ejecutar(() => analizar(false))}>Analizar sin red</button>
  {/snippet}
  {#snippet secundarias()}
    <button class="b control-vista" data-cierra-popover disabled={ocupado} onclick={() => ejecutar(() => analizar(true))}>Analizar y consultar OSV</button>
    <button class="b control-vista" data-cierra-popover disabled={ocupado} onclick={() => ejecutar(consultar)}>Actualizar estado</button>
  {/snippet}
  {#snippet tarjetaEstado()}
    {#if estado}
      <TarjetaEstado nombre="Comprobación automática" activo={estado.activo} deshabilitado={ocupado}
        detalle={estado.activo ? 'Revisa las tareas antes de avanzar o integrar.' : 'Puedes revisar los cambios manualmente.'}
        revision={informe ? `Último análisis local · ${informe.base.slice(0, 12)}` : undefined}
        alternar={() => ejecutar(activar)} />
    {/if}
  {/snippet}
  {#snippet metricas()}
    <TarjetaMetrica etiqueta="Hallazgos críticos" valor={informe && hallazgos.filter(h => h.nivel === 'rompe').length} />
    <TarjetaMetrica etiqueta="Hallazgos por revisar" valor={informe && hallazgos.filter(h => h.nivel === 'revisar').length} />
    <TarjetaMetrica etiqueta="Dependencias modificadas" valor={informe?.paquetes.length} />
    <TarjetaMetrica etiqueta="Base del último análisis" valor={informe?.base.slice(0, 12)} detalle={informe?.base} />
  {/snippet}
  <Tarjeta titulo="Hallazgos">
    {#if error}
      <EstadoVacio tipo="error" titulo="No se pudo completar la comprobación" detalle={error}>
        <button class="b control-vista" onclick={() => ejecutar(() => estado ? analizar(false) : consultar())}>{estado ? 'Analizar sin red' : 'Actualizar estado'}</button>
      </EstadoVacio>
    {:else if ocupado && !informe}
      <EstadoVacio tipo="cargando" titulo="Comprobando seguridad…" />
    {:else if informe && hallazgos.length}
      <p role="status">{resumenSeguridad(informe)}</p>
      <ul aria-label="Hallazgos de seguridad">
        {#each hallazgos as h}
          <li class="hallazgo">
            <strong data-nivel={h.nivel}>{gravedad[h.nivel]}</strong>
            <div>{h.mensaje}{#if h.archivo}<small><code>{h.archivo}</code>{h.linea ? ` · línea ${h.linea}` : ''}</small>{/if}</div>
          </li>
        {/each}
      </ul>
    {:else}
      <EstadoVacio icono={informe ? 'check' : 'escudo'} titulo={informe ? 'El análisis no registró hallazgos' : 'Analiza los cambios locales para consultar los hallazgos'}>
        <button class="b control-vista" disabled={ocupado} onclick={() => ejecutar(() => analizar(false))}>{informe ? 'Volver a analizar' : 'Analizar ahora'}</button>
      </EstadoVacio>
    {/if}
  </Tarjeta>
  {#if informe?.paquetes.length}
    <Tarjeta titulo="Dependencias nuevas o modificadas">
      <ul class="paquetes">
        {#each informe.paquetes as p}
          <li><code>{p.nombre}</code><span>{p.version === 'sin-version-exacta' ? 'Sin versión exacta' : p.version} · {p.ecosistema}</span></li>
        {/each}
      </ul>
    </Tarjeta>
  {/if}
  <ComoFunciona>
    <p>Compara HEAD con los cambios locales, incluidos archivos nuevos. Los valores de posibles secretos quedan ocultos. Los hallazgos críticos y pendientes de revisión detienen el avance automático cuando la comprobación está activa.</p>
    <p>Consultar OSV comparte únicamente el ecosistema, nombre y versión exacta de hasta 100 dependencias. Quimera usa respuestas de las últimas 24 horas. Una respuesta ausente o una versión imprecisa requiere revisión. El análisis manual conserva el ajuste de activación.</p>
    <p>Lee bun.lock de texto, Cargo.lock y package-lock.json o npm-shrinkwrap.json en sus formatos admitidos. Los formatos complejos y los límites excedidos requieren revisión. Hasta 256 archivos, 256 KiB por archivo y 4 MiB de cambios.</p>
  </ComoFunciona>
</PaginaHerramienta>

<style>
  .hallazgo { grid-template-columns:5.5rem minmax(0,1fr); gap:8px; padding:7px 0; }
  li + li { border-top:1px solid var(--linea); }
  .hallazgo strong { align-self:start; font-size:var(--f-sec); }
  [data-nivel='rompe'] { color:var(--rojo); }
  [data-nivel='revisar'] { color:var(--atn); }
  [data-nivel='bien'] { color:var(--ok); }
  small { display:block; color:var(--txt2); }
  .paquetes li { grid-template-columns:minmax(0,1fr) auto; padding:6px 0; }
  .paquetes span { color:var(--txt2); }
</style>
