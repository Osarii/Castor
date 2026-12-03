<script lang="ts">
  import { fade, fly } from 'svelte/transition';
  import Icono from '$lib/ui/Icono.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { cerrarNotificacion, notificacionesNuevas } from './estado.svelte';
  const icono = { exito: 'check', error: 'alerta', advertencia: 'alerta', informacion: 'libro' } as const;
  const nombre = { exito: 'Éxito', error: 'Error', advertencia: 'Aviso', informacion: 'Información' } as const;
  const duracion = () => movimientoReducido() ? 0 : 160;
</script>

<div class="centro-nuevo" aria-label="Notificaciones recientes">
  {#each notificacionesNuevas as aviso (aviso.id)}
    <div class="aviso {aviso.tipo}" role={aviso.tipo === 'error' ? 'alert' : 'status'} aria-live={aviso.tipo === 'error' ? 'assertive' : 'polite'} in:fly={{ y: 8, duration: duracion() }} out:fade={{ duration: duracion() }}>
      <Icono nombre={icono[aviso.tipo]} />
      <span><strong>{nombre[aviso.tipo]}</strong>{aviso.mensaje}</span>
      <button type="button" aria-label="Cerrar notificación" onclick={() => cerrarNotificacion(aviso.id)}><Icono nombre="cerrar" /></button>
    </div>
  {/each}
</div>

<style>
  .centro-nuevo{position:fixed;z-index:90;top:16px;right:16px;display:grid;gap:8px;width:min(360px,calc(100vw - 32px));pointer-events:none}
  .aviso{display:flex;align-items:flex-start;gap:10px;padding:12px;border:1px solid var(--linea2);border-radius:11px;background:color-mix(in srgb,var(--panel) 90%,transparent);color:var(--txt);box-shadow:var(--sombra-menu);backdrop-filter:blur(14px);pointer-events:auto}
  .aviso>span{display:grid;gap:2px;flex:1;min-width:0;font-size:var(--f-sec);line-height:1.45}.aviso strong{font-size:var(--f-sec)}.aviso.exito>:global(.ic){color:var(--ok)}.aviso.error>:global(.ic){color:var(--rojo)}.aviso.advertencia>:global(.ic){color:var(--atn)}.aviso.informacion>:global(.ic){color:var(--pri-t)}
  button{display:grid;place-items:center;width:26px;height:26px;flex:none;border-radius:6px;color:var(--txt2)}button:hover{background:var(--hover);color:var(--txt)}button:focus-visible{outline:2px solid var(--focus-line)}
  @media(prefers-reduced-motion:reduce){.aviso{backdrop-filter:none}}
</style>
