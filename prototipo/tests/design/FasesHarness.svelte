<script lang="ts">
  // Ensayo de Fases: usa los datos de Hoy. ?vacio=1, ?varias=1. `cambiar('trabaja' | 'alerta' | 'lista')` mueve de estado el primer proyecto.
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import { chats, proyectos, tareasUI } from '../../src/lib/estado';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import { objetivosEjemplo, portada, proyectosEjemplo, tema } from './hoyFixture';

  const consulta = new URLSearchParams(location.search);
  const varias = consulta.has('varias');
  iniciarAccesibilidad();
  document.documentElement.dataset.theme = tema;
  authFde.usuario = { id: 'u', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = consulta.has('vacio') ? [] : varias ? [...proyectosEjemplo, { ...proyectosEjemplo[0], id: 'nuevo', nombre: 'Proyecto sin plan' }] : proyectosEjemplo;
  proyectos.cargado = true;
  tareasUI.objetivos = objetivosEjemplo;
  tareasUI.cargado = true;
  for (const [i, p] of proyectosEjemplo.entries()) {
    const ids = varias && i === 1 ? [1, 2] : varias && i === 2 ? [] : [i];
    chats.porProyecto[p.id] = { proyectoId: p.id, creadoEn: '', actualizadoEn: '', mensajes: ids.map(n => ({ id: `m${n}`, rol: 'asistente', texto: '', creadoEn: '', objetivoId: objetivosEjemplo[n].id })) } as typeof chats.porProyecto[string];
  }

  function cambiar(a: 'trabaja' | 'alerta' | 'lista') {
    const resumen = portada.proyectos[0], objetivo = objetivosEjemplo[0], n = resumen.fase_actual!;
    const fase = a === 'trabaja' ? 'en_curso' : a === 'alerta' ? 'fallida' : 'verificada';
    objetivo.tareas = objetivo.tareas.map((t, i) => i === n || a === 'lista' ? { ...t, estado: fase } : t);
    resumen.fases = resumen.fases.map((f, i) => i === n || a === 'lista' ? { ...f, estado: a === 'trabaja' ? 'en_curso' : a === 'alerta' ? 'atencion' : 'verificada' } : f);
    objetivo.estado = a === 'lista' ? 'verificado' : 'en_curso';
    resumen.estado = a === 'trabaja' ? 'trabajando' : a === 'alerta' ? 'atencion' : 'terminado';
    resumen.agente = a === 'trabaja' ? 'Codex' : undefined;
    resumen.aviso = a === 'alerta' ? { fase: `fase-${n + 1}`, titulo: 'La auditoría no terminó', detalle: 'Claude se quedó sin cuota a mitad de la revisión.' } : undefined;
    resumen.acciones = a === 'trabaja' ? [{ accion: 'pausar', usa_cuota: false }] : a === 'alerta' ? [{ accion: 'volver_a_auditar', fase: `fase-${n + 1}`, usa_cuota: true }] : [];
    tareasUI.objetivos = [...objetivosEjemplo];
  }
  Object.assign(window, { cambiar });
  usarNavegacion().irSeccion('fases-proyecto');
</script>

<div class="app-shell"><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
