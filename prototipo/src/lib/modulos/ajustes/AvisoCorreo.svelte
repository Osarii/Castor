<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { tomarAvisoCorreo } from '$lib/estado/correo';
  let { abrir, integrado = false }: { abrir: () => void; integrado?: boolean } = $props();
  let visible = $state(false);
  $effect(() => {
    const u = authFde.usuario;
    visible = false;
    if (!u || u.correoPendiente || (u.correo && u.correo !== u.correoGithub)) return;
    let almacenamiento: Storage | undefined;
    try { almacenamiento = localStorage; } catch { /* Se recuerda en memoria. */ }
    visible = tomarAvisoCorreo(u.id, almacenamiento);
  });
</script>

{#if visible}
  <aside transition:suave|global class:integrado aria-label="Correo de tu cuenta">
    <p>Puedes vincular o revisar tu correo en Cuenta.</p>
    <div>
      <button type="button" class="b" onclick={() => { visible = false; abrir(); }}>Revisar mi correo</button>
      <button type="button" class="b fantasma" onclick={() => visible = false}>Ahora no</button>
    </div>
  </aside>
{/if}

<style>
  aside { position:fixed; right:16px; bottom:var(--borde-barra-inferior,72px); z-index:45; width:min(360px,calc(100vw - 32px)); padding:16px; background:var(--panel); color:var(--txt); border:1px solid var(--linea2); border-radius:var(--r-panel); }
  p { margin:0 0 12px; font-size:var(--f-sec); line-height:1.5; }
  aside.integrado { position:static; width:100%; }
  div { display:flex; flex-wrap:wrap; gap:8px; }
  button { min-height:44px; }
</style>
