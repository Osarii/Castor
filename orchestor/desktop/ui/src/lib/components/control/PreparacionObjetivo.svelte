<script>
  import { objetivos } from '../../api.js';

  let { objetivo, ocupado, ejecutar } = $props();
  let diagnostico = $state(null);
  let comprobacion = $state('continuidad');
  let aprobada = $state('si');
  let notas = $state('');
  const comprobaciones = {
    continuidad: 'La misión continúa al cerrar el cliente',
    recuperacion: 'El reinicio conserva los intentos y la evidencia',
    sustitucion: 'El motor cambia al implementador autorizado',
    paralelismo: 'Dos proyectos avanzan sin compartir su ejecución',
  };
  const estadoSesion = {
    no_instalado: 'CLI ausente',
    sesion_activa: 'Sesión activa',
    sin_sesion: 'Requiere iniciar sesión',
    error_de_ejecucion: 'No se pudo ejecutar la comprobación. Revise los permisos',
    no_comprobable: 'Verificar sesión manualmente',
  };
  const nombres = { claude: 'Claude', codex: 'Codex', antigravity: 'Antigravity' };
  function registrar(event) {
    event.preventDefault();
    ejecutar(async () => {
      await objetivos('registrar_validacion_host', {
        id: objetivo.id,
        observacion: { comprobacion, aprobada: aprobada === 'si', notas },
      });
      notas = '';
    });
  }
</script>

<details>
  <summary>Validar objetivo en el host</summary>
  <button type="button" disabled={ocupado} onclick={() => ejecutar(async () => {
    diagnostico = await objetivos('comprobar_plan_host', { id: objetivo.id });
  })}>Comprobar proveedores del plan</button>
  {#if diagnostico}
    <ul aria-live="polite">
      {#each diagnostico.proveedores as p (p.proveedor)}
        <li>{nombres[p.proveedor] ?? p.proveedor} · {estadoSesion[p.estado] ?? estadoSesion.no_comprobable}</li>
      {/each}
    </ul>
    {#if diagnostico.espera_turno}<p>Al menos un proyecto debe esperar a que el motor libere su turno.</p>{/if}
  {/if}
  <p>Ejecute la prueba en el host con las CLI del plan y registre el resultado observado. Puede incluir el identificador de una misión como referencia.</p>
  <form onsubmit={registrar}>
    <label>Comprobación
      <select bind:value={comprobacion}>
        {#each Object.entries(comprobaciones) as [id, texto] (id)}<option value={id}>{texto}</option>{/each}
      </select>
    </label>
    <label>Resultado
      <select bind:value={aprobada}><option value="si">Superada</option><option value="no">Pendiente o fallida</option></select>
    </label>
    <label>Observación<textarea bind:value={notas} required maxlength="1000" rows="2"></textarea></label>
    <button type="submit" disabled={ocupado}>Registrar observación</button>
  </form>
  {#if objetivo.observaciones_host?.length}
    <ol aria-label="Observaciones registradas por el operador">
      {#each objetivo.observaciones_host as item}
        <li><time datetime={item.fecha}>{item.fecha}</time> · {comprobaciones[item.comprobacion]} · {item.aprobada ? 'Superada' : 'Pendiente o fallida'}<p>{item.notas}</p></li>
      {/each}
    </ol>
  {/if}
</details>

<style>
  details { border:1px solid color-mix(in srgb,currentColor 25%,transparent); padding:1rem; border-radius:.6rem; }
  summary { margin-bottom:.5rem; }
  form, label { display:grid; gap:.5rem; }
  form { margin-block:1rem; gap:1rem; }
  textarea, select { width:100%; padding:.5rem; border:1px solid currentColor; border-radius:.4rem; color:inherit; background:transparent; }
  select option { color:CanvasText; background:Canvas; }
  button { padding:.5rem .75rem; }
  :focus-visible { outline:2px solid currentColor; outline-offset:3px; }
</style>
