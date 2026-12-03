import { Cache, contour, filterMarkup, paintField, paintRim } from './motor';
import type { Appearance, Contour, FilterOptions, ImagePart } from './motor';

const SVG = 'http://www.w3.org/2000/svg';
const MARGIN = 2;
const fields = new Cache<string[]>(64);
const rims = new Cache<{ highlights: string[]; shades: string[] }>(64);

function canvas(width: number, height: number) {
  const element = document.createElement('canvas');
  element.width = width;
  element.height = height;
  return element.getContext('2d')!;
}

function bake(shape: Contour, scale: number, margin: number, paint: (width: number, height: number) => ImageData[]) {
  const height = Math.max(1, Math.round((shape.height + 2 * margin) * scale));
  const cap = Math.round(shape.height * scale);
  const padding = Math.round(margin * scale);
  const width = shape.capsule ? 3 * cap + 2 * padding : Math.max(1, Math.round((shape.width + 2 * margin) * scale));
  const context = canvas(width, height);
  return paint(width, height).map(image => {
    context.putImageData(image, 0, 0);
    if (!shape.capsule) return [context.canvas.toDataURL()];
    const side = cap + padding;
    return [[0, side], [side, cap], [side + cap, side]].map(([x, width]) => {
      const slice = canvas(width, height);
      slice.drawImage(context.canvas, x, 0, width, height, 0, 0, width, height);
      return slice.canvas.toDataURL();
    });
  });
}

function parts(urls: string[], shape: Contour, margin: number): ImagePart[] {
  if (urls.length === 1) return [{ url: urls[0], x: -margin, width: shape.width + 2 * margin }];
  const side = shape.height;
  return [
    { url: urls[0], x: -margin, width: side + margin },
    { url: urls[1], x: side, width: shape.width - 2 * side },
    { url: urls[2], x: shape.width - side, width: side + margin },
  ].filter(part => part.width > 0);
}

function bakingShape(shape: Contour) {
  return shape.capsule ? contour(3 * shape.height, shape.height, shape.radius) : shape;
}

function key(shape: Contour, scale: number) {
  return `${shape.width}|${shape.height}|${shape.radius}|${scale}`;
}

export function displacement(shape: Contour, scale: number, bezel: number) {
  const base = bakingShape(shape);
  const urls = fields.get(`${key(base, scale)}|${bezel}`, () => bake(base, scale, 0, (width, height) => {
    const image = new ImageData(width, height);
    paintField(image.data, width, height, base, bezel);
    return [image];
  })[0]);
  return parts(urls, shape, 0);
}

export function rim(shape: Contour, scale: number, appearance: Appearance) {
  const base = bakingShape(shape);
  const { highlights, shades } = rims.get(`${key(base, scale)}|${appearance}`, () => {
    const [highlights, shades] = bake(base, scale, MARGIN, (width, height) => {
      const light = new ImageData(width, height), shade = new ImageData(width, height);
      paintRim(light.data, shade.data, width, height, base, MARGIN, appearance);
      return [light, shade];
    });
    return { highlights, shades };
  });
  return { highlights: parts(highlights, shape, MARGIN), shades: parts(shades, shape, MARGIN), margin: MARGIN };
}

let bank: SVGSVGElement | undefined;
let nextId = 0;
const filters = new Map<string, { element: SVGFilterElement; references: number }>();

export function retainFilter(key: string, options: () => FilterOptions) {
  let entry = filters.get(key);
  if (!entry) {
    if (!bank) {
      bank = document.createElementNS(SVG, 'svg');
      bank.setAttribute('aria-hidden', 'true');
      bank.setAttribute('width', '0');
      bank.setAttribute('height', '0');
      bank.style.cssText = 'position:absolute;pointer-events:none';
      document.body.append(bank);
    }
    const holder = document.createElementNS(SVG, 'defs');
    holder.innerHTML = filterMarkup(options());
    const element = holder.firstElementChild as SVGFilterElement;
    element.id = `quimera-liquid-glass-${++nextId}`;
    bank.append(element);
    entry = { element, references: 0 };
    filters.set(key, entry);
  }

  const retained = entry;
  retained.references++;
  return {
    id: retained.element.id,
    release() {
      if (--retained.references) return;
      retained.element.remove();
      filters.delete(key);
      if (!filters.size) {
        bank?.remove();
        bank = undefined;
      }
    },
  };
}
