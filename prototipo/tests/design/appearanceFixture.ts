import { expect, type Page } from '@playwright/test';

export async function prepareAppearance(page: Page, theme: 'light' | 'dark') {
  await page.addInitScript((theme) => {
    localStorage.setItem('castor-tema', theme);
    (window as any).__appearanceCalls = [];
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (command: string, args: any) => {
        (window as any).__appearanceCalls.push({ command, args });
        if (command === 'sistema_macos') return false;
        if (command === 'concurrencia_fases_global') return 1;
        if (command === 'estado_git') return { rama: 'main', cambios: 0, adelante: 0, atras: 0 };
        if (command === 'buscar_casos') return { casos: [] };
        if (['cuentas_codex_listar', 'cuentas_agente_listar'].includes(command)) return [];
        if (command === 'listar_reuniones') return { sesiones: [] };
        if (command === 'objetivos' && args?.accion === 'listar') return [];
        throw new Error(`Operación no habilitada en la prueba visual: ${command}`);
      },
    };
  }, theme);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/tests/design/appearance.html');
  await expect(page.getByRole('heading', { name: 'Hoy', exact: true })).toBeVisible();
}

export async function abrirPaleta(page: Page, texto: string) {
  await page.keyboard.press('Meta+k');
  await page.getByRole('combobox', { name: 'Buscar o ejecutar' }).fill(texto);
}

export async function abrirAccesibilidad(page: Page) {
  await page.getByRole('button', { name: 'Cuenta y uso', exact: true }).click();
  await page.getByRole('navigation', { name: 'Pestañas de Cuenta y uso' }).getByRole('button', { name: 'Ajustes', exact: true }).click();
  await page.getByRole('button', { name: 'Accesibilidad', exact: true }).click();
}
