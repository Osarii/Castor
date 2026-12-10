<script lang="ts">
  import { entrada, salida, aviso as efectoAviso } from '$lib/ui/movimiento';
  import Icono from '$lib/ui/Icono.svelte';
  import { cerrarNotificacion, notificacionesNuevas } from './estado.svelte';
  const icono = { exito: 'check', error: 'alerta', advertencia: 'alerta', informacion: 'libro' } as const;
  const nombre = { exito: 'Éxito', error: 'Error', advertencia: 'Aviso', informacion: 'Información' } as const;
</script>

<div class="centro-nuevo" aria-label="Notificaciones recientes">
  {#each notificacionesNuevas as aviso (aviso.id)}
    <div class="aviso {aviso.tipo}" in:entrada={efectoAviso} out:salida={{ vars: { opacidad: 0 }, dur: efectoAviso.dur, curva: 'power2.out' }} role={aviso.tipo === 'error' ? 'alert' : 'status'} aria-live={aviso.tipo === 'error' ? 'assertive' : 'polite'}>
      <Icono nombre={icono[aviso.tipo]} />
      <span><strong>{nombre[aviso.tipo]}</strong>{aviso.mensaje}</span>
      <button type="button" aria-label="Cerrar notificación" onclick={() => cerrarNotificacion(aviso.id)}><Icono nombre="cerrar" /></button>
    </div>
  {/each}
</div>

<style>
  .centro-nuevo{position:fixed;z-index:90;top:16px;right:16px;display:grid;gap:8px;width:min(360px,calc(100vw - 32px));pointer-events:none}
  .aviso{display:flex;align-items:flex-start;gap:10px;padding:12px;border:1px solid var(--linea2);border-radius:11px;background:var(--panel);color:var(--txt);box-shadow:var(--sombra-flotante); pointer-events:auto}
  .aviso>span{display:grid;gap:2px;flex:1;min-width:0;font-size:var(--f-sec);line-height:1.45}.aviso strong{font-size:var(--f-sec)}.aviso.exito>:global(.ic){color:var(--ok)}.aviso.error>:global(.ic){color:var(--rojo)}.aviso.advertencia>:global(.ic){color:var(--atn)}.aviso.informacion>:global(.ic){color:var(--traza-en-curso)}
  button{display:grid;place-items:center;width:26px;height:26px;flex:none;border-radius:6px;color:var(--txt2)}button:hover{background:var(--hover);color:var(--txt)}button:focus-visible{outline:2px solid var(--focus-line)}

</style>
