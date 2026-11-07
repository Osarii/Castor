import test from 'node:test';
import assert from 'node:assert/strict';
import { createCropEditor } from '../dist/crop.js';

function control(extra = {}) {
  const handlers = new Map();
  return {
    value: '',
    get valueAsNumber() { return Number(this.value); },
    addEventListener(name, callback) { handlers.set(name, callback); },
    fire(name, event) { return handlers.get(name)?.(event); },
    ...extra,
  };
}

test('el editor genera solo la región elegida, en píxeles de la imagen original', async () => {
  const dialog = control({
    open: false,
    showModal() { this.open = true; },
    close() { this.open = false; this.fire('close'); },
  });
  const canvas = control({
    getContext: () => ({ clearRect() {}, drawImage() {}, strokeRect() {} }),
    getBoundingClientRect: () => ({ left: 0, top: 0, width: 400, height: 200 }),
    setPointerCapture() {},
  });
  const apply = control();
  const controls = new Map([
    ['dialog', dialog], ['canvas', canvas], ['apply', apply],
    ['x', control()], ['y', control()], ['width', control()], ['height', control()],
    ['cancel', control()], ['notice', control()],
  ]);
  const image = { naturalWidth: 1600, naturalHeight: 800, decode: async () => {} };
  let drawArgs, file;
  const output = {
    getContext: () => ({ drawImage: (...args) => { drawArgs = args; } }),
    toBlob: (done) => done(new Blob(['png'], { type: 'image/png' })),
  };
  const doc = {
    getElementById: (id) => controls.get(id.replace('vision-crop-', '')),
    createElement: (tag) => tag === 'img' ? image : output,
  };
  const editor = createCropEditor(doc, (value) => { file = value; });

  await editor.show('data:image/png;base64,AA==');
  canvas.fire('pointerdown', { button: 0, pointerId: 1, clientX: 180, clientY: 90 });
  canvas.fire('pointermove', { pointerId: 1, clientX: 80, clientY: 30 });
  canvas.fire('lostpointercapture');
  assert.equal(file, undefined);

  apply.fire('click');
  assert.equal(dialog.open, false);
  assert.equal(file.name, 'captura-recortada.png');
  assert.equal(file.type, 'image/png');
  assert.deepEqual([output.width, output.height], [400, 240]);
  assert.deepEqual(drawArgs, [image, 320, 120, 400, 240, 0, 0, 400, 240]);
});
