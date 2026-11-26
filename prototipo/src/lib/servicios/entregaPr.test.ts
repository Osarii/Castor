import { expect, test } from 'bun:test';
import { confirmarPlan, type PlanPR } from './entregaPr';

test('la confirmación usa exactamente los datos del plan visible', () => {
  const plan = { url: 'https://github.com/a/b.git', rama: 'castor/pr/uno', commit: 'a'.repeat(40), huella: 'h', remoto: 'origin', rama_base: 'main', sha_base: 'b'.repeat(40), commits: [], archivos: [], hooks: [], titulo: 'Título', cuerpo: 'Cuerpo' } satisfies PlanPR;
  expect(confirmarPlan(plan)).toEqual({ confirmado: true, url: plan.url, rama: plan.rama, commit: plan.commit, huella: plan.huella });
});
