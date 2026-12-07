import { expect, test } from 'bun:test';
import {
  cuadrosPulsos, duracionPulso, ordenPulsos, pausaPulso, proveedoresDiagrama, trazarDiagrama,
} from './diagramaAgentesModelo';

test.each([2, 4, 6])('traza %i circuitos con quiebres de 45° y extremos al borde', cantidad => {
  for (const [ancho, alto] of [[480, 310], [800, 250], [320, 700]]) {
    const { centro, ladoCentral, radio, radioEsquina, rutas } = trazarDiagrama(cantidad, ancho, alto);
    expect(rutas).toHaveLength(cantidad);
    for (const { satelite, puntos: [inicio, quiebre1, quiebre2, fin] } of rutas) {
      expect(inicio.y).toBe(satelite.y);
      expect(Math.abs(inicio.x - satelite.x)).toBeCloseTo(radio);
      expect(Math.abs(fin.x - centro.x)).toBeCloseTo(ladoCentral / 2);
      expect(Math.abs(fin.y - centro.y)).toBeLessThan(ladoCentral / 2 - radioEsquina);
      expect(quiebre1.y).toBe(inicio.y);
      expect(quiebre2.y).toBe(fin.y);
      expect(Math.abs(quiebre1.x - quiebre2.x)).toBeCloseTo(Math.abs(quiebre1.y - quiebre2.y));
      expect(Math.abs(quiebre1.y - quiebre2.y)).toBeGreaterThan(0);
      const sentido = Math.sign(centro.x - satelite.x);
      expect(inicio.x).toBeGreaterThan(0);
      expect(inicio.x).toBeLessThan(ancho);
      expect(satelite.y - radio).toBeGreaterThan(0);
      expect(satelite.y + radio).toBeLessThan(alto);
      for (const [origen, destino] of [[inicio, quiebre1], [quiebre1, quiebre2], [quiebre2, fin]]) {
        expect(Math.sign(destino.x - origen.x)).toBe(sentido);
      }
    }
  }
});

test('alterna los lados sin solapar pulsos y pasa por cada quiebre hacia el centro', () => {
  const { rutas } = trazarDiagrama(6, 480, 310);
  const orden = ordenPulsos(rutas.length, false);
  expect(orden).toEqual([0, 5, 1, 4, 2, 3]);
  const cuadros = cuadrosPulsos(rutas, orden);
  const ciclo = orden.length * (duracionPulso + pausaPulso);
  for (const [turno, indice] of orden.entries()) {
    const pulso = cuadros.slice(turno * 4, (turno + 1) * 4);
    expect(pulso.map(cuadro => cuadro.transform)).toEqual(
      rutas[indice].puntos.map(({ x, y }) => `translate(${x}px, ${y}px)`),
    );
    expect(pulso.map(cuadro => cuadro.opacity)).toEqual([0, 1, 1, 0]);
    expect((pulso[3].offset - pulso[0].offset) * ciclo).toBeCloseTo(duracionPulso);
    const finAnterior = cuadros[turno * 4 - 1]?.offset ?? 0;
    expect((pulso[0].offset - finAnterior) * ciclo).toBeCloseTo(pausaPulso);
  }
  expect(cuadros.at(-1)?.offset).toBeCloseTo(1);
});

test('movimiento reducido omite todo el ciclo de pulsos', () => {
  const { rutas } = trazarDiagrama(6, 480, 310);
  const orden = ordenPulsos(rutas.length, true);
  expect(orden).toEqual([]);
  expect(cuadrosPulsos(rutas, orden)).toEqual([]);
});

test('muestra seis proveedores del registro de Fiber, con sus nombres reales', async () => {
  expect(proveedoresDiagrama.map(({ id }) => id)).toEqual(['codex', 'claude', 'ollama', 'gemini', 'antigravity', 'deepseek']);
  const registro = await Bun.file(new URL('../../../fiber-rs/src/registro_agentes.rs', import.meta.url)).text();
  for (const { id, nombre } of proveedoresDiagrama) {
    expect(registro).toContain(`id: "${id}", nombre: "${nombre}"`);
  }
});
