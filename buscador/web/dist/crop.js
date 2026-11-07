/** Recorta en el navegador y conserva los píxeles originales de la zona elegida. */
export function createCropEditor(doc, onCrop) {
  const dialog = doc.getElementById('vision-crop-dialog');
  if (!dialog) return null;

  const canvas = doc.getElementById('vision-crop-canvas');
  const fields = ['x', 'y', 'width', 'height'].map((key) => doc.getElementById('vision-crop-' + key));
  const apply = doc.getElementById('vision-crop-apply');
  const notice = doc.getElementById('vision-crop-notice');
  const context = canvas.getContext('2d');
  let source = null;
  let drag = null;
  let encoding = false;

  function rectangle() {
    const [x, y, width, height] = fields.map((field) => field.valueAsNumber);
    if (!source || ![x, y, width, height].every(Number.isInteger) ||
      x < 0 || y < 0 || width < 1 || height < 1 ||
      x + width > source.naturalWidth || y + height > source.naturalHeight) return null;
    return { x, y, width, height };
  }

  function draw() {
    if (!source?.naturalWidth) return;
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.drawImage(source, 0, 0, canvas.width, canvas.height);
    const rect = rectangle();
    apply.disabled = encoding || !rect || rect.width > 4096 || rect.height > 4096;
    if (!rect) return;
    const sx = canvas.width / source.naturalWidth;
    const sy = canvas.height / source.naturalHeight;
    context.strokeStyle = '#60a5fa';
    context.lineWidth = 3;
    context.strokeRect(rect.x * sx, rect.y * sy, rect.width * sx, rect.height * sy);
  }

  function setRectangle(x, y, width, height) {
    [x, y, width, height].forEach((value, index) => { fields[index].value = String(value); });
    draw();
  }

  function position(event) {
    const bounds = canvas.getBoundingClientRect();
    return {
      x: Math.min(source.naturalWidth, Math.max(0, Math.round((event.clientX - bounds.left) * source.naturalWidth / bounds.width))),
      y: Math.min(source.naturalHeight, Math.max(0, Math.round((event.clientY - bounds.top) * source.naturalHeight / bounds.height))),
    };
  }

  canvas.addEventListener('pointerdown', (event) => {
    if (!source?.naturalWidth || drag || event.button !== 0) return;
    drag = { id: event.pointerId, ...position(event) };
    canvas.setPointerCapture(event.pointerId);
  });
  canvas.addEventListener('pointermove', (event) => {
    if (!drag || drag.id !== event.pointerId) return;
    const { x, y } = position(event);
    setRectangle(Math.min(drag.x, x), Math.min(drag.y, y), Math.abs(drag.x - x), Math.abs(drag.y - y));
  });
  canvas.addEventListener('lostpointercapture', () => { drag = null; });
  for (const field of fields) field.addEventListener('input', draw);

  doc.getElementById('vision-crop-cancel').addEventListener('click', () => dialog.close());
  dialog.addEventListener('close', () => {
    source = null;
    drag = null;
    encoding = false;
    context.clearRect(0, 0, canvas.width, canvas.height);
  });

  apply.addEventListener('click', () => {
    const rect = rectangle();
    if (!rect || apply.disabled) return;
    encoding = true;
    apply.disabled = true;
    notice.textContent = '';
    const current = source;
    const output = doc.createElement('canvas');
    output.width = rect.width;
    output.height = rect.height;
    output.getContext('2d').drawImage(current, rect.x, rect.y, rect.width, rect.height, 0, 0, rect.width, rect.height);
    output.toBlob((blob) => {
      if (!dialog.open || source !== current) return;
      encoding = false;
      if (!blob || blob.size > 5 * 1024 * 1024) {
        notice.textContent = 'El recorte supera 5 MB o no pudo guardarse. Seleccioná una zona más pequeña.';
        draw();
        return;
      }
      dialog.close();
      onCrop(new File([blob], 'captura-recortada.png', { type: 'image/png' }));
    }, 'image/png');
  });

  return {
    get open() { return dialog.open; },
    async show(dataUrl) {
      if (dialog.open) return;
      apply.disabled = true;
      notice.textContent = '';
      const image = doc.createElement('img');
      source = image;
      image.src = dataUrl;
      dialog.showModal();
      try {
        await image.decode();
        if (!dialog.open || source !== image) return;
        const scale = Math.min(1, 960 / image.naturalWidth, 560 / image.naturalHeight);
        canvas.width = Math.max(1, Math.round(image.naturalWidth * scale));
        canvas.height = Math.max(1, Math.round(image.naturalHeight * scale));
        setRectangle(0, 0, image.naturalWidth, image.naturalHeight);
      } catch {
        if (dialog.open && source === image) notice.textContent = 'No se pudo abrir la imagen para recortarla.';
      }
    },
  };
}
