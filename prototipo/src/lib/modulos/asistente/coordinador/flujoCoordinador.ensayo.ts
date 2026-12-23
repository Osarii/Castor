/**
 * Ensayo de interacción contra el IPC simulado de coordinar.html.
 * Requiere Vite y un Brave de ensayo abierto con --remote-debugging-port.
 * bun src/lib/modulos/asistente/coordinador/flujoCoordinador.ensayo.ts 9324 5317
 */
import assert from 'node:assert/strict';
import { chromium, expect, type Page } from '@playwright/test';

const puerto = (valor: string | undefined, nombre: string) => {
  if (!valor || !/^\d{4,5}$/.test(valor)) throw new Error(`Indicá el puerto de ${nombre}.`);
  return Number(valor);
};

type Llamada = { comando: string; args?: { accion?: string; repo?: string; plantilla?: { solicitud_id: string; titulo: string }; fasesEditadas?: { objetivo: string }[] } };
type Ensayo = {
  ensayoCoordinar: { llamadas: Llamada[]; demoras: Map<string, Promise<void>>; fallos: Map<string, string> };
  resolverPreparacion?: () => void;
};
const url = `http://127.0.0.1:${puerto(Bun.argv[3], 'Vite')}/tests/design/coordinar.html`;
const browser = await chromium.connectOverCDP(`http://127.0.0.1:${puerto(Bun.argv[2], 'Brave')}`);
const pagina = await browser.contexts()[0].newPage();
const coordinar = pagina.locator('.coordinar-pagina');
const boton = (name: string) => coordinar.getByRole('button', { name, exact: true });
const pedido = 'Guardar mis rutas favoritas para consultarlas sin conexión.';
const campo = coordinar.getByRole('textbox', { name: 'Pedido', exact: true });

const llamadas = (comando: string, accion?: string) => pagina.evaluate(({ comando, accion }) => {
  const ensayo = globalThis as unknown as Ensayo;
  return ensayo.ensayoCoordinar.llamadas.filter(x => x.comando === comando && (!accion || x.args?.accion === accion));
}, { comando, accion });

function falloSiguiente(pagina: Page, clave: string, mensaje: string) {
  return pagina.evaluate(({ clave, mensaje }) => {
    (globalThis as unknown as Ensayo).ensayoCoordinar.fallos.set(clave, mensaje);
  }, { clave, mensaje });
}

try {
  await pagina.setViewportSize({ width: 1100, height: 700 });
  await pagina.goto(`${url}?estado=inicio`);
  await campo.fill(pedido);
  await pagina.evaluate(() => {
    const ensayo = globalThis as unknown as Ensayo;
    ensayo.ensayoCoordinar.fallos.set('coordinador_preparar:proyecto-1', 'Error tardío de la primera carpeta');
    ensayo.ensayoCoordinar.demoras.set('coordinador_preparar:proyecto-1', new Promise(resolve => {
      ensayo.resolverPreparacion = resolve;
    }));
  });

  await boton('Elegir proyecto').click();
  const buscar = coordinar.getByRole('searchbox', { name: 'Buscar proyecto' });
  await buscar.fill('Mapa');
  await buscar.press('ArrowDown');
  await expect(coordinar.locator('nav button:focus')).toContainText('Mapa de senderos');
  await boton('Mapa de senderos Sin plan').press('Enter');
  await boton('Mapa de senderos').click();
  await buscar.fill('Biblioteca');
  await buscar.press('ArrowDown');
  await expect(coordinar.locator('nav button:focus')).toContainText('Biblioteca del barrio');
  await boton('Biblioteca del barrio Sin plan').press('Enter');
  await expect(boton('Preparar el plan')).toBeEnabled();
  await pagina.evaluate(() => (globalThis as unknown as Ensayo).resolverPreparacion?.());
  await boton('Avanzado').click();
  await expect(coordinar.getByRole('textbox', { name: 'Repositorio' })).toHaveValue('/ejemplos/coordinar/2');
  await expect(coordinar.getByText('Error tardío de la primera carpeta')).toHaveCount(0);
  await expect(campo).toHaveValue(pedido);
  assert.equal((await llamadas('coordinador_preparar')).length, 2);
  await boton('Avanzado').click();
  console.log('✓ Búsqueda, teclado, preparación vigente y pedido conservado');

  await boton('Preparar el plan').click();
  await expect(boton('Falta autorizar la planificación')).toBeDisabled();
  await coordinar.getByRole('checkbox', { name: /^Autorizo revisar/ }).check();
  await falloSiguiente(pagina, 'planificar_decisiones', 'Falló la planificación simulada');
  await boton('Planificar').evaluate((b: HTMLButtonElement) => { b.click(); b.click(); });
  await expect(coordinar.getByRole('alert').filter({ hasText: 'Falló la planificación simulada' })).toBeVisible();
  assert.equal((await llamadas('planificar_decisiones')).length, 1);

  await boton('Planificar').click();
  await expect(coordinar.getByRole('heading', { level: 1 })).toHaveText('Revisá el plan');
  await expect(coordinar.getByText('Falló la planificación simulada')).toHaveCount(0);
  await boton('Corregir pedido').click();
  await expect(campo).toHaveValue(pedido);
  await boton('Preparar el plan').click();
  await expect(coordinar.getByRole('heading', { level: 1 })).toHaveText('Revisá el plan');
  assert.equal((await llamadas('planificar_decisiones')).length, 2);
  await boton('Decisiones del plan').click();
  await coordinar.getByRole('textbox', { name: 'Datos sin conexión' }).fill('Guardar en el dispositivo y sincronizar después');
  await falloSiguiente(pagina, 'crear_objetivo_por_fases', 'Falló la creación simulada');
  await boton('Empezar').evaluate((b: HTMLButtonElement) => { b.click(); b.click(); });
  await expect(coordinar.getByText('Falló la creación simulada')).toBeVisible();
  assert.equal((await llamadas('crear_objetivo_por_fases')).length, 1);

  await falloSiguiente(pagina, 'objetivos:continuar', 'No pudo arrancar el plan guardado');
  await boton('Empezar').click();
  await expect(coordinar.getByText(/No pudo arrancar el plan guardado/)).toBeVisible();
  const creaciones = (await llamadas('crear_objetivo_por_fases')).map(l => l.args);
  assert.equal(creaciones.length, 2);
  assert.equal(creaciones[0]?.plantilla?.solicitud_id, creaciones[1]?.plantilla?.solicitud_id);
  assert.equal(creaciones[1]?.plantilla?.titulo, pedido);
  assert.equal(creaciones[1]?.repo, '/ejemplos/coordinar/2');
  assert.match(creaciones[1]?.fasesEditadas?.[0].objetivo ?? '', /Guardar en el dispositivo y sincronizar después/);
  await boton('Reanudar plan').click();
  await expect(boton('Detener')).toBeEnabled();
  await expect(coordinar.getByText(/No pudo arrancar el plan guardado/)).toHaveCount(0);
  assert.equal((await llamadas('crear_objetivo_por_fases')).length, 2);
  console.log('✓ Autorización, planificación, corrección, decisiones y creación sin envíos duplicados');

  await falloSiguiente(pagina, 'objetivos:pausar', 'Falló la detención simulada');
  await boton('Detener').click();
  await expect(coordinar.getByText('Falló la detención simulada')).toBeVisible();
  await boton('Detener').click();
  await expect(boton('Reanudar plan')).toBeEnabled();
  await expect(coordinar.getByText('Falló la detención simulada')).toHaveCount(0);
  await boton('Reanudar plan').click();
  await expect(boton('Detener')).toBeEnabled();
  assert.equal((await llamadas('objetivos', 'pausar')).length, 2);
  assert.equal((await llamadas('objetivos', 'continuar')).length, 3);
  console.log('✓ Reanudar un plan guardado, detener y volver a reanudar');

  await pagina.goto(`${url}?estado=detenido`);
  await expect(coordinar.getByText('La última revisión quedó a medias.')).toBeVisible();
  await expect(coordinar.getByText('Este aviso viejo ya no corresponde.')).toHaveCount(0);
  await boton('Planes anteriores').click();
  const terminado = coordinar.locator('.plan-anterior').filter({ hasText: 'Mapa con puntos de interés' });
  await terminado.locator('summary').click();
  await expect(terminado.getByRole('button', { name: /Detener|Reanudar/ })).toHaveCount(0);
  await pagina.goto(`${url}?estado=detenido&fase=atencion`);
  await expect(coordinar.getByText('La última revisión quedó a medias.')).toBeVisible();
  await coordinar.locator('.foco-seguimiento').getByRole('button', { name: 'Reanudar fase', exact: true }).click();
  await expect(coordinar.getByText('La última revisión quedó a medias.')).toHaveCount(0);
  assert.equal((await llamadas('objetivos', 'reanudar_fase')).length, 1);
  console.log('✓ Motivo de la fase detenida, reanudación de fase y acciones pertinentes en planes anteriores');
} finally {
  await pagina.close();
  await browser.close();
}
