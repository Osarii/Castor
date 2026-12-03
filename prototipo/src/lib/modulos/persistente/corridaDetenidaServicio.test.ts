import { expect, spyOn, test } from 'bun:test';
import { servicioObjetivos, type ObjetivoPersistente } from '$lib/servicios/objetivos';
import { servicioCorridaDetenida } from './corridaDetenidaServicio';

test('los botones usan aprobación y descarte existentes y propagan sus errores', async () => {
  const resultado = { id: 'objetivo' } as ObjetivoPersistente;
  const aprobar = spyOn(servicioObjetivos, 'aprobarTarea').mockResolvedValue(resultado);
  const descartar = spyOn(servicioObjetivos, 'descartarTarea').mockRejectedValue(new Error('No se pudo cancelar'));
  try {
    expect(await servicioCorridaDetenida.reanudar('objetivo', 'fase')).toBe(resultado);
    expect(aprobar).toHaveBeenCalledWith('objetivo', 'fase', 'boton:ReanudarCorrida');
    await expect(servicioCorridaDetenida.cancelar('objetivo', 'fase')).rejects.toThrow('No se pudo cancelar');
    expect(descartar).toHaveBeenCalledWith('objetivo', 'fase');
  } finally { aprobar.mockRestore(); descartar.mockRestore(); }
});

test('Reanudar tras despertar detiene, espera la conciliación y solo entonces aprueba', async () => {
  const tarea = { id: 'fase', estado: 'en_curso' } as import('$lib/servicios/objetivos').TareaObjetivo;
  const preparar = spyOn(servicioObjetivos, 'prepararReanudacion').mockResolvedValue({});
  const listar = spyOn(servicioObjetivos, 'listar').mockResolvedValue([{ id: 'objetivo', tareas: [{ ...tarea, estado: 'parcial' }] } as ObjetivoPersistente]);
  const aprobar = spyOn(servicioObjetivos, 'aprobarTarea').mockImplementation(async () => {
    expect(preparar).toHaveBeenCalledTimes(1);
    expect(listar).toHaveBeenCalledTimes(1);
    return {} as ObjetivoPersistente;
  });
  const cancelar = spyOn(servicioObjetivos, 'cancelarFase').mockResolvedValue({} as ObjetivoPersistente);
  try {
    await servicioCorridaDetenida.actuarDespierta('reanudar', 'objetivo', tarea);
    expect(aprobar).toHaveBeenCalledTimes(1);
    await servicioCorridaDetenida.actuarDespierta('cancelar', 'objetivo', tarea);
    expect(cancelar).toHaveBeenCalledWith('objetivo', 'fase');
    listar.mockResolvedValue([{ id: 'objetivo', tareas: [{ ...tarea, estado: 'bloqueada' }] } as ObjetivoPersistente]);
    await expect(servicioCorridaDetenida.actuarDespierta('reanudar', 'objetivo', tarea)).rejects.toThrow('requiere revisión');
    expect(aprobar).toHaveBeenCalledTimes(1);
  } finally { preparar.mockRestore(); listar.mockRestore(); aprobar.mockRestore(); cancelar.mockRestore(); }
});
