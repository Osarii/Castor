import { expect, test } from 'bun:test';

test('irAlTrabajoCreado abre el panel de trabajos en lugar de navegar a proyectos', async () => {
  const fuente = await Bun.file(new URL('./Escucha.svelte', import.meta.url)).text();
  const cuerpo = fuente.match(/function irAlTrabajoCreado\(\) \{([\s\S]*?)\n  \}/)![1];
  const llamadas: string[] = [];
  const ejecutar = new Function('seleccionado', 'abrirPanel', 'abrirTrabajo', `
    function irAlTrabajoCreado() {${cuerpo}}
    irAlTrabajoCreado();
  `);
  ejecutar(
    { trabajo_id: 'trab-123' },
    (id: string) => llamadas.push(`panel:${id}`),
    (id: string) => llamadas.push(`trabajo:${id}`),
  );
  expect(llamadas).toEqual(['panel:trabajos', 'trabajo:trab-123']);
  expect(fuente).not.toContain("ir('trabajos')");
});
