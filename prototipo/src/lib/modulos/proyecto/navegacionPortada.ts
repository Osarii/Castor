/** Usa los controles accesibles de Fases sin cambiar su implementación ni su estado local. */
export function abrirEvidenciaPortada(nav: { tarea: string | null; pestana: string }, tarea: string, fase: string) {
  let observador: MutationObserver | undefined;
  let plazo: ReturnType<typeof setTimeout> | undefined;
  function detener() { observador?.disconnect(); clearTimeout(plazo); }
  function seleccionar() {
    if (nav.tarea !== tarea || nav.pestana !== 'fases') { detener(); return; }
    const cabecera = Array.from(document.querySelectorAll<HTMLElement>('[data-fase-id]'))
      .find(nodo => nodo.dataset.faseId === fase && nodo.getAttribute('aria-current') === 'true');
    const evidencia = cabecera?.closest('[data-fase-entidad]')?.querySelector<HTMLButtonElement>('[role="tab"][id$="-Evidencia"]');
    if (!evidencia) return;
    detener();
    evidencia.click();
    evidencia.focus();
  }
  observador = new MutationObserver(seleccionar);
  observador.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['aria-current'] });
  plazo = setTimeout(detener, 2000);
  seleccionar();
}
