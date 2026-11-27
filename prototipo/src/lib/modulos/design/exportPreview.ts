import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Snapshot } from "./service";
export async function exportPreview(page: Snapshot | null, svg: Element | null): Promise<string> {
  let png = page?.screenshot;
  if (svg) {
    const copy = svg.cloneNode(true) as SVGElement;
    copy.setAttribute("xmlns", "http://www.w3.org/2000/svg");
    copy.querySelectorAll(".selection,title").forEach(e => e.remove());
    const box = copy.getAttribute("viewBox")?.split(/\s+/).map(Number);
    const width = box?.[2] ?? page?.width ?? 0, height = box?.[3] ?? page?.height ?? 0;
    if (!width || !height) throw new Error("Dimensiones de captura inválidas.");
    copy.setAttribute("width", String(width));
    copy.setAttribute("height", String(height));
    const href = URL.createObjectURL(new Blob([new XMLSerializer().serializeToString(copy)], { type: "image/svg+xml" }));
    try {
      const image = new Image();
      image.src = href;
      await image.decode();
      const canvas = document.createElement("canvas");
      canvas.width = width; canvas.height = height;
      const context = canvas.getContext("2d");
      if (!context) throw new Error("No se pudo preparar la captura.");
      context.drawImage(image, 0, 0);
      png = canvas.toDataURL("image/png").split(",")[1];
    } finally { URL.revokeObjectURL(href); }
  }
  if (!png) throw new Error("No hay captura disponible. Actualiza la vista primero.");
  if (isTauri()) {
    const path = await invoke<string>("export_design_capture", { png });
    return `Captura guardada en ${path}`;
  }
  const bytes = Uint8Array.from(atob(png), c => c.charCodeAt(0));
  const href = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
  const link = document.createElement("a");
  link.href = href; link.download = "quimera-capture.png";
  document.body.append(link); link.click(); link.remove();
  setTimeout(() => URL.revokeObjectURL(href), 1000);
  return "Descarga de captura iniciada.";
}
