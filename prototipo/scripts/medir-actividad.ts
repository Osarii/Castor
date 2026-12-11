// Sin servidor, agentes ni escrituras en la evidencia. No mide el compositor ni el parche DOM.
import { createServer } from 'vite';

const ruta = process.argv.find(arg => arg.endsWith('.jsonl'));
if (!ruta) throw new Error('Uso: bun scripts/medir-actividad.ts /ruta/actividad.jsonl [--antes]');
const pasos = (await Bun.file(ruta).text()).trim().split('\n').slice(0, 1000).map(linea => JSON.parse(linea));
if (pasos.length !== 1000) throw new Error('La traza debe tener al menos 1 000 eventos.');
const antes = process.argv.includes('--antes');
const originales = new Set(['LineaTiempoTraza.svelte', 'trazaHumanaModelo.ts']);
const prefijo = Bun.spawnSync(['rtk', 'git', 'rev-parse', '--show-prefix']).stdout.toString().trim();
const vite = await createServer({
  plugins: antes ? [{ name: 'actividad-antes', enforce: 'pre', async load(id) {
    const nombre = id.split('/').at(-1)!;
    if (originales.has(nombre) && id.includes('/persistente/')) {
      const resultado = Bun.spawnSync(['rtk', 'proxy', 'git', 'show', `HEAD:${prefijo}src/lib/modulos/persistente/${nombre}`]);
      if (resultado.exitCode) throw new Error(resultado.stderr.toString());
      return resultado.stdout.toString();
    }
  } }] : [],
  server: { middlewareMode: true, ws: false, watch: null }, appType: 'custom',
  optimizeDeps: { noDiscovery: true, include: [] },
  ssr: { noExternal: ['svelte'], optimizeDeps: { noDiscovery: true, include: [], exclude: ['svelte'] } },
});
try {
  const { render } = await vite.ssrLoadModule('svelte/server');
  const { default: Vista } = await vite.ssrLoadModule('/src/lib/modulos/persistente/LineaTiempoTraza.svelte');
  const { AcumuladorTraza } = await vite.ssrLoadModule('/src/lib/modulos/persistente/trazaModelo.ts');
  const modelo = new AcumuladorTraza();
  let body = '';
  const tiempos: number[] = [];
  for (const paso of pasos) {
    const inicio = performance.now();
    modelo.agregar([paso]);
    body = render(Vista, { props: { spans: modelo.instantanea(), activa: true,
      tokensParciales: false, visible: () => true } }).body;
    tiempos.push(performance.now() - inicio);
  }
  const ultimos = tiempos.slice(800).sort((a, b) => a - b);
  console.log(JSON.stringify({ modo: antes ? 'antes' : 'despues', eventos: pasos.length,
    elementosHTML: [...body.matchAll(/<[a-z][\w:-]*(?=[\s>])/gi)].length,
    mediaSSRms: ultimos.reduce((a, b) => a + b, 0) / ultimos.length,
    p95SSRms: ultimos[Math.floor(ultimos.length * .95)],
    alcance: 'Modelo y render SSR completo por evento; no DOM, layout ni pintado WebKit' }, null, 2));
} finally { await vite.close(); }
