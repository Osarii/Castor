import { expect, test } from 'bun:test';
import { contrastRatio, tokensClaro, tokensOscuro } from '../../../scripts/contraste';

for (const [tema, tokens] of [['oscuro', tokensOscuro], ['claro', tokensClaro]] as const) {
  test(`las superficies ${tema} conservan el contraste de Quimera`, () => {
    expect(tokens.centro).toBe(tokens.bg);
    expect(tokens.lado).toBe(tokens['workspace-nav']);
    expect(tokens.panel).not.toBe(tokens.centro);
    for (const superficie of ['riel', 'lado', 'centro', 'workspace-nav', 'panel', 'panel-2', 'campo']) {
      expect(tokens[superficie]).toMatch(/^#[0-9a-f]{6}$/);
      for (const texto of ['txt', 'txt2', 'txt3', 'pri-t']) {
        expect(contrastRatio(tokens[texto], tokens[superficie]), `${texto} / ${superficie}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });
}
