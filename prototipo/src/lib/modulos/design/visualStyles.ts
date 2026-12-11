import { COLOR_NEGRO_CONTENIDO } from '$lib/ui/tokensContenido';
export const visualGroups = [
  {
    title: "Colores",
    fields: [
      ["color", "Texto", "color"],
      ["background-color", "Fondo", "color"],
    ],
  },
  {
    title: "Tipografía",
    fields: [
      ["font-family", "Familia", "text"],
      ["font-size", "Tamaño", "text"],
      ["font-weight", "Peso", "text"],
      ["line-height", "Interlineado", "text"],
    ],
  },
  {
    title: "Espaciado y tamaño",
    fields: [
      ["padding", "Relleno interior", "text"],
      ["margin", "Margen exterior", "text"],
      ["gap", "Separación", "text"],
      ["width", "Ancho", "text"],
      ["max-width", "Ancho máximo", "text"],
      ["height", "Alto", "text"],
    ],
  },
  {
    title: "Bordes y sombra",
    fields: [
      ["border", "Borde", "text"],
      ["border-radius", "Radio de esquina", "text"],
      ["box-shadow", "Sombra", "text"],
    ],
  },
  {
    title: "Distribución",
    fields: [
      ["display", "Tipo de layout", "layout"],
      ["flex-direction", "Dirección", "direction"],
      ["justify-content", "Alineación horizontal", "justify"],
      ["align-items", "Alineación vertical", "align"],
      ["grid-template-columns", "Columnas de grid", "text"],
    ],
  },
] as const;
export const visualProperties = new Set<string>(
  visualGroups.flatMap((group) => group.fields.map((field) => field[0])),
);
export function changedStyles(
  original: Record<string, string>,
  draft: Record<string, string>,
) {
  return Object.entries(draft).filter(
    ([property, value]) =>
      visualProperties.has(property) &&
      value.trim() !== "" &&
      value.trim() !== (original[property] ?? "").trim(),
  );
}
export function visualInstruction(
  selector: string,
  original: Record<string, string>,
  draft: Record<string, string>,
): string {
  const changes = changedStyles(original, draft);
  if (!changes.length) throw new Error("Modifica al menos una propiedad.");
  if (changes.some(([, value]) => value.length > 200))
    throw new Error("Los valores deben tener como máximo 200 caracteres.");
  return `Aplica estos cambios visuales al código fuente que genera el elemento ${selector}.\n${changes.map(([property, value]) => `${property}: ${value.trim()}; (valor computado actual: ${original[property] || "no disponible"})`).join("\n")}\nConserva el contenido, la lógica, la accesibilidad y el comportamiento responsive. Los valores computados sirven de referencia; localiza y modifica las declaraciones reales, sin añadir overrides globales innecesarios. Verifica el resultado.`;
}
export function colorHex(value: string): string {
  if (/^#[\da-f]{6}$/i.test(value)) return value;
  const match = value.match(/^rgba?\(\s*(\d+)[,\s]+(\d+)[,\s]+(\d+)/i);
  return match
    ? "#" +
        match
          .slice(1, 4)
          .map((n) => Math.min(255, Number(n)).toString(16).padStart(2, "0"))
          .join("")
    : COLOR_NEGRO_CONTENIDO;
}
