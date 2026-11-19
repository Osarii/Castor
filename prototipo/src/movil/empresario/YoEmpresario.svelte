<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { borrarAudioEmpresario, reiniciarEmpresario } from '../estado/empresario.svelte';
  import { cambiarRolMovil, cerrarSesionMovil, sesion } from '../estado/sesion.svelte';

  let borrado = $state(false);

  function limpiarLocal() {
    borrarAudioEmpresario();
    reiniciarEmpresario();
    borrado = true;
  }
</script>

<div class="yo-emp">
  <section class="movil-card">
    <span class="mono">Cuenta de empresario</span>
    <h1 class="movil-h1">{sesion.usuario?.nombre ?? 'Empresario'}</h1>
    <p class="movil-sub">
      {sesion.usuario?.empresa ?? 'Tu negocio'}
      {#if sesion.usuario?.correo} · {sesion.usuario.correo}{/if}
    </p>
  </section>

  <section class="movil-card priv-card">
    <span class="mono">Privacidad en claro</span>
    <div class="movil-priv" style="margin: 8px 0 10px">
      <Icono nombre="candado" />
      <strong>Sin analíticas. Tu audio no se comparte.</strong>
    </div>
    <ul class="puntos">
      <li><strong>Qué se guarda:</strong> tu resumen y el estado de tu proyecto en este celular.</li>
      <li><strong>Qué se comparte:</strong> nada sin tu permiso; solo el texto que confirmas enviar.</li>
      <li><strong>Cómo borrar:</strong> borra tu audio y tus datos locales en cualquier momento.</li>
    </ul>

    <button type="button" class="movil-sec" style="margin-top:12px" onclick={limpiarLocal}>
      Borrar mis datos de este celular
    </button>
    {#if borrado}
      <p class="ok-txt" role="status">Listo (simulado). Se limpiaron tus datos y audios locales.</p>
    {/if}
  </section>

  <section class="movil-card acc-cuenta">
    <button type="button" class="movil-sec" onclick={cambiarRolMovil}>
      <Icono nombre="qr" />Cambiar de rol (entrar como FDE)
    </button>
    <button type="button" class="btn-salir" onclick={cerrarSesionMovil}>
      Cerrar sesión
    </button>
  </section>
</div>

<style>
  .yo-emp { display: grid; gap: 12px; }
  .puntos {
    margin: 0;
    padding-left: 18px;
    display: grid;
    gap: 6px;
    font-size: 13.5px;
    color: var(--tx-2);
    line-height: 1.45;
  }
  .ok-txt {
    margin: 10px 0 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: rgba(124, 179, 66, 0.16);
    color: var(--ac);
    font-size: 13px;
    text-align: center;
  }
  .acc-cuenta { display: grid; gap: 8px; }
  .btn-salir {
    width: 100%;
    min-height: 46px;
    border-radius: 13px;
    background: rgba(181, 58, 42, 0.12);
    color: #b53a2a;
    border: 1px solid rgba(181, 58, 42, 0.35);
    font-weight: 700;
    font-size: 14px;
  }
  :global([data-theme='dark']) .btn-salir { color: #f08a7e; border-color: rgba(240, 138, 126, 0.4); }
</style>
