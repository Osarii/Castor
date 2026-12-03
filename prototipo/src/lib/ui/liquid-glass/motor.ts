export type Material = 'clear' | 'regular';
export type Appearance = 'light' | 'dark';
export type Motion = 'full' | 'reduced' | 'none';
export type Mode = 'auto' | 'refract' | 'frost';
export type Engine = 'gecko' | 'chromium' | 'webkit';
export type RGB = readonly [number, number, number];
type Point = readonly [number, number];

type Agent = {
  userAgent: string;
  userAgentData?: { brands: readonly { brand: string }[] };
};

export function detectEngine(agent: Agent): Engine {
  if (/Firefox/i.test(agent.userAgent)) return 'gecko';
  if (agent.userAgentData?.brands.some(({ brand }) => /Chromium|Chrome|Edge/i.test(brand))) return 'chromium';
  return /(?:Chrome|Chromium|Edg|SamsungBrowser)\/\d+/i.test(agent.userAgent) ? 'chromium' : 'webkit';
}

export function resolveMode(mode: Mode, engine: Engine) {
  return mode === 'auto' ? (engine === 'chromium' ? 'refract' : 'frost') : mode;
}

export const sat = (value: number) => Math.max(0, Math.min(1, value));

export class Cache<T> {
  #entries = new Map<string, T>();
  constructor(private readonly capacity: number) {}

  get(key: string, create: () => T): T {
    if (this.#entries.has(key)) {
      const entry = this.#entries.get(key)!;
      this.#entries.delete(key);
      this.#entries.set(key, entry);
      return entry;
    }
    const entry = create();
    this.#entries.set(key, entry);
    if (this.#entries.size > this.capacity) this.#entries.delete(this.#entries.keys().next().value!);
    return entry;
  }
}

type Spring = { frequency: number; damping: number };
export type SpringState = { value: number; velocity: number };

export function spring(duration: number, bounce: number): Spring {
  return { frequency: 2 * Math.PI / duration, damping: bounce >= 0 ? 1 - bounce : 1 / (1 + bounce) };
}

export function stepSpring(state: SpringState, target: number, dt: number, { frequency: w, damping }: Spring): SpringState {
  const offset = state.value - target;
  const velocity = state.velocity;
  const decay = damping * w;

  if (Math.abs(damping - 1) < 1e-4) {
    const b = velocity + w * offset;
    const envelope = Math.exp(-w * dt);
    return { value: target + (offset + b * dt) * envelope, velocity: (velocity - w * b * dt) * envelope };
  }
  if (damping < 1) {
    const q = w * Math.sqrt(1 - damping ** 2);
    const b = (velocity + decay * offset) / q;
    const cos = Math.cos(q * dt), sin = Math.sin(q * dt);
    const wave = offset * cos + b * sin;
    const envelope = Math.exp(-decay * dt);
    return {
      value: target + wave * envelope,
      velocity: (q * (b * cos - offset * sin) - decay * wave) * envelope,
    };
  }
  const q = w * Math.sqrt(damping ** 2 - 1);
  const slow = -decay + q, fast = -decay - q;
  const a = (velocity - fast * offset) / (slow - fast);
  const first = a * Math.exp(slow * dt), second = (offset - a) * Math.exp(fast * dt);
  return { value: target + first + second, velocity: slow * first + fast * second };
}

export function rubberBand(offset: number, limit: number, resistance = .55) {
  const distance = Math.abs(offset) * resistance;
  return Math.sign(offset) * limit * distance / (limit + distance || 1);
}

type Segment = { x: number; y: number; dx: number; dy: number; inverseLengthSquared: number; nx: number; ny: number };
export type Contour = {
  width: number; height: number; radius: number; reach: number; capsule: boolean;
  polygon: string; corner: Segment[];
};

const contours = new Cache<Contour>(256);
const SMOOTHING = .8125;

function cubic(t: number, a: number, b: number, c: number, d: number) {
  const s = 1 - t;
  return s ** 3 * a + 3 * s ** 2 * t * b + 3 * s * t ** 2 * c + t ** 3 * d;
}

// Se calcula la esquina superior derecha en un cuadrado local de lado p.
function cornerPoints(r: number, p: number): Point[] {
  if (!r) return [[0, 0]];
  const smoothing = p / r - 1;
  const angle = Math.PI * smoothing / 4;
  const arc = Math.PI / 2 - 2 * angle;
  const i = Math.sin(arc / 2) * r * Math.SQRT2;
  const g = r * Math.tan(angle / 2);
  const c = g * Math.cos(angle), d = g * Math.sin(angle);
  const b = (p - i - c - d) / 3, a = 2 * b;
  const start = a + b + c;
  const curve: Point[] = Array.from({ length: 25 }, (_, index) => {
    const t = index / 24;
    return [cubic(t, 0, a, a + b, start), d * t ** 3];
  });
  const points = [...curve];
  const cx = start - r * Math.sin(angle);
  const cy = d + r * Math.cos(angle);
  for (let index = 1; index <= 8; index++) {
    const theta = angle + arc * index / 8;
    points.push([cx + r * Math.sin(theta), cy - r * Math.cos(theta)]);
  }
  for (let index = 23; index >= 0; index--) {
    const [x, y] = curve[index];
    points.push([p - y, p - x]);
  }
  return points;
}

export function contour(width: number, height: number, requestedRadius: number): Contour {
  const budget = Math.min(width, height) / 2;
  const radius = Math.max(0, Math.min(budget, requestedRadius));
  return contours.get(`${width}|${height}|${radius}`, () => {
    const reach = Math.min(budget, (1 + SMOOTHING) * radius);
    const points = cornerPoints(radius, reach);
    const topRight: Point[] = points.map(([x, y]) => [width - reach + x, y]);
    const reversed = [...topRight].reverse();
    const vertices = [
      ...topRight,
      ...reversed.map(([x, y]) => [x, height - y]),
      ...topRight.map(([x, y]) => [width - x, height - y]),
      ...reversed.map(([x, y]) => [width - x, y]),
    ];
    const polygon = `polygon(${vertices.map(([x, y]) => `${x.toFixed(3)}px ${y.toFixed(3)}px`).join(',')})`;
    const corner: Segment[] = [];
    for (let index = 1; index < topRight.length; index++) {
      const [x, y] = topRight[index - 1];
      const dx = topRight[index][0] - x, dy = topRight[index][1] - y;
      const length = Math.hypot(dx, dy);
      if (length > 1e-8) corner.push({ x, y, dx, dy, inverseLengthSquared: 1 / length ** 2, nx: dy / length, ny: -dx / length });
    }
    return { width, height, radius, reach, capsule: width >= 2 * height && height / 2 - radius <= .5, polygon, corner };
  });
}

export type Sample = { d: number; nx: number; ny: number };

// La simetría reduce la búsqueda a dos rectas y a los segmentos de una esquina.
export function sampleContour(shape: Contour, x: number, y: number, result: Sample = { d: 0, nx: 0, ny: 0 }): Sample {
  const { width, height, reach, corner } = shape;
  const flipX = x < width / 2, flipY = y > height / 2;
  if (flipX) x = width - x;
  if (flipY) y = height - y;
  const left = width - reach;
  const topDx = Math.max(0, x - left);
  const rightDy = Math.min(0, y - reach);
  let dx = topDx, dy = y, nx = 0, ny = -1;
  let closest = dx ** 2 + dy ** 2;
  const right = (x - width) ** 2 + rightDy ** 2;
  if (right < closest) {
    dx = x - width; dy = rightDy; nx = 1; ny = 0;
    closest = right;
  }

  const boxDistance = Math.max(0, left - x, x - width) ** 2 + Math.max(0, -y, y - reach) ** 2;
  if (boxDistance <= closest) {
    for (const segment of corner) {
      const sx = x - segment.x, sy = y - segment.y;
      const t = sat((sx * segment.dx + sy * segment.dy) * segment.inverseLengthSquared);
      const px = sx - t * segment.dx, py = sy - t * segment.dy;
      const distance = px ** 2 + py ** 2;
      if (distance < closest) {
        closest = distance;
        dx = px; dy = py; nx = segment.nx; ny = segment.ny;
      }
    }
  }

  const distance = Math.sqrt(closest);
  const sign = dx * nx + dy * ny < 0 ? -1 : 1;
  result.d = distance * sign;
  result.nx = (distance ? dx / result.d : nx) * (flipX ? -1 : 1);
  result.ny = (distance ? dy / result.d : ny) * (flipY ? -1 : 1);
  return result;
}

export function rasterScale(width: number, height: number, dpr: number) {
  return width * height > 250_000 ? .5 : Math.min(Math.max(dpr, 1), 2);
}

export function paintField(data: Uint8ClampedArray, width: number, height: number, shape: Contour, bezel: number) {
  const sample = { d: 0, nx: 0, ny: 0 };
  const scaleX = shape.width / width, scaleY = shape.height / height;
  for (let row = 0, index = 0; row < height; row++) {
    for (let col = 0; col < width; col++, index += 4) {
      const { d, nx, ny } = sampleContour(shape, (col + .5) * scaleX, (row + .5) * scaleY, sample);
      const depth = bezel ? sat(-d / bezel) : Number(d < 0);
      const edge = d < -(bezel + 4) ? 0 : 1 - sat(Math.sqrt((2 - depth) * depth));
      data[index] = 255 * (.5 - nx * edge * .5);
      data[index + 1] = 255 * (.5 - ny * edge * .5);
      data[index + 2] = 128;
      data[index + 3] = 255 * sat(.5 - d);
    }
  }
}

const specularLimit = Math.cos(1.08), shadeLimit = Math.cos(.98);

export function paintRim(highlights: Uint8ClampedArray, shades: Uint8ClampedArray, width: number, height: number, shape: Contour, margin: number, appearance: Appearance) {
  const sample = { d: 0, nx: 0, ny: 0 };
  const scaleX = (shape.width + 2 * margin) / width, scaleY = (shape.height + 2 * margin) / height;
  for (let row = 0, index = 0; row < height; row++) {
    for (let col = 0; col < width; col++, index += 4) {
      const { d, nx, ny } = sampleContour(shape, (col + .5) * scaleX - margin, (row + .5) * scaleY - margin, sample);
      const stroke = sat(.5 - d) * sat(d + 1.65);
      if (!stroke) continue;
      const specular = sat((Math.abs(ny) - specularLimit) / (1 - specularLimit)) ** 1.25;
      const diffuse = .18 * Math.abs(ny);
      const lateral = sat((Math.abs(nx) - shadeLimit) / (1 - shadeLimit));
      const highlight = sat(specular + diffuse) * stroke * (appearance === 'dark' ? .82 : 1);
      const shade = lateral * stroke * (appearance === 'dark' ? .6 : .48);
      highlights[index] = highlights[index + 1] = highlights[index + 2] = 255;
      highlights[index + 3] = 255 * highlight;
      shades[index + 3] = 255 * shade;
    }
  }
}

export function parseTint(tint?: string): RGB | undefined {
  if (!tint || !/^#[0-9a-f]{6}$/i.test(tint)) return;
  const channel = (offset: number) => parseInt(tint.slice(offset, offset + 2), 16) / 255;
  return [channel(1), channel(3), channel(5)];
}

const regular = {
  light: { fillSigma: 15, fillOpacity: .34, tone: [.36, .67, -.1113, 1.1031] },
  dark: { fillSigma: 14, fillOpacity: .65, tone: [.105, .83, -.2091, 1.0648] },
};

export function toneTable(material: Material, appearance: Appearance, tint = 1) {
  const [a, b, q, gain] = regular[appearance].tone;
  const lift = appearance === 'light' ? .18 : .15;
  return Array.from({ length: 33 }, (_, index) => {
    const v = index / 32;
    const tone = material === 'clear' ? v + lift * (1 - v) ** 3 - .2 * v ** 3 : (a + b * v + q * v ** 2) * gain;
    return sat(tone * (.85 + .15 * tint));
  });
}

export type ImagePart = { url: string; x: number; width: number };
export type FilterOptions = {
  width: number; height: number; field: ImagePart[]; material: Material; appearance: Appearance;
  refraction: number; dispersion: number; saturation: number; tint?: RGB;
};

export function filterMarkup({ width, height, field, material, appearance, refraction, dispersion, saturation, tint }: FilterOptions) {
  const images = field.map(({ url, x, width: partWidth }, index) =>
    `<feImage href="${url}" x="${x}" y="0" width="${partWidth}" height="${height}" preserveAspectRatio="none" result="${field.length === 1 ? 'field' : `part${index}`}" />`);
  const nodes = [...images];
  if (field.length > 1) nodes.push(`<feMerge result="field">${field.map((_, index) => `<feMergeNode in="part${index}" />`).join('')}</feMerge>`);

  let source = 'SourceGraphic';
  if (material === 'regular') {
    const { fillSigma, fillOpacity } = regular[appearance];
    nodes.push(
      '<feGaussianBlur in="SourceGraphic" stdDeviation="4.5" edgeMode="duplicate" result="base" />',
      `<feGaussianBlur in="SourceGraphic" stdDeviation="${fillSigma}" edgeMode="duplicate" result="fill" />`,
      `<feBlend in="base" in2="fill" mode="${appearance === 'light' ? 'lighten' : 'darken'}" result="blend" />`,
      `<feComposite in="blend" in2="base" operator="arithmetic" k2="${fillOpacity}" k3="${1 - fillOpacity}" result="regular" />`,
    );
    source = 'regular';
  }

  const scale = refraction * 2;
  const spread = sat(dispersion);
  const displace = (amount: number, result: string) =>
    `<feDisplacementMap in="${source}" in2="field" scale="${amount}" xChannelSelector="R" yChannelSelector="G" result="${result}" />`;

  if (spread) {
    const channels = [1 + spread, 1, 1 - spread];
    for (const [index, amount] of channels.entries()) {
      nodes.push(displace(scale * amount, `disp${index}`));
      const matrix = Array.from({ length: 20 }, (_, cell) => Number(cell === index * 6 || cell === 18)).join(' ');
      nodes.push(`<feColorMatrix in="disp${index}" type="matrix" values="${matrix}" result="rgb${index}" />`);
    }
    nodes.push('<feBlend in="rgb0" in2="rgb1" mode="screen" result="rg" />', '<feBlend in="rg" in2="rgb2" mode="screen" result="lens" />');
  } else {
    nodes.push(displace(scale, 'lens'));
  }

  const table = (channel: string, factor?: number) =>
    `<feFunc${channel} type="table" tableValues="${toneTable(material, appearance, factor).map(v => v.toFixed(5)).join(' ')}" />`;
  const clearTint = material === 'clear' ? tint : undefined;
  nodes.push(`<feComponentTransfer in="lens">${table('R', clearTint?.[0])}${table('G', clearTint?.[1])}${table('B', clearTint?.[2])}</feComponentTransfer>`);
  if (material === 'regular') {
    nodes.push(`<feColorMatrix type="saturate" values="${saturation}" />`);
    if (tint) {
      const values = tint.map((factor, channel) => Array.from({ length: 5 }, (_, cell) =>
        cell === channel ? .85 + .15 * factor : 0).join(' '));
      nodes.push(`<feColorMatrix type="matrix" values="${values.join(' ')} 0 0 0 1 0" />`);
    }
  }
  nodes.push('<feComposite in2="field" operator="in" />');
  return `<filter filterUnits="userSpaceOnUse" primitiveUnits="userSpaceOnUse" x="0" y="0" width="${width}" height="${height}" color-interpolation-filters="sRGB">${nodes.join('')}</filter>`;
}
