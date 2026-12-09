<script module lang="ts">
  import type { NombreIcono } from '$lib/iconos';
  export type Metrica = { etiqueta: string; valor: number | string; progreso?: number };
  export type FilaPortada = { id: string; titulo: string; detalle?: string; icono?: NombreIcono; identificador?: string; abrir?: (e: MouseEvent) => void };
  export type AvisoPortada = { titulo: string; detalle?: string; error?: boolean; accion?: string; abrir?: (e: MouseEvent) => void };
</script>

<script lang="ts">
  import { getContext, untrack, type Snippet } from 'svelte';
  import Icono from './Icono.svelte';
  import EstadoVacio from './EstadoVacio.svelte';
  import { alternarMovimiento, duraciones, progreso, momento, contar } from './movimiento';

  let { titulo, subtitulo, metricas = [], filas = [], tituloFilas = 'Recientes', aviso, icono = 'panel',
    vacio, accionVacia, accionAviso, children, conEntrada = true }: {
    titulo?: string; subtitulo?: string; metricas?: readonly Metrica[]; filas?: readonly FilaPortada[]; tituloFilas?: string;
    aviso?: AvisoPortada; icono?: NombreIcono; vacio?: string; accionVacia?: Snippet; accionAviso?: Snippet; children?: Snippet; conEntrada?: boolean;
  } = $props();
  const tomarEntrada = getContext<(() => boolean) | undefined>('quimera:entrada-portada');
  const entradaMarco = getContext<(() => boolean) | undefined>('quimera:movimiento-de-entrada');
  const entradaNumeros = untrack(() => !!titulo && (tomarEntrada?.() ?? true) && conEntrada && (entradaMarco?.() ?? true));
  const avances = new Map<string, number>();
  const formato = new Intl.NumberFormat('es-CR');
</script>

<section class="portada-app" class:solo={!titulo} aria-label={titulo} use:momento={{ habilitado: entradaNumeros, soloCapas: true }}>
  {#if titulo}
    <header data-momento-cabecera>
      <h2>{titulo}</h2>
      {#if subtitulo}<p data-subtitulo>{subtitulo}</p>{/if}
    </header>
  {/if}
  <div class="bloques" class:sin-datos={!aviso && !metricas.length && !filas.length && !children} data-momento-contenido>
    {#if aviso}
      <div class="aviso" class:error={aviso.error}>
        <Icono nombre="alerta" />
        <div><strong>{aviso.titulo}</strong>{#if aviso.detalle}<p>{aviso.detalle}</p>{/if}</div>
        {#if accionAviso}{@render accionAviso()}{:else if aviso.accion && aviso.abrir}<button class="control-vista" onclick={aviso.abrir}>{aviso.accion}</button>{/if}
      </div>
    {/if}
    {#if metricas.length}
      <dl class="metricas">
        {#each metricas as metrica (metrica.etiqueta)}
          <div class="metrica">
            <dt>{metrica.etiqueta}</dt>
            <dd>
              {#if typeof metrica.valor === 'number'}
                <span aria-hidden="true" use:contar={{ valor: metrica.valor, entrada: entradaNumeros }}></span><span class="solo-lectores">{formato.format(metrica.valor)}</span>
              {:else}{metrica.valor}{/if}
            </dd>
            {#if metrica.progreso !== undefined}
              <div class="pista" aria-hidden="true"><span use:progreso={{ valor: metrica.progreso, id: metrica.etiqueta, valores: avances, entrada: entradaNumeros }}></span></div>
            {/if}
          </div>
        {/each}
      </dl>
    {/if}
    {#if filas.length}
      <section class="recientes" aria-label={tituloFilas}>
        <h3>{tituloFilas}</h3>
        <ul>
          {#each filas as fila (fila.id)}
            <li>
              {#snippet cuerpo()}
                {#if fila.icono}<Icono nombre={fila.icono} />{/if}
                <span>{fila.titulo}</span>{#if fila.detalle}<small>{fila.detalle}</small>{/if}
                {#if fila.identificador}<code class="identificador" title={fila.identificador}>{fila.identificador.slice(0, 8)}</code>{/if}
              {/snippet}
              {#if fila.abrir}<button class="fila" data-registro-portada={fila.id} onclick={fila.abrir}>{@render cuerpo()}<Icono nombre="sig" /></button>
              {:else}<div class="fila">{@render cuerpo()}</div>{/if}
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    {@render children?.()}
    {#if !aviso && !metricas.length && !filas.length && !children && vacio}
      <div class="centro-vacio" in:alternarMovimiento={{ vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => entradaNumeros }}>
        <EstadoVacio {icono} titulo={vacio}>{@render accionVacia?.()}</EstadoVacio>
      </div>
    {/if}
  </div>
</section>

<style>
  .portada-app { display:flex; flex:1; flex-direction:column; gap:12px; min-height:0; overflow:auto; padding:var(--espacio-vista); }
  .solo { padding:0; overflow:visible; }
  h2 { margin:0; font-size:var(--f-vista); font-weight:600; }
  p { margin:0; color:var(--txt3); font-size:var(--f-sec); }
  .bloques { display:grid; align-content:start; gap:12px; }
  .sin-datos { flex:1; align-content:stretch; }
  .centro-vacio { display:grid; place-items:center; }
  .metricas { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(112px,100%),1fr)); gap:8px; margin:0; }
  .metrica,.recientes,.aviso { min-width:0; border:1px solid var(--linea); border-radius:var(--r-tarjeta); background:var(--tarjeta-vidrio); box-shadow:var(--sombra-tarjeta); }
  .metrica { padding:8px 10px; }
  dt { font-size:var(--f-etiqueta); color:var(--txt3); }
  dd { margin:0; font-size:24px; line-height:1.25; font-weight:600; font-variant-numeric:tabular-nums; overflow-wrap:anywhere; }
  .pista { margin-block-start:6px; height:4px; border-radius:4px; background:var(--linea); overflow:hidden; }
  .pista span { display:block; height:100%; background:var(--progreso-tinta); transform-origin:left; }
  .aviso { display:flex; align-items:center; gap:8px; padding:8px 10px; --senal:var(--atn); border-color:color-mix(in srgb,var(--senal) 45%,transparent); background:var(--atnf); color:var(--senal); }
  .aviso.error { --senal:var(--rojo); background:var(--rojof); }
  .aviso div { flex:1; }
  .aviso button { min-height:var(--h-accion-tarjeta); }
  h3 { margin:8px 10px 4px; font-size:var(--f-sec); font-weight:600; }
  ul { list-style:none; padding:0; margin:0; }
  li + li { border-top:1px solid var(--linea); }
  .fila { display:flex; align-items:center; gap:8px; min-height:32px; width:100%; padding:4px 10px; text-align:start; }
  button.fila:hover { background:var(--hover); }
  .fila span { flex:1; min-width:0; overflow-wrap:anywhere; }
  .fila small { color:var(--txt3); font-size:var(--f-etiqueta); text-align:end; }
  .identificador { color:var(--txt3); font:var(--f-etiqueta) var(--mono); }
  .solo-lectores { position:absolute; width:1px; height:1px; padding:0; clip-path:inset(50%); overflow:hidden; white-space:nowrap; }
</style>
