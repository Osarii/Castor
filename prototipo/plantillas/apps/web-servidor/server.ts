export function responder(path: string) {
  if (path === '/api/salud') return Response.json({ estado: 'disponible' });
  if (path !== '/') return new Response('No encontrado', { status: 404 });
  return new Response(Bun.file(new URL('./index.html', import.meta.url)), { headers: { 'content-type': 'text/html; charset=utf-8' } });
}

if (import.meta.main) {
  const server = Bun.serve({
    hostname: Bun.env.HOST ?? '127.0.0.1',
    port: Number(Bun.env.PORT ?? 3000),
    async fetch(request) { return responder(new URL(request.url).pathname); },
  });
  console.log(`App disponible en http://${server.hostname}:${server.port}`);
}
