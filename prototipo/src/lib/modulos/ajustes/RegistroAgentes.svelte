<script lang="ts">
  import AgentePersonalizado from './AgentePersonalizado.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { consultarRegistro, type EstadoAgente } from '$lib/servicios/registroAgentes';

  let agentes = $state<EstadoAgente[]>([]);
  let cargando = $state(false);
  let error = $state('');
  const sesiones: Record<string, string> = {
    sesion_activa: 'Activa', sin_sesion: 'Sin iniciar', no_comprobable: 'Sin comprobar',
    no_instalado: '—', error_de_ejecucion: 'Error al consultar',
  };

  async function cargar() {
    cargando = true; error = '';
    try { agentes = await consultarRegistro(); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { cargando = false; }
  }
  $effect(() => { void cargar(); });
</script>

<Tarjeta titulo="Registro de agentes">
  {#if cargando}<p role="status">Detectando agentes…</p>
  {:else if error}<p role="alert">{error} <button class="control-vista" onclick={cargar}>Reintentar</button></p>
  {:else}
    <div class="tabla">
      <table aria-label="Agentes disponibles">
        <thead><tr><th>Agente</th><th>Instalación</th><th>Sesión</th><th>Capacidades en Quimera</th></tr></thead>
        <tbody>
          {#each agentes as agente (agente.id)}
            <tr>
              <th scope="row">{agente.nombre}</th>
              <td>{agente.api ? 'Servicio API' : agente.instalado ? 'Detectada' : 'Ausente'}</td>
              <td>{sesiones[agente.estado_sesion] ?? agente.estado_sesion}</td>
              <td>{#if agente.sandbox}
                {agente.lee ? 'Lectura' : ''}{agente.escribe ? ', escritura' : ''}{agente.recibos ? ', uso' : ''} · Aislado
              {:else if agente.api}Planificación, revisión y uso{:else if agente.id === 'ollama'}Planificación local y uso{:else if agente.id === 'personalizado' && agente.instalado}Terminal interactiva{:else}Integración pendiente{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <button class="control-vista" onclick={cargar}>Volver a detectar</button>
  {/if}
  <AgentePersonalizado alGuardar={cargar} />
</Tarjeta>

<style>
  .tabla { overflow:auto; margin-bottom:8px; }
  table { width:100%; border-collapse:collapse; text-align:left; font-size:.8125rem; }
  :is(th, td) { padding:7px 8px 7px 0; border-bottom:1px solid var(--linea); }
  thead { color:var(--txt2); }
</style>
