import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import { consultaGithub, repositorios, TTL } from './modelo';
import { crearServicio, servicioSkills, type Peticion } from './servicio';

// Respuestas aisladas de prueba; nunca se incorporan al catálogo de producción.
const item = { name: 'habilidad', owner: { login: 'autor' }, description: '<img src=x onerror=alert(1)>',
  stargazers_count: 10, license: { spdx_id: 'MIT' }, created_at: '2026-01-01T00:00:00Z', pushed_at: '2026-11-28T00:00:00Z' };
const respuesta = () => Response.json({ items: [item], incomplete_results: false });

test('la búsqueda de producción requiere el motor nativo y no consulta desde la interfaz', async () => {
  await expect(servicioSkills().consultar({ vista: 'estrellas' })).rejects.toThrow('motor local');
  const fuente = await Bun.file(new URL('./servicio.ts', import.meta.url)).text();
  expect(fuente).not.toMatch(/\bfetch\b/);
});
function entorno() {
  let tiempo = Date.parse('2026-11-29T12:00:00Z');
  let online = true;
  const datos = new Map<string, string>();
  const almacen = { getItem: (k: string) => datos.get(k) ?? null, setItem: (k: string, v: string) => { datos.set(k, v); } };
  return { almacen, datos, ahora: () => tiempo, conectado: () => online,
    avanzar: (ms: number) => { tiempo += ms; }, offline: () => { online = false; } };
}

test('recientes significa siete días de cambios, categorías fijas y búsqueda sin calificadores', () => {
  const q = consultaGithub({ vista: 'recientes' }, Date.parse('2026-11-29T12:00:00Z'));
  expect(q).toContain('pushed:>=2026-11-22');
  expect(q).toContain('topic:claude-skills OR topic:claude-code-plugins');
  expect(consultaGithub({ vista: 'categoria', categoria: 'mcp' }, 0)).toBe('topic:mcp archived:false fork:false');
  expect(() => consultaGithub({ vista: 'categoria', categoria: 'privado' }, 0)).toThrow();
  for (const texto of ['', 'repo:privado/secreto', 'a'.repeat(81), 'https://secreto']) {
    expect(() => consultaGithub({ vista: 'busqueda', texto }, 0)).toThrow();
  }
  expect(consultaGithub({ vista: 'busqueda', texto: 'agente MCP' }, 0)).toContain('agente MCP in:name,description');
});

test('valida respuesta y conserva descripción como texto, sin URLs remotas', () => {
  expect(repositorios({ items: [item] })[0]).toMatchObject({ descripcion: item.description, licencia: 'MIT', estrellas: 10 });
  for (const malo of [{ ...item, name: '../x' }, { ...item, owner: { login: 'autor@host' } },
    { ...item, stargazers_count: -1 }, { ...item, pushed_at: null }]) {
    expect(repositorios({ items: [malo] })).toEqual([]);
  }
  expect(() => repositorios({ error: 'remoto' })).toThrow();
});

test('sin consulta al crear; petición pública sin credenciales y caché con caducidad', async () => {
  const e = entorno();
  const llamadas: [URL, RequestInit | undefined][] = [];
  const peticion: Peticion = async (url, opciones) => { llamadas.push([url, opciones]); return respuesta(); };
  const servicio = crearServicio({ ...e, peticion });
  expect(llamadas).toHaveLength(0);
  const q = { vista: 'estrellas' } as const;
  expect((await servicio.consultar(q)).cache).toBe(false);
  const [url, opciones] = llamadas[0];
  expect(url.origin + url.pathname).toBe('https://api.github.com/search/repositories');
  expect(url.searchParams.get('sort')).toBe('stars');
  expect(url.searchParams.get('per_page')).toBe('30');
  expect(opciones).toMatchObject({ credentials: 'omit', referrerPolicy: 'no-referrer', redirect: 'error', headers: { Accept: 'application/vnd.github+json' } });
  expect((await servicio.consultar(q)).cache).toBe(true);
  expect(llamadas).toHaveLength(1);
  const nuevo = crearServicio({ ...e, peticion });
  expect((await nuevo.consultar(q)).cache).toBe(true);
  e.avanzar(TTL + 1);
  expect((await nuevo.consultar(q)).cache).toBe(false);
  expect(llamadas).toHaveLength(2);
});

test('sin conexión, errores y resultados parciales conservan datos reales anteriores', async () => {
  const e = entorno();
  let fallo = false;
  const peticion: Peticion = async () => { if (fallo) throw new Error('red'); return Response.json({ items: [item], incomplete_results: true }); };
  const s = crearServicio({ ...e, peticion });
  const q = { vista: 'estrellas' } as const;
  expect((await s.consultar(q)).aviso).toContain('parciales');
  e.avanzar(TTL + 1); fallo = true;
  expect((await s.consultar(q)).aviso).toContain('conectar');
  e.offline();
  expect((await s.consultar(q)).repos).toHaveLength(1);
  await expect(s.consultar({ vista: 'categoria', categoria: 'codex' })).rejects.toThrow('Sin conexión');
});

test('respeta Retry-After y reset incluso después de recrear el servicio', async () => {
  const e = entorno(); let llamadas = 0;
  const peticion: Peticion = async () => { llamadas++; return new Response('', { status: 429,
    headers: { 'Retry-After': '120', 'X-RateLimit-Reset': String((e.ahora() + 180_000) / 1000) } }); };
  await expect(crearServicio({ ...e, peticion }).consultar({ vista: 'estrellas' })).rejects.toThrow();
  const s = crearServicio({ ...e, peticion });
  e.avanzar(121_000);
  await expect(s.consultar({ vista: 'recientes' })).rejects.toThrow('Límite');
  expect(llamadas).toBe(1);
  e.avanzar(60_000);
  await expect(s.consultar({ vista: 'recientes' })).rejects.toThrow();
  expect(llamadas).toBe(2);
});

test('no supera diez consultas por minuto ni sesenta por hora', async () => {
  const e = entorno(); let llamadas = 0;
  const s = crearServicio({ ...e, peticion: async () => { llamadas++; return respuesta(); } });
  for (let i = 0; i < 60; i++) {
    if (i && i % 10 === 0) e.avanzar(60_001);
    await s.consultar({ vista: 'busqueda', texto: `mcp ${i}` });
    if (i === 9) await expect(s.consultar({ vista: 'estrellas' })).rejects.toThrow('Límite');
  }
  e.avanzar(60_001);
  await expect(s.consultar({ vista: 'estrellas' })).rejects.toThrow('Límite');
  expect(llamadas).toBe(60);
  const cache = JSON.parse([...e.datos.values()][0]);
  expect(Object.keys(cache.entradas)).toHaveLength(12);
});

test('almacenamiento corrupto o bloqueado permite consultar y avisa si no guarda', async () => {
  const e = entorno();
  e.almacen.setItem('quimera-skills-v1', '{inválido');
  expect((await crearServicio({ ...e, peticion: async () => respuesta() }).consultar({ vista: 'estrellas' })).repos).toHaveLength(1);
  const bloqueado = { getItem: () => { throw new Error('bloqueado'); }, setItem: () => { throw new Error('lleno'); } };
  const s = crearServicio({ ...e, almacen: bloqueado, peticion: async () => respuesta() });
  expect((await s.consultar({ vista: 'estrellas' })).aviso).toContain('guardar');
  expect((await s.consultar({ vista: 'estrellas' })).cache).toBe(true);
});

test('interfaz válida, diferida y texto remoto sin HTML', async () => {
  for (const archivo of ['./Skills.svelte', './ExploradorGithub.svelte', './CatalogoBiblioteca.svelte', './DetalleElemento.svelte']) {
    const ui = await Bun.file(new URL(archivo, import.meta.url)).text();
    expect(() => parse(ui, { modern: true })).not.toThrow();
    expect(ui).not.toContain('{@html');
    expect(ui).not.toMatch(/setInterval|<img/);
  }
  const gh = await Bun.file(new URL('./ExploradorGithub.svelte', import.meta.url)).text();
  expect(gh).toContain('{repo.descripcion');
  const paneles = await Bun.file(new URL('../../shell/cargadoresSecciones.ts', import.meta.url)).text();
  expect(paneles).toContain('cargadoresPaneles[clave]');
});

test('cancelar no deja consultas activas ni inicia reintentos automáticos', async () => {
  const e = entorno(); let llamadas = 0;
  const control = new AbortController();
  const s = crearServicio({ ...e, peticion: async (_url, opciones) => {
    llamadas++;
    if (llamadas > 1) return respuesta();
    return new Promise<Response>((_resolver, rechazar) => opciones?.signal?.addEventListener('abort', () => rechazar(new Error('cancelada'))));
  } });
  const q = { vista: 'estrellas' } as const;
  const pendiente = s.consultar(q, control.signal);
  await expect(s.consultar({ vista: 'recientes' })).rejects.toThrow('en curso');
  control.abort();
  await expect(pendiente).rejects.toThrow();
  expect(llamadas).toBe(1);
  expect((await s.consultar(q)).repos).toHaveLength(1);
  expect(llamadas).toBe(2);
});

test('respuesta HTTP fallida conserva caché vencida sin mostrar mensajes remotos', async () => {
  const e = entorno(); let fallo = false;
  const s = crearServicio({ ...e, peticion: async () => fallo ? new Response('mensaje remoto privado', { status: 503 }) : respuesta() });
  const q = { vista: 'estrellas' } as const;
  await s.consultar(q);
  e.avanzar(TTL + 1); fallo = true;
  const datos = await s.consultar(q);
  expect(datos.cache).toBe(true);
  expect(datos.repos[0].nombre).toBe('habilidad');
  expect(datos.aviso).toContain('más tarde');
  expect(datos.aviso).not.toContain('privado');
});
