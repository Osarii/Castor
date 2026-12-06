export function abrirMenuProyecto(evento: MouseEvent | KeyboardEvent) {
  const menu = (evento.currentTarget as HTMLElement).closest('[data-menu-proyecto]')?.querySelector<HTMLElement>('summary[data-opciones-proyecto]');
  if (!menu) return;
  evento.preventDefault();
  evento.stopPropagation();
  menu.focus({ preventScroll: true });
  menu.click();
}
