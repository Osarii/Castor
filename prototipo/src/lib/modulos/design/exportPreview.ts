import type { Snapshot } from "./service";
export function exportPreview(page: Snapshot | null, svg: Element | null) {
  if (page?.screenshot) {
    const link = document.createElement("a");
    link.href = "data:image/png;base64," + page.screenshot;
    link.download = "castor-capture.png";
    link.click();
    return;
  }
  if (!svg) return;
  const copy = svg.cloneNode(true) as SVGElement;
  copy.querySelectorAll(".selection,title").forEach((e) => e.remove());
  const href = URL.createObjectURL(
    new Blob([new XMLSerializer().serializeToString(copy)], {
      type: "image/svg+xml",
    }),
  );
  const link = document.createElement("a");
  link.href = href;
  link.download = "lodge-capture.svg";
  link.click();
  setTimeout(() => URL.revokeObjectURL(href), 1000);
}
