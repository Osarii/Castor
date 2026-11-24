<script lang="ts">
  import LineaActividad from '$lib/ui/LineaActividad.svelte';
  import {
    resumenActividad,
    type GrupoActividad,
    type PasoActividadResumen,
    type PasoLineaActividad,
  } from '$lib/servicios/vistaCambios';
  import { actividadCorrida, convertirPasoActividad } from '$lib/servicios/vistaFases';

  let {
    mision,
    activa = true,
    titulo = 'Actividad en vivo',
  }: {
    mision: string;
    activa?: boolean;
    titulo?: string;
  } = $props();

  let pasos = $state<PasoLineaActividad[]>([]);
  let resumen = $state('Actividad en curso');

  function resumenLocal(lista: PasoLineaActividad[]): string {
    let comandos = 0;
    let ediciones = 0;
    let lecturas = 0;
    for (const p of lista) {
      if (p.tipo === 'exec') comandos += 1;
      else if (p.tipo === 'edit' || p.tipo === 'write' || p.tipo === 'patch') ediciones += 1;
      else if (p.tipo === 'read') lecturas += 1;
    }
    const partes: string[] = [];
    if (comandos > 0) partes.push(`Ejecutó ${comandos} ${comandos === 1 ? 'comando' : 'comandos'}`);
    if (ediciones > 0) partes.push(`editó ${ediciones} ${ediciones === 1 ? 'archivo' : 'archivos'}`);
    if (lecturas > 0) partes.push(`leyó ${lecturas} ${lecturas === 1 ? 'archivo' : 'archivos'}`);
    if (partes.length === 0) {
      return `${lista.length} ${lista.length === 1 ? 'acción registrada' : 'acciones registradas'}`;
    }
    const texto = partes.join(', ');
    return texto.charAt(0).toUpperCase() + texto.slice(1);
  }

  $effect(() => {
    const idMision = mision.trim();
    pasos = [];
    resumen = 'Actividad en curso';
    if (!idMision || !activa) return;

    let cancelado = false;
    let consultando = false;
    let desde = 0;

    async function consultar() {
      if (cancelado || consultando) return;
      if (typeof document !== 'undefined' && document.visibilityState === 'hidden') return;
      consultando = true;
      try {
        const res = await actividadCorrida(idMision, desde);
        if (cancelado) return;
        if (Array.isArray(res?.pasos) && res.pasos.length > 0) {
          const mapa = new Map<string, PasoLineaActividad>();
          for (const existente of pasos) mapa.set(existente.id, existente);
          for (const raw of res.pasos) {
            const convertido = convertirPasoActividad(raw);
            mapa.set(convertido.id, convertido);
          }
          const actualizados = Array.from(mapa.values());
          pasos = actualizados;
          desde = typeof res.total === 'number' ? res.total : actualizados.length;

          const paraResumen: PasoActividadResumen[] = actualizados.map((p) => ({
            tipo: p.tipo,
            ruta: p.ruta ?? null,
            fallo: Boolean(p.fallo),
          }));
          try {
            const texto = await resumenActividad(paraResumen);
            if (!cancelado) {
              resumen = texto?.trim() || resumenLocal(actualizados);
            }
          } catch {
            if (!cancelado) {
              resumen = resumenLocal(actualizados);
            }
          }
        }
      } catch {
        // Ignorar errores transitorios mientras la corrida avanza.
      } finally {
        consultando = false;
      }
    }

    void consultar();
    const intervalo = setInterval(() => void consultar(), 2000);
    return () => {
      cancelado = true;
      clearInterval(intervalo);
    };
  });

  const grupos = $derived<GrupoActividad[]>(
    pasos.length === 0
      ? []
      : [
          {
            id: `vivo-${mision}`,
            etiqueta: 'En vivo',
            resumen,
            pasos,
            abiertoInicial: true,
          },
        ],
  );
</script>

<div class="actividad-vivo">
  <LineaActividad
    {grupos}
    {titulo}
    vacioTexto="Esperando la primera acción del agente…"
  />
</div>

<style>
  .actividad-vivo {
    margin-top: 6px;
  }
</style>
