import { test, expect } from '@playwright/test';
import { prepareAppearance } from './appearanceFixture';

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
      if (args.action === 'tabs') return [{id:'a',title:'Página de prueba',url,active:true}];
      if (args.action === 'poll') return null;
      url = args.data.url ?? url;
      return {session_id:'internet-test',url,title:'Página de prueba',width:1000,height:700,elements:[],paint:[],capabilities:[]};
    };
  });
  await page.getByRole('button',{name:'Buscar o ejecutar',exact:true}).click();
  const query = page.getByRole('textbox',{name:'Buscar o ejecutar',exact:true});
  await query.fill('clima en Costa Rica');
  await page.getByRole('option').filter({hasText:'Buscar en navegador: clima en Costa Rica'}).click();
  const browser = page.getByRole('region',{name:'Ventana Navegador',exact:true});
  await expect(browser).toBeVisible();
  const address = browser.getByRole('textbox',{name:'Buscar en Internet o introducir dirección'});
  await expect(address).toHaveValue('https://www.google.com/search?q=clima%20en%20Costa%20Rica');
  await expect(page.getByRole('button',{name:'Mostrar pestaña Navegador'})).toBeVisible();
  await address.fill('example.com'); await browser.getByRole('button',{name:'Buscar o navegar',exact:true}).click();
  await expect(address).toHaveValue('https://example.com/');
  await browser.getByRole('button',{name:'Nueva pestaña del navegador'}).click();
  await browser.getByRole('button',{name:'Volver en el navegador'}).click();
  await address.fill('javascript:alert(1)'); await browser.getByRole('button',{name:'Buscar o navegar',exact:true}).click();
  await expect(browser.getByRole('alert')).toContainText('Solo se admiten');
  await page.getByRole('button',{name:'Cerrar pestaña Navegador',exact:true}).click();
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
    const snapshot = () => ({session_id:'audit',url,title:'Página de auditoría',width:1000,height:700,elements:[],paint:[],capabilities:[],screenshot:'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jw1sAAAAASUVORK5CYII='});
    (window as any).__TAURI_INTERNALS__.invoke = async (command: string,args: any) => {
      if (command !== 'internet_browser') return original(command,args);
      if (args.action === 'open' || args.action === 'close') return {};
      if (args.action === 'tabs') return [{id:'audit',title:'Página de auditoría',url,active:true}];
      if (args.action === 'navigate') {
        if (++count === 1) await new Promise<void>(resolve => (window as any).__releaseNavigation = resolve);
        url = args.data.url;
      }
      return snapshot();
    };
  });
  const search = async (q: string) => {
    await page.getByRole('button',{name:'Buscar o ejecutar',exact:true}).click();
    await page.getByRole('textbox',{name:'Buscar o ejecutar',exact:true}).fill(q);
    await page.keyboard.press('Enter');
  };
  await search('primera consulta');
  const browser = page.getByRole('region',{name:'Ventana Navegador',exact:true});
  await expect(browser.getByRole('status')).toHaveText('Cargando…');
  await search('segunda consulta');
  await page.evaluate(() => (window as any).__releaseNavigation());
  const address = browser.getByRole('textbox',{name:'Buscar en Internet o introducir dirección'});
  await expect(address).toHaveValue('https://www.google.com/search?q=segunda%20consulta');
  await address.fill('mi dirección todavía sin enviar');
  await page.clock.fastForward(3000);
  await expect(address).toHaveValue('mi dirección todavía sin enviar');
  await expect(browser.getByRole('status')).toHaveCount(0);
  await page.setViewportSize({width:390,height:650});
  const contents = browser.locator('.ventana-contenido');
  expect(await contents.evaluate(el => el.scrollHeight <= el.clientHeight + 1)).toBe(true);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.screenshot({path:info.outputPath('internet-mobile-audit.png')});
  await page.getByRole('button',{name:'Trabajo, 1 te necesitan',exact:true}).click();
  await expect(page.getByRole('button',{name:'Mostrar pestaña Navegador'}).locator('..')).not.toHaveClass(/activa/);
});

test('header navigation stays inside tablet and mobile widths with large text', async ({ page }) => {
  await prepareAppearance(page,'dark');
  for (const scale of [1,1.5]) {
    await page.evaluate(s => document.documentElement.style.setProperty('--escala-texto',String(s)),scale);
    for (const width of [390,768,900,1024]) {
      await page.setViewportSize({width,height:844});
      const fits = await page.locator('.titulo').evaluate(el => el.scrollWidth <= el.clientWidth + 1);
      expect(fits, `header at ${width}px and text scale ${scale}`).toBe(true);
      const theme = await page.getByRole('button',{name:'Activar modo claro',exact:true}).boundingBox();
      expect(theme!.x + theme!.width).toBeLessThanOrEqual(width);
      await expect(page.getByRole('button',{name:'Buscar en navegador',exact:true})).toBeVisible();
    }
  }
});
