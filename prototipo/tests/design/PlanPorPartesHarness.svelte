<script lang="ts">
  import '../../src/app.css';
  import { mockIPC } from '@tauri-apps/api/mocks';
  import FasesPrevistas from '../../src/lib/modulos/persistente/FasesPrevistas.svelte';
  import { elegirTema } from '../../src/lib/estado/tema.svelte';
  import type { AvancePorPartes, PlanRevisable, RevisionFases } from '../../src/lib/servicios/vistaFases';

  const pedido = '- Registrá una entrada con fecha, ubicación y cantidad, y permití revisar todos los campos.\n'.repeat(50);
  /** F1 a F3 cubiertos, F4 y F5 olvidados y F6 fuera. */
  const plan: PlanRevisable = {
    fases: [1, 2, 3].map(n => ({ id: `fase-${n}`, titulo: `Grupo ${n}`, area: 'docs', objetivo: `Documentar el grupo ${n}`,
      detalle: '', archivos: [`${n}.md`], pasos: ['Redactar', 'Revisar'], criterios: [`Incluye el grupo ${n}`],
      cubre: [{ punto: `F${n}`, criterio: 1 }] })),
    cobertura: {
      puntos: [1, 2, 3, 4, 5, 6].map(n => ({ id: `F${n}`, texto: `- Texto original ${n}\n`, titulos: [0] })),
      titulos: ['# Inventario del taller'],
      fuera: [{ id: 'F6', tipo: 'proceso', motivo: 'Orden de trabajo' }],
      datos: { palabras_skills: [], datos_faltantes: [{ clave: 'moneda', pregunta: '¿Qué moneda usa el taller?', obligatorio: true, fase: 'fase-2' }] },
    },
  };
  let abierto = $state(true);
  let consultas = $state(0);
  let creado = $state('');
  let terminar: (() => void) | undefined;
  const borrador = { proveedorPlan: 'gemini' as const, original: pedido, aceptado: pedido,
    confirmado: true, cuentaPlanificacion: '', modeloPlan: '' };
  elegirTema(new URLSearchParams(location.search).get('tema') === 'light' ? 'light' : 'dark');
  mockIPC((comando, args) => {
    if (comando === 'planificar_fases') {
      consultas += 1;
      (args as { avance: { onmessage: (v: AvancePorPartes) => void } }).avance.onmessage({ etapa: 'faltantes', cantidad: 3 });
      return new Promise(resolve => { terminar = () => resolve(plan); });
    }
    return [];
  }, { shouldMockEvents: true });
  const crear = async ({ revisionPuntos, fasesEditadas }: RevisionFases) => {
    creado = JSON.stringify({ revisionPuntos, criterios: fasesEditadas?.map(f => f.criterios) });
  };
</script>

<button onclick={() => (abierto = !abierto)}>{abierto ? 'Cerrar borrador' : 'Abrir borrador'}</button>
<button onclick={() => terminar?.()}>Terminar consulta simulada</button>
<output aria-label="Consultas">{consultas}</output>
<output aria-label="Creado">{creado}</output>
{#if abierto}
  <main>
    <FasesPrevistas prompt={pedido} repo="/repo-simulado" agente="gemini" concurrenciaMaximaFases={2}
      revisarAntesDePlanificar borradorPlan={borrador} onCrear={crear} />
  </main>
{/if}
