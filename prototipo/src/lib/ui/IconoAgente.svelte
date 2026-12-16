<script lang="ts">
  import { resolverAgenteIcono } from './iconoAgenteModelo';

  let {
    agente,
    tamano = 16,
    clase = '',
  }: {
    agente?: string | null;
    tamano?: number;
    clase?: string;
  } = $props();

  const clave = $derived(resolverAgenteIcono(agente));
</script>

{#if clave === 'codex'}
  <svg
    class="ic-agente {clase}"
    width={tamano}
    height={tamano}
    viewBox="-1.6 -1.6 27.2 27.2"
    fill="none"
    aria-hidden="true"
    focusable="false"
    data-agente-icono="codex"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path
      fill="currentColor"
      fill-rule="evenodd"
      d="M9.205 8.658v-2.26c0-.19.072-.333.238-.428l4.543-2.616c.619-.357 1.356-.523 2.117-.523 2.854 0 4.662 2.212 4.662 4.566 0 .167 0 .357-.024.547l-4.71-2.759a.8.8 0 0 0-.856 0zm10.609 8.8V12.06c0-.333-.143-.57-.429-.737l-5.97-3.473 1.95-1.118a.43.43 0 0 1 .476 0l4.543 2.617c1.309.76 2.189 2.378 2.189 3.948 0 1.808-1.07 3.473-2.76 4.163zM7.802 12.703l-1.95-1.142a.45.45 0 0 1-.239-.428V5.899c0-2.545 1.95-4.472 4.591-4.472 1 0 1.927.333 2.712.928L8.23 5.067c-.285.166-.428.404-.428.737zM12 15.128l-2.795-1.57v-3.33L12 8.658l2.795 1.57v3.33zm1.796 7.23c-1 0-1.927-.332-2.712-.927l4.686-2.712c.285-.166.428-.404.428-.737v-6.898l1.974 1.142c.167.095.238.238.238.428v5.233c0 2.545-1.974 4.472-4.614 4.472zm-5.637-5.303-4.544-2.617c-1.308-.761-2.188-2.378-2.188-3.948A4.48 4.48 0 0 1 4.21 6.327v5.423c0 .333.143.571.428.738l5.947 3.449-1.95 1.118a.43.43 0 0 1-.476 0m-.262 3.9c-2.688 0-4.662-2.021-4.662-4.519 0-.19.024-.38.047-.57l4.686 2.71a.79.79 0 0 0 .856 0l5.97-3.448v2.26c0 .19-.07.333-.237.428l-4.543 2.616c-.619.357-1.356.523-2.117.523m5.899 2.83a5.95 5.95 0 0 0 5.827-4.756C22.287 18.339 24 15.84 24 13.296c0-1.665-.713-3.282-1.998-4.448.119-.5.19-.999.19-1.498 0-3.401-2.759-5.947-5.946-5.947a5.7 5.7 0 0 0-1.88.31A5.96 5.96 0 0 0 10.205 0a5.95 5.95 0 0 0-5.827 4.757C1.713 5.447 0 7.945 0 10.49c0 1.666.713 3.283 1.998 4.448-.119.5-.19 1-.19 1.499 0 3.401 2.759 5.946 5.946 5.946.642 0 1.26-.095 1.88-.309a5.96 5.96 0 0 0 4.162 1.713z"
    />
  </svg>
  <!-- Marca de OpenAI / Codex -->
{:else if clave === 'claude'}
  <svg
    class="ic-agente {clase}"
    width={tamano}
    height={tamano}
    viewBox="-2.45 -3.35 40 40"
    fill="none"
    aria-hidden="true"
    focusable="false"
    data-agente-icono="claude"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path
      fill="currentColor"
      d="M6.3 21.3 12.6 17.7 12.7 17.3 3.9 16.9 1.5 16.5.2 15.6 0 14.9l.6-.5 12.4 1.2-9.8-7-.9-1.1-.2-1.3.9-1 1.2.1 9.9 7.5.3-.2-5.6-10-.4-1.8.5-.8 1.5.2.7.7 5 10.4.6 2h.2l.7-12.1.5-1.5 1-.6 1 .5.5 1-.5 3-1.5 7.8h.3l6-7.8 2-1.7 1.4.1 1 1.5-.5 1.5-5.2 6.8-1 1.8.4.1 9.8-2 1.2.5.1.6-.5 1.1-10.9 2.5.1.1 10.2 1.1 1.5.9.6.9-.1.7-1.7.8-11.3-2.7-.2.1 8.4 8.1.2.9-.4.7-.6-.1-8.5-6.9h-.2l5.2 8.2.2 1.5-.3.6-.9.3-1-.2-5.4-8.3-.2.1-1 10-.4.6-1 .4-.8-.6-.4-1 .8-3.5.9-6.4-.2-.1-7.5 10-.6.3-1-.5.1-1 7.3-9.7-.1-.2-8.7 6.6-1.6.2-.7-.7.1-1Z"
    />
  </svg>
  <!-- Marca de Claude (Anthropic) -->
{:else if clave === 'antigravity'}
  <svg
    class="ic-agente {clase}"
    width={tamano}
    height={tamano}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    focusable="false"
    data-agente-icono="antigravity"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path
      fill="currentColor"
      d="M12 2.5C14.4 2.5 15.8 4.2 17 7.2C18.3 10.6 19.6 15 21.3 18.6C22 19.9 21.2 21.3 19.7 21.3C18.4 21.3 17.3 20.4 16.5 18.8C15.4 16.4 14.2 8 12 8C9.8 8 8.6 16.4 7.5 18.8C6.7 20.4 5.6 21.3 4.3 21.3C2.8 21.3 2 19.9 2.7 18.6C4.4 15 5.7 10.6 7 7.2C8.2 4.2 9.6 2.5 12 2.5Z"
    />
  </svg>
  <!-- Marca de Google Antigravity -->
{:else}
  <svg
    class="ic-agente {clase}"
    width={tamano}
    height={tamano}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    focusable="false"
    data-agente-icono="generico"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path
      d="M12 7V4H9"
      stroke="currentColor"
      stroke-width="1.75"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <rect
      x="4"
      y="7"
      width="16"
      height="12"
      rx="2.5"
      stroke="currentColor"
      stroke-width="1.75"
    />
    <path
      d="M9.5 12.5v1.5M14.5 12.5v1.5"
      stroke="currentColor"
      stroke-width="1.75"
      stroke-linecap="round"
    />
  </svg>
  <!-- Ícono genérico para proveedor desconocido -->
{/if}

<style>
  .ic-agente {
    display: inline-block;
    flex: none;
    vertical-align: middle;
    color: inherit;
  }
</style>
