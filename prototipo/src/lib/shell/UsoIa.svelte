<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import Icono from '$lib/ui/Icono.svelte';
  import Portal from '$lib/ui/Portal.svelte';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  import { nombreVentana, porcentaje, reinicio, type GrupoUso, type LimitesUso } from './usoIa';

  let grupos = $state<GrupoUso[]>([
    { name: 'Codex' },
    { name: 'Claude' },
    { name: 'Antigravity · Gemini' },
    { name: 'Antigravity · Claude y GPT' }
  ]);
  const iconos = ['codex', 'claude', 'antigravity-gemini', 'antigravity-mixto'] as const;
  let cargando = $state(false);
  let abierto = $state(false);
  let actualizado = $state(0);
  let ultimoIntento = 0;
  let ahora = $state(Date.now());
  let boton = $state<HTMLButtonElement>();

  async function actualizar() {
    if (cargando || document.visibilityState !== 'visible' || !boton?.getClientRects().length) return;
    cargando = true;
    ultimoIntento = Date.now();
    const resultados = await Promise.allSettled([
      invoke<LimitesUso>('limites_codex'),
      invoke<GrupoUso>('uso_claude'),
      invoke<GrupoUso[]>('uso_antigravity')
    ]);
    const [codex, claude, agy] = resultados;
    // Mismo orden que las tarjetas: Codex, Claude y los dos grupos de Antigravity.
    const datos: (LimitesUso | undefined)[] = [
      codex.status === 'fulfilled' ? codex.value : undefined,
      claude.status === 'fulfilled' ? claude.value : undefined,
      ...(agy.status === 'fulfilled' ? agy.value : []),
    ];
    grupos = grupos.map((grupo, i) => ({ ...grupo, primary: datos[i]?.primary ?? null, secondary: datos[i]?.secondary ?? null }));
    actualizado = Date.now();
    ahora = actualizado;
    cargando = false;
  }
  function abrir() {
    abierto = true;
    ahora = Date.now();
    if (!ultimoIntento || ahora - ultimoIntento >= 300_000) void actualizar();
  }
  function cerrar() { abierto = false; }
</script>

<button bind:this={boton} class="isla" title="Ver uso, cuotas y reinicios" aria-haspopup="dialog" aria-expanded={abierto} onclick={abrir}>
  <Icono nombre="onda" /><span>Uso de IA</span>
</button>

{#if abierto}
  <Portal>
    <button class="fuera" aria-label="Cerrar uso de IA" tabindex="-1" onclick={cerrar}></button>
    <div class="detalle" role="dialog" aria-label="Uso de IA" aria-modal="true" tabindex="-1" use:focoDialogo={cerrar}>
      <header><h2>Uso de IA</h2><button class="actualizar" onclick={cerrar}>Cerrar</button><button class="actualizar" disabled={cargando} onclick={() => void actualizar()}>{cargando ? 'Actualizando…' : 'Actualizar'}</button></header>
      <div class="tarjetas">
        {#each grupos as grupo, i}
          {@const valor = porcentaje(grupo.primary)}
          <section class="tarjeta" aria-label={grupo.name}>
            <div class="fila"><span class="marca grande"><IconoIa proveedor={iconos[i]} tamano={24} /></span><div><h3>{grupo.name}</h3><small>{nombreVentana(grupo.primary)}</small></div><strong>{valor == null ? 'Sin dato' : `${valor}%`}</strong></div>
            <div class="barra" role="meter" aria-label={`Cuota usada de ${grupo.name}`} aria-valuemin="0" aria-valuemax="100" aria-valuenow={valor ?? undefined}><span style:width={`${valor ?? 0}%`}></span></div>
            <div class="pie"><span>{valor == null ? 'Cuota no disponible' : 'usado de la cuota'}</span><span>{reinicio(grupo.primary) ? `Reinicia ${reinicio(grupo.primary)}` : 'Reinicio sin dato'}</span></div>
            {#if grupo.secondary}
              {@const semanal = porcentaje(grupo.secondary)}
              <div class="semana"><span>Semanal</span><strong>{semanal == null ? 'Sin dato' : `${semanal}% usado`}</strong></div>
              <div class="barra secundaria" role="meter" aria-label={`Cuota semanal usada de ${grupo.name}`} aria-valuemin="0" aria-valuemax="100" aria-valuenow={semanal ?? undefined}><span style:width={`${semanal ?? 0}%`}></span></div>
              {#if reinicio(grupo.secondary)}<div class="pie"><span>Reinicia {reinicio(grupo.secondary)}</span></div>{/if}
            {/if}
          </section>
        {/each}
      </div>
      <footer>{#if actualizado}Actualizado hace {Math.floor((ahora - actualizado) / 60_000)} min{:else if cargando}Consultando cuotas…{:else}Sin actualización{/if}</footer>
    </div>
  </Portal>
{/if}

<style>
  .isla{display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:6px;min-width:0;min-height:2.75rem;padding:8px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--panel);color:var(--txt);font-size:var(--f-sec)}
  .isla:hover,.isla:focus-visible,.actualizar:hover{background:var(--hover)}
  .isla :global(.ic){width:1rem;height:1rem;flex:none}
  .marca{display:grid;place-items:center;width:19px;height:19px;flex:none;border-radius:6px;background:var(--panel-2);color:var(--txt)}
  .fuera{position:fixed;inset:0;width:100%;height:100%;cursor:default;background:transparent}
  .detalle{position:fixed;bottom:var(--borde-barra-inferior,72px);left:50%;transform:translateX(-50%);width:min(480px,calc(100vw - 24px));max-height:calc(100dvh - var(--borde-barra-superior,72px) - var(--borde-barra-inferior,72px));overflow:auto;padding:16px;border:1px solid var(--linea2);border-radius:16px;background:var(--panel);color:var(--txt);box-shadow:var(--sombra-menu);font-size:var(--f-sec)}
  header,.fila,.semana,.pie{display:flex;align-items:center;gap:10px}header{justify-content:space-between;flex-wrap:wrap;margin-bottom:14px}h2,h3{margin:0}h2{font-size:1.125rem;flex:1}h3{font-size:.875rem}
  .actualizar{min-height:2.75rem;padding:6px 10px;border:1px solid var(--linea2);border-radius:8px;color:var(--txt)}.actualizar:disabled{opacity:.6}
  button:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
  .tarjetas{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:9px}.tarjeta{min-width:0;padding:12px;border:1px solid var(--linea);border-radius:12px;background:var(--campo)}
  .grande{width:30px;height:30px;font-size:1rem}.fila>div{display:grid;gap:1px;min-width:0}.fila small,.pie,footer,.semana{color:var(--txt2)}.fila small{font-size:.7rem}.fila strong{margin-left:auto;font-size:1rem;font-variant-numeric:tabular-nums;white-space:nowrap}
  .barra{height:6px;margin:11px 0 5px;border-radius:99px;background:var(--linea2);overflow:hidden}.barra span{display:block;height:100%;border-radius:inherit;background:var(--pri-t)}.barra.secundaria{margin:6px 0 5px}.barra.secundaria span{background:var(--azul-texto)}
  .pie{justify-content:space-between;flex-wrap:wrap;font-size:.68rem}.semana{justify-content:space-between;border-top:1px solid var(--linea);margin-top:11px;padding-top:9px;font-size:.75rem}.semana strong{color:var(--txt);font-variant-numeric:tabular-nums}footer{margin-top:12px;font-size:.75rem}
  @media(max-width:450px){.tarjetas{grid-template-columns:1fr}}
</style>
