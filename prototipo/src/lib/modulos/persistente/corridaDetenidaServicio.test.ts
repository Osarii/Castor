import { expect, spyOn, test } from 'bun:test';
import { servicioObjetivos, type ObjetivoPersistente } from '$lib/servicios/objetivos';
import { servicioCorridaDetenida } from './corridaDetenidaServicio';

test('los botones reanudan y descartan y propagan sus errores', async () => {
  const resultado = { id: 'objetivo' } as ObjetivoPersistente;
  const reanudar = spyOn(servicioObjetivos, 'reanudarFase').mockResolvedValue(resultado);
  const descartar = spyOn(servicioObjetivos, 'descartarTarea').mockRejectedValue(new Error('No se pudo cancelar'));
  try {
    expect(await servicioCorridaDetenida.reanudar('objetivo', 'fase')).toBe(resultado);
    expect(reanudar).toHaveBeenCalledWith('objetivo', 'fase');
    await expect(servicioCorridaDetenida.cancelar('objetivo', 'fase')).rejects.toThrow('No se pudo cancelar');
    expect(descartar).toHaveBeenCalledWith('objetivo', 'fase');
  } finally { reanudar.mockRestore(); descartar.mockRestore(); }
});

test('Reanudar tras despertar detiene, espera la conciliación y solo entonces reanuda', async () => {
  const tarea = { id: 'fase', estado: 'en_curso' } as import('$lib/servicios/objetivos').TareaObjetivo;
  const preparar = spyOn(servicioObjetivos, 'prepararReanudacion').mockResolvedValue({});
  const listar = spyOn(servicioObjetivos, 'listar').mockResolvedValue([{ id: 'objetivo', tareas: [{ ...tarea, estado: 'parcial' }] } as ObjetivoPersistente]);
  const reanudar = spyOn(servicioObjetivos, 'reanudarFase').mockImplementation(async () => {
    expect(preparar).toHaveBeenCalledTimes(1);
    expect(listar).toHaveBeenCalledTimes(1);
    return {} as ObjetivoPersistente;
  });
  const cancelar = spyOn(servicioObjetivos, 'cancelarFase').mockResolvedValue({} as ObjetivoPersistente);
  try {
    await servicioCorridaDetenida.actuarDespierta('reanudar', 'objetivo', tarea);
    expect(reanudar).toHaveBeenCalledTimes(1);
    await servicioCorridaDetenida.actuarDespierta('cancelar', 'objetivo', tarea);
    expect(cancelar).toHaveBeenCalledWith('objetivo', 'fase');
    listar.mockResolvedValue([{ id: 'objetivo', tareas: [{ ...tarea, estado: 'bloqueada' }] } as ObjetivoPersistente]);
    await expect(servicioCorridaDetenida.actuarDespierta('reanudar', 'objetivo', tarea)).rejects.toThrow('requiere revisión');
    expect(reanudar).toHaveBeenCalledTimes(1);
  } finally { preparar.mockRestore(); listar.mockRestore(); reanudar.mockRestore(); cancelar.mockRestore(); }
});
