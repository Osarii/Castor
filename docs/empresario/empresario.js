/* ============================================================
   Castor · Experiencia del empresario (4 pantallas lineales)
   ============================================================ */
(function () {
  var $ = function (id) { return document.getElementById(id); };

  var PASOS = [
    { id: 1, corto: 'Audio', titulo: '1 · Cuéntanos tu problema' },
    { id: 2, corto: 'Resumen', titulo: '2 · Confirma el resumen' },
    { id: 3, corto: 'Publicar', titulo: '3 · Presupuesto y publicar' },
    { id: 4, corto: 'Estado', titulo: '4 · Estado de tu trabajo' },
  ];

  var actual = 1;

  function pintarPasos() {
    $('paso-txt').textContent = 'Paso ' + actual + ' de ' + PASOS.length;
    $('pasos').innerHTML = PASOS.map(function (p) {
      var cls = p.id < actual ? 'hecho' : p.id === actual ? 'act' : '';
      var cur = p.id === actual ? ' aria-current="step"' : '';
      var num = p.id < actual ? '✓' : String(p.id);
      return '<li class="paso ' + cls + '"' + cur + '><span class="n">' + num + '</span><span class="lbl">' + p.corto + '</span></li>';
    }).join('');
  }

  function ir(n) {
    actual = Math.max(1, Math.min(PASOS.length, n));
    for (var i = 1; i <= PASOS.length; i++) {
      $('e' + i).hidden = i !== actual;
    }
    pintarPasos();
    window.scrollTo({ top: 0, behavior: 'auto' });
  }

  document.querySelectorAll('[data-ir]').forEach(function (el) {
    el.addEventListener('click', function () { ir(Number(el.dataset.ir)); });
  });

  $('btn-publicar').addEventListener('click', function () { ir(4); });

  /* Grabador con onda en vivo (micrófono real o demostración sin permiso) */
  var N = 32;
  var onda = $('onda');
  for (var b = 0; b < N; b++) onda.appendChild(document.createElement('i'));
  var barras = Array.prototype.slice.call(onda.children);

  var t0 = 0, tmr = 0, activo = false, stream = null, ctx = null, an = null, raf = 0, sim = false;
  function fmt(s) {
    return String(Math.floor(s / 60)).padStart(2, '0') + ':' + String(s % 60).padStart(2, '0');
  }
  function pintarOnda(vals) {
    barras.forEach(function (el, idx) { el.style.height = Math.max(4, vals[idx] * 52) + 'px'; });
  }
  function reposo() { pintarOnda(barras.map(function () { return 0.08; })); }
  reposo();

  function bucleMic() {
    var d = new Uint8Array(an.frequencyBinCount);
    (function paso() {
      an.getByteFrequencyData(d);
      pintarOnda(barras.map(function (_, i) { return d[Math.floor(i * d.length / N / 2)] / 255; }));
      raf = requestAnimationFrame(paso);
    })();
  }
  function simularOnda() {
    var k = 0;
    raf = setInterval(function () {
      k++;
      pintarOnda(barras.map(function (_, i) {
        return 0.12 + Math.abs(Math.sin(k * 0.35 + i * 0.5) * Math.cos(k * 0.12 + i * 0.2)) * 0.8;
      }));
    }, 90);
  }
  function marcarRec(on) {
    activo = on;
    var btn = $('rec');
    btn.classList.toggle('on', on);
    btn.setAttribute('aria-pressed', String(on));
    btn.setAttribute('aria-label', on ? 'Detener grabación' : 'Empezar a grabar');
    $('rec-ico').innerHTML = on
      ? '<rect x="6" y="6" width="12" height="12" rx="2" fill="currentColor"/>'
      : '<rect x="9" y="3" width="6" height="12" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3"/>';
    $('ayuda').textContent = on
      ? (sim ? 'Sin micrófono: demostración activa. Toca para detener.' : 'Grabando… toca para terminar')
      : 'Audio listo. Continúa al resumen.';
  }
  function empezarRec() {
    t0 = Date.now();
    $('tiempo').textContent = '00:00';
    tmr = setInterval(function () { $('tiempo').textContent = fmt(Math.floor((Date.now() - t0) / 1000)); }, 250);
    marcarRec(true);
  }
  function pararRec() {
    clearInterval(tmr);
    cancelAnimationFrame(raf);
    clearInterval(raf);
    if (stream) stream.getTracks().forEach(function (tr) { tr.stop(); });
    if (ctx) ctx.close();
    stream = ctx = null;
    sim = false;
    reposo();
    marcarRec(false);
  }

  $('rec').addEventListener('click', async function () {
    if (activo) {
      pararRec();
      $('ir-resumen').textContent = 'Siguiente: revisar resumen';
      return;
    }
    try {
      stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      ctx = new AudioContext();
      an = ctx.createAnalyser();
      an.fftSize = 256;
      ctx.createMediaStreamSource(stream).connect(an);
      bucleMic();
      empezarRec();
    } catch (e) {
      sim = true;
      simularOnda();
      empezarRec();
    }
  });
  $('ir-resumen').addEventListener('click', function () {
    if (activo) pararRec();
    ir(2);
  });

  /* Índice de pantallas (dialog nativo) y alternador de tema */
  var dlg = $('dlg-indice');
  $('abrir-indice').addEventListener('click', function () {
    $('indice-lista').innerHTML = PASOS.map(function (p) {
      var cur = p.id === actual ? ' aria-current="page"' : '';
      return '<li><button type="button" data-salto="' + p.id + '"' + cur + '>' + p.titulo + '</button></li>';
    }).join('');
    $('indice-lista').querySelectorAll('button').forEach(function (b) {
      b.addEventListener('click', function () {
        dlg.close();
        ir(Number(b.dataset.salto));
      });
    });
    dlg.showModal();
  });
  $('cerrar-indice').addEventListener('click', function () { dlg.close(); });

  var meta = document.querySelector('meta[name="color-scheme"]');
  var mq = window.matchMedia('(prefers-color-scheme: dark)');
  $('btn-tema').addEventListener('click', function () {
    var actualTema = (meta.content === 'dark' || meta.content === 'light')
      ? meta.content
      : (mq.matches ? 'dark' : 'light');
    var destino = actualTema === 'dark' ? 'light' : 'dark';
    var sys = mq.matches ? 'dark' : 'light';
    if (destino === sys) {
      try { localStorage.removeItem('castor-empresario-tema'); } catch (e) {}
      meta.content = 'light dark';
    } else {
      try { localStorage.setItem('castor-empresario-tema', destino); } catch (e) {}
      meta.content = destino;
    }
  });

  if (/^#e[1-4]$/.test(location.hash)) {
    ir(Number(location.hash.slice(2)));
  } else {
    ir(1);
  }
})();
