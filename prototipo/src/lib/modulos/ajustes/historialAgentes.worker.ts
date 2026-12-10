import { historialAgentes, type destinosHistorialAgentes } from './registroAgentesModelo';
import type { FilaConsumo } from '$lib/servicios/consumo';

self.onmessage = ({ data }: MessageEvent<{ filas: FilaConsumo[]; destinos: ReturnType<typeof destinosHistorialAgentes> }>) => {
  self.postMessage(historialAgentes(data.filas, [], data.destinos));
};
