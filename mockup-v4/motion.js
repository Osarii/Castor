const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)');
const themeInput = document.querySelector('.theme-toggle input');
if (themeInput) {
  themeInput.addEventListener('click', event => {
    if (!document.startViewTransition || reduceMotion.matches) return;
    event.preventDefault();
    const box = themeInput.getBoundingClientRect();
    const x = box.left + box.width / 2, y = box.top + box.height / 2;
    document.documentElement.style.setProperty('--theme-x', `${x}px`);
    document.documentElement.style.setProperty('--theme-y', `${y}px`);
    document.documentElement.style.setProperty('--theme-radius', `${Math.hypot(Math.max(x, innerWidth-x), Math.max(y, innerHeight-y))}px`);
    document.startViewTransition(() => { themeInput.checked = !themeInput.checked; });
  });
}
const projects = [...document.querySelectorAll('.project')];
const detail = document.querySelector('.detail');
projects.forEach(project => {
  const select = () => {
    projects.forEach(item => item.classList.toggle('selected', item === project));
    if (!detail) return;
    detail.querySelector('h1').textContent = project.querySelector('.phead strong').textContent;
    detail.querySelector('p').textContent = project.querySelector('.sub').textContent;
    const status = project.querySelector('.status');
    const missionStatus = detail.querySelector('.mission .status');
    missionStatus.className = status.className; missionStatus.innerHTML = status.innerHTML;
    detail.querySelector('.mission>span').textContent = project === projects[0] ? 'Validación de datos' : project === projects[1] ? 'Solución entregada' : 'Conexión pendiente';
    detail.querySelector('.metric').hidden = project !== projects[0];
    detail.querySelector('.meter').hidden = project !== projects[0];
    detail.querySelectorAll('.section')[1].hidden = project !== projects[0];
    detail.classList.remove('detail-switch');
    void detail.offsetWidth;
    if (!reduceMotion.matches) detail.classList.add('detail-switch');
  };
  project.addEventListener('click', select);
  project.addEventListener('keydown', event => { if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); select(); } });
});
const canvas = document.querySelector('.canvas');
const context = document.querySelector('.context');
if (canvas && context) {
  context.classList.add('is-hidden');
  canvas.addEventListener('contextmenu', event => {
    if (event.target.closest('.project')) return;
    event.preventDefault();
    const box = canvas.getBoundingClientRect();
    context.style.position = 'absolute';
    context.style.left = `${Math.min(event.clientX-box.left, box.width-context.offsetWidth-8)}px`;
    context.style.top = `${Math.min(event.clientY-box.top, box.height-context.offsetHeight-8)}px`;
    context.style.transformOrigin = 'top left';
    context.classList.remove('is-hidden');
    context.classList.add('is-open');
    context.querySelector('button').focus();
  });
  document.addEventListener('pointerdown', event => { if (!context.contains(event.target)) { context.classList.remove('is-open'); context.classList.add('is-hidden'); } });
  document.addEventListener('keydown', event => { if (event.key === 'Escape') { context.classList.remove('is-open'); context.classList.add('is-hidden'); } });
  context.querySelector('button').addEventListener('click', () => { context.classList.remove('is-open'); context.classList.add('is-hidden'); });
}
const zoom = document.querySelector('.zoom');
if (zoom) {
  let value = 80;
  zoom.querySelectorAll('button').forEach((button, i) => button.addEventListener('click', () => { value = Math.max(50, Math.min(150, value + (i ? 10 : -10))); zoom.querySelector('output').textContent = `${value}%`; document.querySelector('.canvas').style.zoom = `${value / 80}`; }));
}
const counters = document.querySelectorAll('.report-item strong');
if (counters.length && !reduceMotion.matches) {
  const start = performance.now();
  function tick(now) {
    const t = Math.min(1, (now-start)/420);
    counters[0].textContent = Math.round(2*t);
    counters[1].textContent = `${Math.round(8*t)}/10`;
    if (t < 1) requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
}
const play = document.querySelector('.play');
if (play) {
  let playing = false, elapsed = 12*60+48, last = 0, frame = 0;
  const duration = 34*60+16;
  const time = document.querySelector('.player-head time');
  const quote = [...document.querySelectorAll('.quote p')];
  const format = n => `${Math.floor(n/60)}:${String(Math.floor(n%60)).padStart(2,'0')}`;
  function tick(now) {
    if (!playing) return;
    if (last) elapsed = Math.min(duration, elapsed + (now-last)/1000);
    last = now;
    time.textContent = `${format(elapsed)} / ${format(duration)}`;
    document.querySelectorAll('.wave').forEach(wave => wave.style.setProperty('--playhead', `${elapsed/duration*100}%`));
    quote.forEach((line, i) => line.classList.toggle('active', i === (elapsed >= 13*60+2 ? 1 : 0)));
    if (elapsed >= duration) { playing = false; play.textContent = '▶'; play.setAttribute('aria-label','Reproducir'); return; }
    frame = requestAnimationFrame(tick);
  }
  play.addEventListener('click', () => {
    playing = !playing; last = 0;
    play.textContent = playing ? 'Ⅱ' : '▶';
    play.setAttribute('aria-label', playing ? 'Pausar' : 'Reproducir');
    if (playing) frame = requestAnimationFrame(tick); else cancelAnimationFrame(frame);
  });
}
const search = document.querySelector('.castor-search input');
if (search) {
  const result = document.querySelector('.result'), empty = document.querySelector('.empty');
  search.addEventListener('input', () => {
    const found = /inventario|existencia|sede|producto/i.test(search.value);
    result.hidden = !found; empty.hidden = found;
    const shown = found ? result : empty;
    shown.classList.remove('is-entering'); void shown.offsetWidth;
    if (!reduceMotion.matches) shown.classList.add('is-entering');
    empty.querySelector('span:last-child').textContent = `Para “${search.value || 'esta búsqueda'}”. Prueba con otros términos.`;
  });
}
const demo = document.querySelector('.motion-demo-toggle');
if (demo) demo.addEventListener('click', () => { const panel = document.querySelector('.motion-demo-panel'); panel.hidden = !panel.hidden; demo.setAttribute('aria-expanded', String(!panel.hidden)); });
