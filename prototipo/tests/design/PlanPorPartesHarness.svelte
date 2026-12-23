<script lang="ts">
  import '../../src/app.css';
  import { mockIPC } from '@tauri-apps/api/mocks';
  import FasesPrevistas from '../../src/lib/modulos/persistente/FasesPrevistas.svelte';
  import { elegirTema } from '../../src/lib/estado/tema.svelte';
  import type { AvancePorPartes, FasePrevista, RequisitoPlan, RevisionRequisitos } from '../../src/lib/servicios/vistaFases';

  const pedido = '- Registrá una entrada con fecha, ubicación y cantidad, y permití revisar todos los campos.\n'.repeat(50);
  const lista: RevisionRequisitos = {
    requisitos: [1, 2, 3].map(n => ({ id: `R${n}`, texto: `Requisito de prueba ${n}`, fragmentos: [`F${n}`], tipo: 'funcion' })),
    fragmentos: [1, 2, 3, 4].map(n => ({ id: `F${n}`, texto: `Texto original ${n}`, titulos: [0] })),
    contexto: [{ id: 'F4', motivo: 'Información del taller' }],
    titulos: ['# Inventario del taller'],
  };
  let abierto = $state(true);
  let terminar: (() => void) | undefined;
  const borrador = { proveedorPlan: 'gemini' as const, original: pedido, aceptado: pedido,
    confirmado: true, cuentaPlanificacion: '', modeloPlan: '' };
  elegirTema(new URLSearchParams(location.search).get('tema') === 'light' ? 'light' : 'dark');
  mockIPC((comando, args) => {
    if (comando === 'extraer_requisitos_plan') return lista;
    if (comando === 'planificar_fases') {
      const entrada = args as { requisitosRevisados: RequisitoPlan[]; avance: { onmessage: (v: AvancePorPartes) => void } };
      entrada.avance.onmessage({ etapa: 'detalle', numero: 3, total: 3 });
      const fases: FasePrevista[] = [1, 2, 3].map(n => ({ id: `fase-${n}`, titulo: `Grupo ${n}`, area: 'docs',
        objetivo: `Documentar el grupo ${n}`, detalle: '', archivos: [`${n}.md`], pasos: ['Redactar', 'Revisar'],
        requisitos: entrada.requisitosRevisados.filter((_, i) => i % 3 === n - 1).map(r => r.id),
      }));
      return new Promise(resolve => { terminar = () => resolve(fases); });
    }
    return [];
  }, { shouldMockEvents: true });
</script>

<button onclick={() => (abierto = !abierto)}>{abierto ? 'Cerrar borrador' : 'Abrir borrador'}</button>
<button onclick={() => terminar?.()}>Terminar consulta simulada</button>
{#if abierto}
  <main>
    <FasesPrevistas prompt={pedido} repo="/repo-simulado" agente="gemini" concurrenciaMaximaFases={2}
      borradorPlan={borrador} onCrear={async () => {}} />
  </main>
{/if}
