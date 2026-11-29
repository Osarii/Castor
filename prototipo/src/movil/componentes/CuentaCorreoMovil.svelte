<script lang="ts">
  import { onMount } from 'svelte';
  import { supabase } from '$lib/supabase';
  import { authFde, actualizarCorreoEscritorio } from '$lib/estado/authEscritorio.svelte';
  import { datosCorreo } from '$lib/estado/correo';
  import AvisoCorreo from '$lib/modulos/ajustes/AvisoCorreo.svelte';
  import { sesion } from '../estado/sesion.svelte';
  let { abrir }: { abrir: () => void } = $props();

  $effect(() => {
    if (sesion.auth && authFde.usuario?.id === sesion.auth.userId) sesion.auth.correo = authFde.usuario.correo;
  });

  onMount(() => {
    let activo = true;
    const aplicar = (u: import('@supabase/supabase-js').User | null) => {
      if (!activo || !u || u.id !== sesion.auth?.userId) return;
      if (authFde.usuario?.id === u.id) Object.assign(authFde.usuario, datosCorreo(u));
      else authFde.usuario = { id:u.id, nombre:sesion.perfil?.nombre ?? '', esFde:sesion.perfil?.rol === 'fde', ...datosCorreo(u) };
      if (sesion.auth) sesion.auth.correo = u.email ?? '';
    };
    void supabase?.auth.getSession().then(({ data }) => aplicar(data.session?.user ?? null)).catch(() => {});
    const suscripcion = supabase?.auth.onAuthStateChange((_evento, actual) => aplicar(actual?.user ?? null)).data.subscription;
    const volver = () => { if (!document.hidden && authFde.usuario?.correoPendiente) void actualizarCorreoEscritorio(); };
    window.addEventListener('focus', volver);
    document.addEventListener('visibilitychange', volver);
    return () => {
      activo = false;
      suscripcion?.unsubscribe();
      window.removeEventListener('focus', volver);
      document.removeEventListener('visibilitychange', volver);
      authFde.usuario = null;
      authFde.errorCorreo = null;
      authFde.mensajeCorreo = null;
    };
  });
</script>

<AvisoCorreo {abrir} />
