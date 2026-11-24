import type { ReporteEscucha } from '$lib/servicios/escucha';

export function filtrarReportes(reportes: ReporteEscucha[], consulta: string, filtroEstado: string, filtroTipo: string, filtroPrioridad: string) {
    let lista = reportes;
    const q = consulta.trim().toLowerCase();

    if (q) {
      lista = lista.filter((r) => {
        const idCorto = r.id.slice(0, 8).toLowerCase();
        return (
          idCorto.includes(q) ||
          r.title.toLowerCase().includes(q) ||
          r.description.toLowerCase().includes(q) ||
          (r.steps && r.steps.toLowerCase().includes(q)) ||
          (r.expected && r.expected.toLowerCase().includes(q)) ||
          (r.name && r.name.toLowerCase().includes(q)) ||
          (r.email && r.email.toLowerCase().includes(q))
        );
      });
    }

    if (filtroEstado !== 'todos') {
      lista = lista.filter((r) => r.status === filtroEstado);
    }
    if (filtroTipo !== 'todos') {
      lista = lista.filter((r) => r.kind === filtroTipo);
    }
    if (filtroPrioridad !== 'todos') {
      lista = lista.filter((r) => r.priority === filtroPrioridad);
    }

    return lista;
}
