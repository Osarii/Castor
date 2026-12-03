import { rubberBand, sat, spring, stepSpring, type Motion } from './motor';

const PRESS = spring(.24, .2);
const RELEASE = spring(.5, .42);
const GLOW = spring(.42, 0);
const TRACK = spring(.18, 0);

type Draw = (time: number) => boolean;
const active = new Set<Draw>();
let frame: number | undefined;

function run(time: number) {
  frame = undefined;
  for (const draw of active) if (!draw(time)) active.delete(draw);
  if (active.size) frame = requestAnimationFrame(run);
}

function wake(draw: Draw) {
  active.add(draw);
  frame ??= requestAnimationFrame(run);
}

function sleep(draw: Draw) {
  active.delete(draw);
  if (active.size || frame === undefined) return;
  cancelAnimationFrame(frame);
  frame = undefined;
}

function channel(value: number) {
  return { value, velocity: 0, target: value };
}

export function interact(node: HTMLElement, control: HTMLElement, motion: Exclude<Motion, 'none'>) {
  const hover = matchMedia('(hover:hover) and (pointer:fine)');
  const listeners = new AbortController();
  let drag: AbortController | undefined;
  let origin: PointerEvent | undefined;
  let bounds: DOMRect | undefined;
  let hovered = false, pressed = false;
  let keyPressed: string | undefined;
  let previous: number | undefined;

  const scale = channel(1), x = channel(0), y = channel(0);
  const glow = channel(0), glowX = channel(.5), glowY = channel(.5);
  const properties = ['--lg-transform', '--lg-glow', '--lg-glow-x', '--lg-glow-y', '--lg-glow-size'];

  function clear() {
    for (const prop of properties) node.style.removeProperty(prop);
  }

  function draw(time: number) {
    const dt = (time - (previous ?? time - 1000 / 60)) / 1000;
    previous = time;
    let settled = true;
    for (const [state, spec] of [
      [scale, pressed ? PRESS : RELEASE], [x, pressed ? TRACK : RELEASE], [y, pressed ? TRACK : RELEASE],
      [glow, GLOW], [glowX, TRACK], [glowY, TRACK],
    ] as const) {
      const next = stepSpring(state, state.target, dt, spec);
      if (Math.abs(next.value - state.target) < .001 && Math.abs(next.velocity) < .01) {
        state.value = state.target;
        state.velocity = 0;
      } else {
        Object.assign(state, next);
        settled = false;
      }
    }

    if (settled && !pressed && !hovered) clear();
    else {
      if (scale.value !== 1 || x.value || y.value) {
        node.style.setProperty('--lg-transform', `translate(${x.value}px,${y.value}px) scale(${scale.value})`);
      } else node.style.removeProperty('--lg-transform');
      node.style.setProperty('--lg-glow', String(sat(glow.value)));
      node.style.setProperty('--lg-glow-x', `${glowX.value * 100}%`);
      node.style.setProperty('--lg-glow-y', `${glowY.value * 100}%`);
      node.style.setProperty('--lg-glow-size', pressed ? '82%' : '65%');
    }
    if (settled) previous = undefined;
    return !settled;
  }

  function feedback() {
    glow.target = pressed ? .85 : hovered ? .36 : 0;
    if (motion === 'reduced') {
      node.style.setProperty('--lg-glow', String(glow.target));
      return;
    }
    wake(draw);
  }

  function track(event: PointerEvent) {
    if (motion !== 'full') return;
    const box = bounds ?? node.getBoundingClientRect();
    glowX.target = box.width ? sat((event.clientX - box.left) / box.width) : .5;
    glowY.target = box.height ? sat((event.clientY - box.top) / box.height) : .5;
  }

  function press() {
    pressed = true;
    const side = Math.max(node.offsetWidth, node.offsetHeight, 1);
    scale.target = 1 + Math.min(.16, 8 / side);
    feedback();
  }

  function release() {
    drag?.abort();
    drag = undefined;
    origin = undefined;
    bounds = undefined;
    keyPressed = undefined;
    pressed = false;
    scale.target = 1;
    x.target = y.target = 0;
    feedback();
  }

  function onDown(event: PointerEvent) {
    if (pressed || !event.isPrimary || event.button !== 0 || control.matches(':disabled')) return;
    origin = event;
    bounds = node.getBoundingClientRect();
    track(event);
    press();

    drag = new AbortController();
    const options = { signal: drag.signal, passive: true };
    window.addEventListener('pointermove', event => {
      if (motion !== 'full' || !origin || event.pointerId !== origin.pointerId) return;
      x.target = rubberBand(event.clientX - origin.clientX, node.offsetWidth * .26);
      y.target = rubberBand(event.clientY - origin.clientY, node.offsetHeight * .26);
      track(event);
      wake(draw);
    }, options);
    for (const type of ['pointerup', 'pointercancel', 'lostpointercapture'] as const) {
      window.addEventListener(type, event => {
        if (event.pointerId === origin?.pointerId) release();
      }, options);
    }
  }

  const options = { signal: listeners.signal };
  control.addEventListener('pointerdown', onDown, options);
  control.addEventListener('pointerenter', event => {
    if (!hover.matches || event.pointerType === 'touch' || control.matches(':disabled')) return;
    hovered = true;
    track(event);
    feedback();
  }, options);
  control.addEventListener('pointermove', event => {
    if (!hovered || pressed || motion !== 'full') return;
    track(event);
    wake(draw);
  }, options);
  function leave() {
    if (!hovered) return;
    hovered = false;
    feedback();
  }
  control.addEventListener('pointerleave', leave, options);
  hover.addEventListener('change', leave, options);
  control.addEventListener('keydown', event => {
    if ((event.key !== 'Enter' && event.key !== ' ') || event.repeat || pressed || event.target !== control || control.matches(':disabled')) return;
    keyPressed = event.key;
    glowX.target = glowY.target = .5;
    press();
  }, options);
  control.addEventListener('keyup', event => {
    if (event.key === keyPressed) release();
  }, options);
  control.addEventListener('blur', () => {
    if (keyPressed) release();
  }, options);
  window.addEventListener('blur', () => {
    leave();
    if (pressed) release();
  }, options);

  return () => {
    listeners.abort();
    drag?.abort();
    sleep(draw);
    clear();
  };
}
