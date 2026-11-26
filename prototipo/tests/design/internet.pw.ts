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
