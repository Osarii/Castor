<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  let { repo, ocupado, reintentar }: { repo: string; ocupado: boolean; reintentar?: () => void } = $props();
  let estado = $state<{ estado: string; paquetes: number; causa?: string | null; omitidas?: string[]; fases?: string[] } | null>(null);
  $effect(() => {
    const ruta = repo;
    const activo = ocupado;
    let vigente = true;
    async function leer() {
      try {
        const res = await invoke<NonNullable<typeof estado>>('instalacion_stack_estado', { repo: ruta });
        if (vigente) estado = res;
      } catch { /* La planificación conserva el error del comando principal. */ }
    }
    void leer();
    const reloj = activo ? setInterval(() => void leer(), 300) : undefined;
    return () => { vigente = false; if (reloj) clearInterval(reloj); };
  });
</script>

{#if estado?.estado}
  <section class="instalacion" aria-label="Instalación de dependencias del stack" aria-live="polite">
    <strong>Dependencias del stack</strong>
    {#if estado.omitidas?.length}<p role="alert">No se instalan estas librerías de Rust porque el proyecto no tiene Cargo.toml: {estado.omitidas.join(', ')}.</p>{/if}
    {#if estado.estado === 'instalando'}<p>Instalando dependencias del stack…</p>
    {:else if estado.estado === 'listo'}<p>Listo · {estado.paquetes} paquetes</p>
    {:else}<p role="alert">{estado.causa}</p>
      {#if estado.fases?.length}<p>Las fases quedaron guardadas. Reintentar solo instala; no vuelve a consultar al agente.</p>
        <ol aria-label="Fases guardadas">{#each estado.fases as titulo, i (i)}<li>{titulo}</li>{/each}</ol>{/if}
      {#if reintentar}<button class="control-vista" disabled={ocupado} onclick={reintentar}>Reintentar instalación</button>{/if}{/if}
  </section>
{/if}

<style>
  .instalacion { border-bottom:1px solid var(--linea); padding:3px 4px; display:grid; gap:8px; color:var(--txt2); }
  strong { color:var(--txt); font-size:12px; } p, ol { margin:0; font-size:12px; } ol { padding-left:18px; }
</style>
