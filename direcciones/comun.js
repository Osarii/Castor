// Comportamiento común de las tres direcciones (una sola página: la barra,
// el tema y las animaciones nunca se recargan al cambiar de sección).
(() => {
  const root = document.documentElement;
  const $ = (s, el = document) => el.querySelector(s);
  const $$ = (s, el = document) => [...el.querySelectorAll(s)];
  const reduce = matchMedia('(prefers-reduced-motion: reduce)');

  /* ---------- Iconos (trazo 1.6, un solo sistema) ---------- */
  const I = {
    panel: '<rect x="3.5" y="3.5" width="7" height="7" rx="1.6"/><rect x="13.5" y="3.5" width="7" height="4.5" rx="1.6"/><rect x="13.5" y="11" width="7" height="9.5" rx="1.6"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.6"/>',
    cal: '<rect x="3.5" y="5" width="17" height="15.5" rx="2.5"/><path d="M3.5 10h17M8 3v4M16 3v4"/>',
    onda: '<path d="M3.5 12h1M7.5 8.5v7M11 5v14M14.5 9v6M18 7v10M20.5 12h.01"/>',
    libro: '<path d="M5 18.5V5A1.5 1.5 0 0 1 6.5 3.5H19v13.5H6.5A1.5 1.5 0 0 0 5 18.5A1.5 1.5 0 0 0 6.5 20H19"/><path d="M9 7.5h6"/>',
    mas: '<path d="M12 5v14M5 12h14"/>',
    menos: '<path d="M5 12h14"/>',
    buscar: '<circle cx="11" cy="11" r="6.5"/><path d="m20 20-4.2-4.2"/>',
    sol: '<circle cx="12" cy="12" r="3.8"/><path d="M12 2.8v1.9M12 19.3v1.9M2.8 12h1.9M19.3 12h1.9M5.5 5.5l1.3 1.3M17.2 17.2l1.3 1.3M5.5 18.5l1.3-1.3M17.2 6.8l1.3-1.3"/>',
    luna: '<path d="M19.5 14.6A7.8 7.8 0 0 1 9.4 4.5a7.8 7.8 0 1 0 10.1 10.1z"/>',
    atras: '<path d="m14.5 6-6 6 6 6"/>',
    sig: '<path d="m9.5 6 6 6-6 6"/>',
    ajustar: '<path d="M4 9V5.5A1.5 1.5 0 0 1 5.5 4H9M15 4h3.5A1.5 1.5 0 0 1 20 5.5V9M20 15v3.5a1.5 1.5 0 0 1-1.5 1.5H15M9 20H5.5A1.5 1.5 0 0 1 4 18.5V15"/>',
    play: '<path d="M8 5.8v12.4a.6.6 0 0 0 .9.5l9.7-6.2a.6.6 0 0 0 0-1L8.9 5.3a.6.6 0 0 0-.9.5z"/>',
    escudo: '<path d="M12 3.2 5.2 6v5.4c0 4.1 2.9 7.6 6.8 9.3 3.9-1.7 6.8-5.2 6.8-9.3V6z"/><path d="m9.2 12 2 2 3.8-3.9"/>',
    cursor: '<path d="M6 3.8 18.5 10l-5.8 1.9-2 5.9z"/>',
    mano: '<path d="M8 12V6.5a1.5 1.5 0 0 1 3 0V11m0-5.5V4.5a1.5 1.5 0 0 1 3 0V11m0-4.5a1.5 1.5 0 0 1 3 0V13a7 7 0 0 1-7 7 6 6 0 0 1-5-2.7l-2.3-3.6a1.5 1.5 0 0 1 2.5-1.6L8 13.5"/>',
    nodo: '<rect x="3" y="7" width="7.5" height="10" rx="2"/><rect x="13.5" y="7" width="7.5" height="10" rx="2"/><path d="M10.5 12h3"/>',
    reloj: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>',
    alerta: '<path d="M10.3 4.6 3 17.4A2 2 0 0 0 4.7 20.4h14.6a2 2 0 0 0 1.7-3L13.7 4.6a2 2 0 0 0-3.4 0z"/><path d="M12 9.5v4M12 16.8v.01"/>',
    video: '<rect x="3" y="6.5" width="12.5" height="11" rx="2.2"/><path d="m15.5 10.5 5.5-3v9l-5.5-3"/>',
    flecha: '<path d="M5 12h14m-5-5 5 5-5 5"/>',
    puntos: '<path d="M6 12h.01M12 12h.01M18 12h.01"/>',
    check: '<path d="m5 12.5 4.5 4.5L19 7.5"/>',
    carpeta: '<path d="M3.5 7.5A2 2 0 0 1 5.5 5.5h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>',
    filtro: '<path d="M4 6h16M7 12h10M10 18h4"/>',
    candado: '<rect x="5" y="10.5" width="14" height="10" rx="2.2"/><path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5"/>',
  };
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" style="display:none">${Object.entries(I).map(([k, v]) => `<symbol id="i-${k}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">${v}</symbol>`).join('')}</svg>`;
  document.body.insertAdjacentHTML('afterbegin', svg + `<style>
    [hidden]{display:none!important}
    .sin-trans *,.sin-trans *::before,.sin-trans *::after{transition:none!important}
    .screen.dormida{content-visibility:hidden}
    .lienzo{background-image:none!important}
    .lienzo-puntos{position:absolute;left:0;top:0;right:-100px;bottom:-100px;pointer-events:none;will-change:transform;
      background-image:radial-gradient(circle at 1px 1px,var(--dot) 1.2px,transparent 0);background-size:24px 24px}
  </style>`);
  const LOGO = '<svg viewBox="0 0 48 48" aria-hidden="true"><circle cx="24" cy="24" r="22" fill="var(--logo-bg)" stroke="currentColor" stroke-width="2"/><path d="M17 35V10m8 23V7m-8 8-5-4m5 11-7-3m15-8 6-4m-6 13 8-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><path d="M15 10c-4-4-6-2-5 2m21-5c5-3 7-1 5 3M10 19c-4-3-6-1-5 3m28-6c5-3 7-1 6 3" fill="var(--logo-hoja)"/><ellipse cx="27" cy="32" rx="9" ry="8" fill="var(--logo-bg)" stroke="currentColor" stroke-width="2"/><circle cx="24" cy="30" r="1" fill="currentColor"/><circle cx="30" cy="30" r="1" fill="currentColor"/><path d="M26 34q2 2 4 0m7-3q8 0 5 8l-7-1" fill="none" stroke="currentColor" stroke-width="2"/></svg>';
  $$('[data-logo]').forEach(el => el.innerHTML = LOGO);

  /* ---------- Tema (claro/oscuro) con revelado circular ---------- */
  const guardar = (k, v) => { try { localStorage.setItem(k, v); } catch {} };
  const leer = k => { try { return localStorage.getItem(k); } catch { return null; } };
  const clave = 'castor-tema-' + (root.dataset.dir || 'x');
  root.classList.add('sin-trans'); // nada se anima durante la carga
  const inicial = leer(clave) || root.dataset.theme || 'dark';
  root.dataset.theme = inicial;

  function aplicarTema(t) {
    root.dataset.theme = t;
    guardar(clave, t);
    $$('[data-tema]').forEach(b => b.setAttribute('aria-label', t === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'));
  }
  $$('[data-tema]').forEach(btn => btn.addEventListener('click', e => {
    const sig = root.dataset.theme === 'dark' ? 'light' : 'dark';
    if (reduce.matches) return aplicarTema(sig);
    if (!document.startViewTransition) {
      root.classList.add('tema-anim');
      aplicarTema(sig);
      setTimeout(() => root.classList.remove('tema-anim'), 450);
      return;
    }
    const r = btn.getBoundingClientRect();
    const x = r.left + r.width / 2, y = r.top + r.height / 2;
    const fin = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
    // Sin transiciones CSS mientras se toma la foto del tema nuevo: si no, cada
    // elemento animaría su color dentro del revelado y se pierden cuadros.
    root.classList.add('sin-trans');
    const vt = document.startViewTransition(() => aplicarTema(sig));
    vt.finished.finally(() => root.classList.remove('sin-trans'));
    vt.ready.then(() => root.animate(
      { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${fin}px at ${x}px ${y}px)`] },
      { duration: 560, easing: 'cubic-bezier(.22,.8,.2,1)', pseudoElement: '::view-transition-new(root)' }
    ));
  }));
  aplicarTema(inicial);

  /* ---------- Indicador deslizante de cada barra ---------- */
  function moverIndicador(nav, instant) {
    const ind = $('.nav-ind', nav);
    const act = $('.nav-item.is-on', nav);
    if (!ind) return;
    if (!act) { ind.style.opacity = 0; return; }
    if (instant) ind.style.transition = 'none';
    ind.style.opacity = 1;
    ind.style.height = act.offsetHeight + 'px';
    ind.style.transform = `translateY(${act.offsetTop}px)`;
    if (instant) { ind.offsetHeight; ind.style.transition = ''; }
  }
  const navs = () => $$('[data-nav]');

  /* ---------- Pantallas ---------- */
  let pantalla = 'lienzo', ultimoProy = null;
  function ir(destino, opts = {}) {
    if (destino === 'lienzo' && opts.proj) ultimoProy = opts.proj;
    const nueva = $(`.screen[data-screen="${destino}"]`);
    if (!nueva) return;
    $$('.nav-item[data-go]').forEach(b => {
      const on = b.dataset.go === destino && (!b.dataset.proj || b.dataset.proj === opts.proj);
      b.classList.toggle('is-on', on);
      b.toggleAttribute('aria-current', on);
    });
    navs().forEach(n => moverIndicador(n));
    $$('[data-miga]').forEach(t => t.textContent = nueva.dataset.titulo || '');
    if (destino !== pantalla) {
      const vieja = $(`.screen[data-screen="${pantalla}"]`);
      vieja?.classList.remove('is-on');
      nueva.classList.remove('dormida');
      nueva.classList.add('is-on');
      pantalla = destino;
      // La pantalla que sale deja de calcularse cuando termina su fundido.
      setTimeout(() => { if (vieja && !vieja.classList.contains('is-on')) vieja.classList.add('dormida'); }, 450);
    }
    if (destino === 'lienzo' && opts.proj && lienzo) abrirProyecto(opts.proj);
  }
  $$('.nav-item[data-go]').forEach(b => b.addEventListener('click', () => ir(b.dataset.go, { proj: b.dataset.proj })));
  $$('[data-ir]').forEach(b => b.addEventListener('click', () => ir(b.dataset.ir, { proj: b.dataset.proj })));

  /* ---------- DEVSEC: segunda barra que se desliza encima ---------- */
  const fde = $('.sb-fde'), proy = $('.sb-proyectos');
  function devsec(abrir, teclado) {
    root.classList.toggle('devsec', abrir);
    if (fde) fde.inert = !abrir;
    if (proy) proy.inert = abrir;
    $$('[data-devsec]').forEach(b => b.setAttribute('aria-expanded', String(abrir)));
    if (abrir && pantalla === 'lienzo') ir('panel');
    if (!abrir && !['lienzo'].includes(pantalla)) {
      ir('lienzo', { proj: ultimoProy || undefined });
    }
    if (teclado) requestAnimationFrame(() => (abrir ? $('[data-cerrar-devsec]') : $('[data-devsec]'))?.focus({ preventScroll: true }));
    else document.activeElement?.blur();
  }
  $$('[data-devsec]').forEach(b => b.addEventListener('click', e => devsec(true, e.detail === 0)));
  $$('[data-cerrar-devsec]').forEach(b => b.addEventListener('click', e => devsec(false, e.detail === 0)));
  if (fde) fde.inert = true;

  /* ---------- Paleta ⌘K (opcional) ---------- */
  const paleta = $('[data-paleta]');
  function abrirPaleta(si) {
    if (!paleta) return;
    paleta.classList.toggle('is-on', si);
    if (si) { const i = $('input', paleta); i.value = ''; filtrarPaleta(''); setTimeout(() => i.focus(), 20); }
  }
  function filtrarPaleta(q) {
    q = q.toLowerCase();
    $$('[data-cmd]', paleta).forEach(li => li.hidden = q && !li.textContent.toLowerCase().includes(q));
  }
  if (paleta) {
    $('input', paleta).addEventListener('input', e => filtrarPaleta(e.target.value));
    paleta.addEventListener('click', e => { if (e.target === paleta) abrirPaleta(false); });
    $$('[data-cmd]', paleta).forEach(li => li.addEventListener('click', () => {
      abrirPaleta(false);
      const [d, p] = li.dataset.cmd.split(':');
      if (d === 'tema') return $('[data-tema]')?.click();
      if (d !== 'lienzo' && !root.classList.contains('devsec')) devsec(true);
      if (d === 'lienzo' && root.classList.contains('devsec')) devsec(false);
      ir(d, { proj: p });
    }));
    $$('[data-abrir-paleta]').forEach(b => b.addEventListener('click', () => abrirPaleta(true)));
  }
  addEventListener('keydown', e => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k' && paleta) { e.preventDefault(); abrirPaleta(!paleta.classList.contains('is-on')); }
    if (e.key === 'Escape') {
      if (paleta?.classList.contains('is-on')) return abrirPaleta(false);
      if (root.classList.contains('devsec')) devsec(false, true);
    }
  });

  /* ---------- Lienzo infinito ----------
     Cada proyecto es UNA tarjeta (nombre + estado). Al pasar el ratón muestra
     un mini resumen; solo al hacer clic se despliegan sus etapas conectadas. */
  const lienzo = $('.lienzo'), mundo = $('.lienzo-mundo'), svgA = $('.lienzo-aristas');
  const puntos = document.createElement('div');
  puntos.className = 'lienzo-puntos';
  lienzo?.prepend(puntos);
  const cam = { x: 0, y: 0, z: 1 };
  let abierto = null;
  const tarjetas = () => $$('.proy-card');
  const tarjeta = id => $(`.proy-card[data-proj="${id}"]`);
  const etapas = id => $$(`.nodo.etapa[data-proj="${id}"]`);
  function pintarCam(anim) {
    if (!mundo) return;
    const animar = anim && !reduce.matches;
    // Capa propia solo mientras se mueve; al quedarse quieta se vuelve a rasterizar nítida.
    mundo.style.willChange = 'transform';
    clearTimeout(pintarCam.t);
    pintarCam.t = setTimeout(() => { mundo.style.willChange = 'auto'; }, animar ? 900 : 250);
    mundo.style.transition = animar ? 'transform .7s cubic-bezier(.22,.8,.2,1)' : 'none';
    mundo.style.transform = `translate3d(${cam.x}px,${cam.y}px,0) scale(${cam.z})`;
    // Rejilla de puntos: una capa que solo se desplaza (no se repinta al mover el lienzo).
    const gs = 24 * cam.z;
    if (puntos.dataset.gs !== String(gs)) { puntos.style.backgroundSize = `${gs}px ${gs}px`; puntos.dataset.gs = gs; }
    const mx = ((cam.x % gs) + gs) % gs - gs, my = ((cam.y % gs) + gs) % gs - gs;
    puntos.style.transition = mundo.style.transition;
    puntos.style.transform = `translate3d(${mx}px,${my}px,0)`;
    const zv = Math.round(cam.z * 100) + ' %';
    $$('.zoom-val').forEach(z => { if (z.textContent !== zv) z.textContent = zv; });
  }
  // Coloca las etapas de un proyecto en fila, a la derecha de su tarjeta.
  function colocar(id) {
    const c = tarjeta(id);
    if (!c) return;
    let x = c.offsetLeft + c.offsetWidth + 72;
    const cy = c.offsetTop + c.offsetHeight / 2;
    etapas(id).forEach((n, i) => {
      n.style.left = x + 'px';
      n.style.top = cy - n.offsetHeight / 2 + (i % 2 ? -18 : 14) + 'px';
      x += n.offsetWidth + 64;
    });
  }
  function aristas() {
    $$('.lienzo-aristas path[data-de]').forEach(p => {
      const a = $(`.nodo[data-id="${p.dataset.de}"]`), b = $(`.nodo[data-id="${p.dataset.a}"]`);
      if (!a || !b) return;
      const x1 = a.offsetLeft + a.offsetWidth, y1 = a.offsetTop + a.offsetHeight / 2;
      const x2 = b.offsetLeft, y2 = b.offsetTop + b.offsetHeight / 2;
      const dx = Math.max(40, (x2 - x1) / 2);
      p.setAttribute('d', `M${x1},${y1} C${x1 + dx},${y1} ${x2 - dx},${y2} ${x2},${y2}`);
    });
  }
  function encuadrar(nodos, zmax, anim = true) {
    if (!lienzo || !nodos.length) return;
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    nodos.forEach(n => { x0 = Math.min(x0, n.offsetLeft); y0 = Math.min(y0, n.offsetTop); x1 = Math.max(x1, n.offsetLeft + n.offsetWidth); y1 = Math.max(y1, n.offsetTop + n.offsetHeight); });
    const izq = +(lienzo.dataset.izq || 0);
    const W = lienzo.clientWidth - izq, H = lienzo.clientHeight, pad = 110;
    cam.z = Math.min(zmax, Math.max(.35, Math.min((W - pad * 2) / (x1 - x0), (H - pad * 2) / (y1 - y0))));
    cam.x = izq + W / 2 - ((x0 + x1) / 2) * cam.z;
    cam.y = H / 2 - ((y0 + y1) / 2) * cam.z;
    pintarCam(anim);
  }
  const vistaGeneral = (anim = true) => encuadrar(tarjetas(), 1, anim);
  function plegar(id) {
    const c = tarjeta(id);
    c?.classList.remove('abierto');
    c?.setAttribute('aria-expanded', 'false');
    etapas(id).forEach(n => { n.style.setProperty('--d', '0ms'); n.classList.remove('visible', 'is-sel'); });
    $$(`.lienzo-aristas path[data-proj="${id}"]`).forEach(p => { p.style.transitionDelay = '0ms'; p.classList.remove('visible'); });
  }
  function abrirProyecto(id) {
    const c = tarjeta(id);
    if (!c) return;
    if (abierto && abierto !== id) plegar(abierto);
    abierto = id;
    c.classList.add('abierto');
    c.setAttribute('aria-expanded', 'true');
    colocar(id);
    aristas();
    const ns = etapas(id);
    ns.forEach((n, i) => { n.style.setProperty('--d', 120 + i * 80 + 'ms'); n.classList.add('visible'); });
    $$(`.lienzo-aristas path[data-proj="${id}"]`).forEach(p => {
      const i = ns.findIndex(n => n.dataset.id === p.dataset.a);
      p.style.transitionDelay = 180 + Math.max(0, i) * 80 + 'ms';
      p.classList.add('visible');
    });
    tarjetas().forEach(t => t.classList.toggle('is-dim', t !== c));
    lienzo.classList.add('hay-abierto'); // con un proyecto abierto, los demás no muestran resumen
    encuadrar([c, ...ns], 1.05);
  }
  function cerrarProyecto() {
    if (!abierto) return;
    plegar(abierto);
    abierto = null;
    ultimoProy = null;
    tarjetas().forEach(t => t.classList.remove('is-dim'));
    lienzo.classList.remove('hay-abierto');
    if (pantalla === 'lienzo') ir('lienzo');
    vistaGeneral();
  }
  function alternar(id) { abierto === id ? cerrarProyecto() : ir('lienzo', { proj: id }); }
  function zoomEn(f, cx, cy) {
    const z = Math.min(2, Math.max(.3, cam.z * f));
    cam.x = cx - (cx - cam.x) * (z / cam.z);
    cam.y = cy - (cy - cam.y) * (z / cam.z);
    cam.z = z;
    pintarCam(false);
  }
  if (lienzo) {
    // Prepara una tarjeta de proyecto (también las que se crean después) y
    // la conecta con su primera etapa.
    function prepararTarjeta(c) {
      const f = etapas(c.dataset.proj)[0];
      c.tabIndex = 0;
      c.setAttribute('role', 'button');
      c.setAttribute('aria-expanded', 'false');
      c.addEventListener('keydown', e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); alternar(c.dataset.proj); } });
      if (!f || !svgA) return;
      const p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      Object.assign(p.dataset, { de: c.dataset.id, a: f.dataset.id, proj: c.dataset.proj });
      p.classList.add('raiz');
      svgA.prepend(p);
      colocar(c.dataset.proj);
      aristas();
    }
    tarjetas().forEach(prepararTarjeta);
    // Pequeña interfaz para que la página añada proyectos (p. ej. desde una transcripción).
    window.castor = {
      prepararTarjeta,
      enlazarNav: b => b.addEventListener('click', () => ir(b.dataset.go, { proj: b.dataset.proj })),
      moverNavs: () => navs().forEach(n => moverIndicador(n)),
      abrirEnLienzo: id => { if (root.classList.contains('devsec')) devsec(false); ir('lienzo', { proj: id }); },
    };
    let arr = null;
    lienzo.addEventListener('pointerdown', e => {
      if (e.button !== 0 || e.target.closest('button,input,.no-arrastre')) return;
      const nodo = e.target.closest('.nodo');
      arr = { nodo, sx: e.clientX, sy: e.clientY, ox: nodo ? nodo.offsetLeft : cam.x, oy: nodo ? nodo.offsetTop : cam.y, movio: false };
      lienzo.setPointerCapture(e.pointerId);
    });
    lienzo.addEventListener('pointermove', e => {
      if (!arr) return;
      const dx = e.clientX - arr.sx, dy = e.clientY - arr.sy;
      if (!arr.movio && Math.hypot(dx, dy) < 4) return;
      if (!arr.movio) {
        arr.movio = true;
        lienzo.classList.add(arr.nodo ? 'moviendo-nodo' : 'paneando');
        if (arr.nodo) { $$('.nodo.is-sel').forEach(n => n.classList.remove('is-sel')); arr.nodo.classList.add('is-sel'); }
      }
      if (arr.nodo) {
        arr.nodo.style.left = arr.ox + dx / cam.z + 'px';
        arr.nodo.style.top = arr.oy + dy / cam.z + 'px';
        if (arr.nodo.classList.contains('proy-card')) colocar(arr.nodo.dataset.proj);
        aristas();
      } else { cam.x = arr.ox + dx; cam.y = arr.oy + dy; pintarCam(false); }
    });
    lienzo.addEventListener('pointerup', () => {
      if (arr && !arr.movio) {
        if (arr.nodo?.classList.contains('proy-card')) alternar(arr.nodo.dataset.proj);
        else if (!arr.nodo) cerrarProyecto();
      }
      arr = null;
      lienzo.classList.remove('moviendo-nodo', 'paneando');
    });
    lienzo.addEventListener('pointercancel', () => { arr = null; lienzo.classList.remove('moviendo-nodo', 'paneando'); });
    lienzo.addEventListener('wheel', e => {
      e.preventDefault();
      const r = lienzo.getBoundingClientRect();
      if (e.ctrlKey || e.metaKey) zoomEn(Math.exp(-e.deltaY * 0.01), e.clientX - r.left, e.clientY - r.top);
      else { cam.x -= e.deltaX; cam.y -= e.deltaY; pintarCam(false); }
    }, { passive: false });
    $$('[data-zoom]').forEach(b => b.addEventListener('click', () => {
      const W = lienzo.clientWidth / 2, H = lienzo.clientHeight / 2;
      if (b.dataset.zoom === 'mas') zoomEn(1.2, W, H);
      else if (b.dataset.zoom === 'menos') zoomEn(1 / 1.2, W, H);
      else encuadrar([...tarjetas(), ...$$('.nodo.etapa.visible')], 1);
    }));
    $$('[data-lanzar]').forEach(b => b.addEventListener('click', () => {
      const n = b.closest('.nodo');
      n.classList.add('lanzando');
      b.textContent = 'Lanzando…';
      b.disabled = true;
      setTimeout(() => { n.classList.remove('lanzando'); n.classList.add('lanzado'); b.textContent = 'En marcha'; }, 1400);
    }));
    addEventListener('keydown', e => { if (e.key === 'Escape' && pantalla === 'lienzo' && !root.classList.contains('devsec')) cerrarProyecto(); });
    // Mecánica común de mostrar/ocultar (el aspecto lo pone cada dirección)
    document.head.insertAdjacentHTML('beforeend', `<style>
      .nodo.etapa{opacity:0;visibility:hidden;transform:translateX(-28px) scale(.96);pointer-events:none;
        transition:opacity .25s,transform .45s cubic-bezier(.22,.8,.2,1),visibility 0s .45s,box-shadow .2s,border-color .2s}
      .nodo.etapa.visible{opacity:1;visibility:visible;transform:none;pointer-events:auto;
        transition:opacity .35s var(--d),transform .55s cubic-bezier(.22,.8,.2,1) var(--d),visibility 0s,box-shadow .2s,border-color .2s}
      .lienzo-aristas path:not(.visible){opacity:0!important;transition:opacity .2s}
      .lienzo-aristas path.visible{transition:opacity .4s}
      .proy-card{z-index:2;cursor:pointer}
      .proy-card:hover,.proy-card:focus-visible{z-index:6}
      .proy-card .pc-flecha{transition:transform .4s cubic-bezier(.22,.8,.2,1)}
      .proy-card.abierto .pc-flecha{transform:rotate(90deg)}
      .pc-resumen{position:absolute;left:0;top:calc(100% + 10px);width:300px;opacity:0;visibility:hidden;transform:translateY(-6px) scale(.98);transform-origin:top left;
        transition:opacity .15s,transform .2s,visibility 0s .2s;pointer-events:none;cursor:default}
      .proy-card:not(.abierto):hover .pc-resumen,.proy-card:not(.abierto):focus-visible .pc-resumen{opacity:1;visibility:visible;transform:none;
        transition:opacity .2s .3s,transform .35s cubic-bezier(.22,.8,.2,1) .3s,visibility 0s .3s}
      .moviendo-nodo .pc-resumen,.paneando .pc-resumen{opacity:0!important;visibility:hidden!important}
      .pc-resumen dl{display:grid;grid-template-columns:auto 1fr;gap:4px 14px;margin:0}
      .pc-resumen dl div{display:contents}.pc-resumen dd{margin:0}
      .proy-card .port.out{opacity:0;transition:opacity .3s}.proy-card.abierto .port.out{opacity:1}
      .lienzo.hay-abierto .proy-card:not(.abierto) .pc-resumen{display:none}
      .nodo.etapa.visible:hover{z-index:6}
      .nodo.etapa.visible:hover .n-resumen{opacity:1;visibility:visible;transform:none;
        transition:opacity .2s .3s,transform .35s cubic-bezier(.22,.8,.2,1) .3s,visibility 0s .3s}
      .moviendo-nodo .n-resumen,.paneando .n-resumen{opacity:0!important;visibility:hidden!important}
      .proy-card.entra{animation:tarjeta-entra .7s cubic-bezier(.34,1.3,.5,1)}
      @keyframes tarjeta-entra{from{opacity:0;transform:scale(.85)}}
    </style>`);
  }

  /* ---------- Castor: biblioteca privada ---------- */
  const q = $('[data-castor-q]');
  if (q) {
    const norm = s => s.toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '');
    const vacias = new Set(['para', 'como', 'esta', 'esto', 'tiene', 'cliente', 'desde', 'entre', 'sobre']);
    const filtrar = () => {
      const t = norm(q.value.trim());
      const palabras = t.split(/\s+/).filter(w => w.length > 3 && !vacias.has(w));
      const res = $$('.castor-res [data-k]');
      let n = 0;
      res.forEach(r => { const ok = !t || palabras.some(w => norm(r.dataset.k).includes(w)); r.hidden = !ok; if (ok) n++; });
      const vacio = t && n === 0;
      $$('.castor-vacio').forEach(v => v.hidden = !vacio);
      $$('.castor-res').forEach(v => v.hidden = vacio);
      $$('[data-castor-eco]').forEach(e => e.textContent = q.value.trim());
      $$('[data-castor-n]').forEach(e => e.textContent = t ? `${n} ${n === 1 ? 'caso' : 'casos'}` : 'Recientes');
    };
    q.addEventListener('input', filtrar);
    $$('[data-castor-demo]').forEach(b => b.addEventListener('click', () => { q.value = b.dataset.castorDemo; filtrar(); q.focus(); }));
  }

  /* ---------- Transcripción: filtro de pistas ---------- */
  $$('[data-pista]').forEach(b => b.addEventListener('click', () => {
    const t = b.closest('[data-pistas]');
    $$('[data-pista]', t).forEach(x => x.setAttribute('aria-pressed', String(x === b)));
    t.dataset.ver = b.dataset.pista;
  }));

  /* ---------- Arranque ---------- */
  function arrancar() {
    $$('.screen:not(.is-on)').forEach(s => s.classList.add('dormida'));
    if (lienzo) { tarjetas().forEach(c => colocar(c.dataset.proj)); aristas(); }
    ir('lienzo');
    if (lienzo) vistaGeneral(false);
    // Estado por URL, solo para revisar con capturas: #s=panel&t=light&q=texto&p=ferreteria
    const h = new URLSearchParams(location.hash.slice(1));
    if (h.get('t')) aplicarTema(h.get('t'));
    if (h.get('p')) { ir('lienzo', { proj: h.get('p') }); pintarCam(false); }
    if (h.get('s') && h.get('s') !== 'lienzo') { devsec(true); ir(h.get('s')); }
    if (h.get('q') && q) { q.value = h.get('q'); q.dispatchEvent(new Event('input')); }
    navs().forEach(n => moverIndicador(n, true));
    requestAnimationFrame(() => requestAnimationFrame(() => { root.classList.remove('sin-trans'); root.classList.add('listo'); }));
    // Precalcula las pantallas ocultas en ratos libres, una por una, para que la
    // primera visita no dé un tirón.
    const ocio = window.requestIdleCallback || (f => setTimeout(f, 200));
    const pendientes = $$('.screen.dormida');
    (function calentar() {
      const s = pendientes.shift();
      if (!s) return;
      ocio(() => {
        if (s.classList.contains('dormida')) { s.classList.remove('dormida'); s.offsetHeight; s.classList.add('dormida'); }
        calentar();
      });
    })();
  }
  (document.fonts?.ready || Promise.resolve()).then(arrancar);
  let tRes;
  addEventListener('resize', () => {
    navs().forEach(n => moverIndicador(n, true));
    clearTimeout(tRes);
    // Al cambiar el tamaño de la ventana, vuelve a encuadrar lo que se estaba viendo.
    tRes = setTimeout(() => {
      if (!lienzo || pantalla !== 'lienzo') return;
      abierto ? encuadrar([tarjeta(abierto), ...etapas(abierto)], 1.05, false) : vistaGeneral(false);
    }, 150);
  });
})();
