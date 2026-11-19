/* ============================================================
   Castor Trabajos · rediseño simple (5 pantallas lineales)
   ============================================================ */
(function () {
  var $ = function (id) { return document.getElementById(id); };

  var PASOS = [
    { id: 1, corto: 'Audio', titulo: '1 · Empresario: Cuéntanos tu problema' },
    { id: 2, corto: 'Resumen', titulo: '2 · Empresario: Confirma el resumen' },
    { id: 3, corto: 'Trabajos', titulo: '3 · FDE: Trabajos para ti' },
    { id: 4, corto: 'Detalle', titulo: '4 · FDE: Detalle del trabajo' },
    { id: 5, corto: 'Perfil', titulo: '5 · Perfil del FDE' },
  ];

  var TRABAJOS = [
    {
      id: 'ferreteria',
      titulo: 'Inventario y ventas conectados en una ferretería',
      sector: 'Comercio',
      precio: '$900 – $1,400',
      encaje: 92,
      resumen: 'Quieren dejar el Excel semanal y descontar existencias en el momento de cobrar cada venta.',
      hitos: [
        '1 · Levantamiento y diseño ($300)',
        '2 · Inventario conectado a ventas ($700)',
        '3 · Capacitación y entrega ($400)',
      ],
      aclaraciones: [
        '¿Se actualiza los miércoles o los viernes?',
        'Plazo de crédito para clientes frecuentes sin definir',
      ],
      empresario: 'Ferretería Los Álamos · 4.5 ★ (6 trabajos)',
    },
    {
      id: 'clinica',
      titulo: 'Agenda de citas y recordatorios para una clínica',
      sector: 'Salud',
      precio: '$600 – $900',
      encaje: 74,
      resumen: 'Centralizar citas que hoy llegan por WhatsApp y enviar recordatorios automáticos 24 h antes.',
      hitos: [
        '1 · Agenda y reglas de horario ($400)',
        '2 · Recordatorios y puesta en marcha ($500)',
      ],
      aclaraciones: ['Confirmar canal de recordatorio (correo o mensajería)'],
      empresario: 'Clínica San Lucas · 4.7 ★ (3 trabajos)',
    },
    {
      id: 'distribuidora',
      titulo: 'Seguimiento de entregas de una distribuidora',
      sector: 'Logística',
      precio: '$1,200 – $2,000',
      encaje: 61,
      resumen: 'Ver en qué ruta va cada pedido y registrar entrega sin llamadas al conductor.',
      hitos: [
        '1 · Mapa de rutas y estados ($400)',
        '2 · Registro de entrega móvil ($700)',
        '3 · Tablero y cierre ($900)',
      ],
      aclaraciones: ['Confirmar si usan teléfono personal o corporativo'],
      empresario: 'Distribuidora El Valle · 4.3 ★ (4 trabajos)',
    },
  ];

  var actual = 1;
  var sectorActivo = null;
  var trabajoActual = TRABAJOS[0];

  /* 1. Navegación lineal + indicador de pasos */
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
      $('s' + i).hidden = i !== actual;
    }
    pintarPasos();
    if (actual === 5) animarAnillo();
    window.scrollTo({ top: 0, behavior: 'auto' });
  }

  document.querySelectorAll('[data-ir]').forEach(function (el) {
    el.addEventListener('click', function () { ir(Number(el.dataset.ir)); });
  });

  /* 2. Pantalla 1: Grabador con onda en vivo (reutilizado de castor-componentes.html) */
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
      ? (sim ? 'Demostración activa · toca para detener' : 'Grabando… toca para terminar')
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

  /* 3. Pantalla 3 y 4: Trabajos para ti + Detalle */
  function llenarDetalle(t) {
    trabajoActual = t;
    $('det-meta').textContent = t.sector + ' · encaje ' + t.encaje + '%';
    $('t4').textContent = t.titulo;
    $('det-resumen').textContent = t.resumen;
    $('det-precio').textContent = t.precio;
    $('det-estado').hidden = true;
    $('btn-aceptar').disabled = false;
    $('btn-aceptar').textContent = 'Aceptar';
    $('det-extra').innerHTML =
      '<p class="mono">Hitos</p><ul class="lista-simple">' +
      t.hitos.map(function (h) { return '<li>' + h + '</li>'; }).join('') +
      '</ul><p class="mono" style="margin-top:12px">Por aclarar</p><ul class="lista-simple">' +
      t.aclaraciones.map(function (a) { return '<li>' + a + '</li>'; }).join('') +
      '</ul><p class="mono" style="margin-top:12px">Empresario</p><p class="tx-2" style="margin-top:4px">' +
      t.empresario + '</p>';
  }

  function abrirDetalle(t) {
    llenarDetalle(t);
    ir(4);
  }

  function pintarTrabajos() {
    var q = $('buscar').value.trim().toLowerCase();
    var filtrados = TRABAJOS.filter(function (t) {
      var okSector = !sectorActivo || t.sector === sectorActivo;
      var okTexto = !q || t.titulo.toLowerCase().includes(q) || t.sector.toLowerCase().includes(q);
      return okSector && okTexto;
    });
    var cont = $('tarjetas');
    cont.innerHTML = '';
    if (!filtrados.length) {
      var p = document.createElement('p');
      p.className = 'tx-2';
      p.textContent = 'No hay trabajos que coincidan con tu búsqueda.';
      cont.appendChild(p);
      return;
    }
    filtrados.forEach(function (t) {
      var btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'tarjeta';
      btn.innerHTML =
        '<div class="tarjeta-top"><span class="mono">' + t.sector + '</span><span class="encaje">' + t.encaje + '% encaje</span></div>' +
        '<h2>' + t.titulo + '</h2>' +
        '<span class="tarjeta-precio">' + t.precio + '</span>';
      btn.addEventListener('click', function () { abrirDetalle(t); });
      cont.appendChild(btn);
    });
  }

  $('buscar').addEventListener('input', pintarTrabajos);
  document.querySelectorAll('.sector').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var s = btn.dataset.sector;
      sectorActivo = sectorActivo === s ? null : s;
      document.querySelectorAll('.sector').forEach(function (x) {
        x.setAttribute('aria-pressed', String(x.dataset.sector === sectorActivo));
      });
      pintarTrabajos();
    });
  });

  $('btn-aceptar').addEventListener('click', function () {
    $('btn-aceptar').disabled = true;
    $('btn-aceptar').textContent = 'Trabajo aceptado';
    $('det-estado').textContent = 'Listo. «' + trabajoActual.titulo + '» pasó a tus trabajos en curso.';
    $('det-estado').hidden = false;
    setTimeout(function () { ir(5); }, 900);
  });

  /* 4. Pantalla 5: Anillo de puntuación */
  function animarAnillo() {
    var c = $('anillo-nota');
    var L = 2 * Math.PI * 58;
    c.style.strokeDasharray = String(L);
    c.style.strokeDashoffset = String(L);
    requestAnimationFrame(function () {
      requestAnimationFrame(function () { c.style.strokeDashoffset = String(L * (1 - 4.8 / 5)); });
    });
  }

  /* 5. Índice de pantallas (dialog nativo) y alternador de tema */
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
      try { localStorage.removeItem('castor-rediseno-tema'); } catch (e) {}
      meta.content = 'light dark';
    } else {
      try { localStorage.setItem('castor-rediseno-tema', destino); } catch (e) {}
      meta.content = destino;
    }
  });

  /* Inicio */
  pintarTrabajos();
  llenarDetalle(trabajoActual);
  if (/^#s[1-5]$/.test(location.hash)) {
    ir(Number(location.hash.slice(2)));
  } else {
    ir(1);
  }
})();
