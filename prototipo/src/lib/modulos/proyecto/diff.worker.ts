import { paginaDiff } from './diffModelo';

self.onmessage = ({ data }: MessageEvent<{ id: number; patch: string; limite: number }>) => {
  self.postMessage({ id: data.id, ...paginaDiff(data.patch, data.limite) });
};
