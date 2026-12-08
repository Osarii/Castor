import { expect, test } from 'bun:test';

test('irAlTrabajoCreado abre la sección de trabajos y selecciona el registro creado', async () => {
  const fuente = await Bun.file(new URL('./Escucha.svelte', import.meta.url)).text();
  const cuerpo = fuente.match(/function irAlTrabajoCreado\(\) \{([\s\S]*?)\n  \}/)![1];
  const llamadas: string[] = [];
  const ejecutar = new Function('seleccionado', 'irSeccion', 'abrirTrabajo', `
    function irAlTrabajoCreado() {${cuerpo}}
    irAlTrabajoCreado();
  `);
  ejecutar(
    { trabajo_id: 'trab-123' },
    (id: string) => llamadas.push(`seccion:${id}`),
    (id: string) => llamadas.push(`trabajo:${id}`),
  );
  expect(llamadas).toEqual(['seccion:trabajos', 'trabajo:trab-123']);
  expect(fuente).not.toContain("ir('trabajos')");
});
