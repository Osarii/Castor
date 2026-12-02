export function previewPoint(
  page: { width: number; height: number },
  rect: { x: number; y: number; width: number; height: number },
  pointer: { clientX: number; clientY: number },
) {
  if (!(page.width > 0 && page.height > 0 && rect.width > 0 && rect.height > 0)) return null;
  return {
    x: ((pointer.clientX - rect.x) * page.width) / rect.width,
    y: ((pointer.clientY - rect.y) * page.height) / rect.height,
  };
}
