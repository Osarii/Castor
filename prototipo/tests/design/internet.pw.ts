import { test, expect } from '@playwright/test';
import { abrirPaleta, prepareAppearance } from './appearanceFixture';

test('Internet search opens the internal tab and dispatches navigation, tabs and history', async ({ page }) => {
  await prepareAppearance(page,'dark');
  await page.evaluate(() => {
    (window as any).isTauri = true;
    const original = (window as any).__TAURI_INTERNALS__.invoke;
    let url = 'https://example.com/';
    (window as any).__TAURI_INTERNALS__.invoke = async (command: string,args: any) => {
      if (command !== 'internet_browser') return original(command,args);
      (window as any).__appearanceCalls.push({command,args});
      if (args.action === 'open' || args.action === 'close') return {};
      url = args.data.url ?? url;
      return {url,tabs:[{id:'a',title:'Página de prueba',url,active:true}]};
    };
  });
  await abrirPaleta(page, 'clima en Costa Rica');
  await page.getByRole('option').filter({hasText:'Buscar en navegador: clima en Costa Rica'}).click();
  const browser = page.getByRole('region',{name:'Navegador de Internet',exact:true});
  await expect(browser).toBeVisible();
  const address = page.getByRole('textbox',{name:'Dirección o búsqueda'});
  await expect(address).toHaveValue('https://www.google.com/search?q=clima%20en%20Costa%20Rica');
  await expect(page.getByRole('navigation', { name: 'Navegación de Quimera', exact: true }).getByRole('button', { name: 'Navegador' })).toHaveAttribute('aria-current', 'page');
  await address.fill('example.com'); await page.getByRole('button',{name:'Ir a la dirección o buscar',exact:true}).click();
  await expect(address).toHaveValue('https://example.com/');
  await browser.getByRole('button',{name:'Duplicar pestaña actual'}).click();
  await page.getByRole('button',{name:'Atrás',exact:true}).click();
  await address.fill('javascript:alert(1)'); await page.getByRole('button',{name:'Ir a la dirección o buscar',exact:true}).click();
  await expect(browser.getByRole('alert')).toContainText('Solo se admiten');
  await page.getByRole('navigation', { name: 'Navegación de Quimera', exact: true }).getByRole('button', { name: /^Hoy/ }).click();
  await expect(browser).toHaveCount(0);
  const calls = await page.evaluate(() => (window as any).__appearanceCalls.filter((c:any)=>c.command === 'internet_browser'));
  expect(calls.some((c:any)=>c.args.action === 'navigate' && c.args.data.url.includes('clima%20en'))).toBe(true);
  expect(calls.some((c:any)=>c.args.action === 'tab_new')).toBe(true);
  expect(calls.some((c:any)=>c.args.action === 'history_back')).toBe(true);
  expect(calls.some((c:any)=>JSON.stringify(c).includes('javascript:'))).toBe(false);
});

test('a second search waits for navigation; polling preserves address edits and small panels fit', async ({ page }, info) => {
  await prepareAppearance(page,'light');
  await page.clock.install();
  await page.evaluate(() => {
    (window as any).isTauri = true;
    const original = (window as any).__TAURI_INTERNALS__.invoke;
    let url = '', count = 0;
    const snapshot = () => ({url,tabs:[{id:'audit',title:'Página de auditoría',url,active:true}]});
    (window as any).__TAURI_INTERNALS__.invoke = async (command: string,args: any) => {
      if (command !== 'internet_browser') return original(command,args);
      if (args.action === 'open' || args.action === 'close') return {};
      if (args.action === 'navigate') {
        if (++count === 1) await new Promise<void>(resolve => (window as any).__releaseNavigation = resolve);
        url = args.data.url;
      }
      return snapshot();
    };
  });
  const search = async (q: string) => {
    await abrirPaleta(page, q);
    await page.keyboard.press('Enter');
  };
  await search('primera consulta');
  const browser = page.getByRole('region',{name:'Navegador de Internet',exact:true});
  await expect(browser).toHaveAttribute('aria-busy','true');
  await search('segunda consulta');
  await page.evaluate(() => (window as any).__releaseNavigation());
  const address = page.getByRole('textbox',{name:'Dirección o búsqueda'});
  await expect(address).toHaveValue('https://www.google.com/search?q=segunda%20consulta');
  await address.fill('mi dirección todavía sin enviar');
  await page.clock.fastForward(3000);
  await expect(address).toHaveValue('mi dirección todavía sin enviar');
  await expect(browser.getByRole('status')).toHaveCount(0);
  await page.setViewportSize({width:390,height:650});
  const contents = page.locator('#seccion-activa');
  expect(await contents.evaluate(el => el.scrollHeight <= el.clientHeight + 1)).toBe(true);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.screenshot({path:info.outputPath('internet-mobile-audit.png')});
  await page.getByRole('button', { name: 'Menú', exact: true }).click();
  await page.getByRole('navigation', { name: 'Navegación de Quimera', exact: true }).getByRole('button', { name: /^Hoy/ }).click();
  await expect(browser).toHaveCount(0);
});

test('la cabecera de Herramientas cabe con texto grande', async ({ page }) => {
  await prepareAppearance(page, 'dark');
  await page.getByRole('button', { name: 'Herramientas', exact: true }).click();
  await page.getByRole('button', { name: 'Navegador', exact: true }).click();
  for (const scale of [1, 1.5]) {
    await page.evaluate(s => document.documentElement.style.setProperty('--escala-texto', String(s)), scale);
    for (const width of [390, 768, 900, 1024]) {
      await page.setViewportSize({ width, height: 844 });
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
      await expect(page.getByRole('textbox', { name: 'Dirección o búsqueda' })).toBeVisible();
    }
  }
});
