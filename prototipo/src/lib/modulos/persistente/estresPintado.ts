import { chats } from '$lib/estado/chats.svelte';
import { irTarea } from '$lib/estado/navegacion.svelte';
import { proyectos } from '$lib/estado/proyectos.svelte';
import { recibirObjetivos } from '$lib/estado/tareas.svelte';
import { mapearProyecto } from '$lib/servicios/tauri/mapeo';
import { idProyectoEstres, objetivosEstres } from './estresPintadoModelo';

export function iniciarEstresPintado() {
  const objetivos = objetivosEstres(0);
  proyectos.lista = ['Prueba de pintado', 'Proyecto en reposo', 'Otro proyecto de prueba'].map((nombre, i) =>
    mapearProyecto({ id: i ? `${idProyectoEstres}-${i}` : idProyectoEstres, nombre, dispositivo: 'Este equipo' }));
  proyectos.cargado = true;
  chats.porProyecto[idProyectoEstres] = {
    proyectoId: idProyectoEstres, objetivoActivoId: objetivos[0].id, mensajes: [],
    creadoEn: objetivos[0].creado_en, actualizadoEn: objetivos[0].creado_en,
  };
  recibirObjetivos(objetivos, true);
  irTarea(idProyectoEstres, objetivos[0].id, 'fases');
  let evento = 0;
  const ciclo = setInterval(() => {
    if (document.hidden) return;
    for (let i = 0; i < 4; i++) recibirObjetivos(objetivosEstres(++evento));
  }, 20);
  return () => clearInterval(ciclo);
}
