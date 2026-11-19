(function () {
  /* 1. Onda de audio (Pantalla 1) */
  var onda = document.getElementById('onda');
  if (onda) {
    for (var i = 0; i < 64; i++) {
      var bar = document.createElement('i');
      bar.style.height = (8 + Math.abs(Math.sin(i * 0.45) * Math.cos(i * 0.13)) * 44) + 'px';
      onda.appendChild(bar);
    }
  }

  /* 2. Alternador de modo oscuro (sigue preferencia del sistema y permite anular) */
  var metaScheme = document.querySelector('meta[name="color-scheme"]');
  var btnTema = document.getElementById('btn-tema');
  var mqDark = window.matchMedia('(prefers-color-scheme: dark)');

  function getSystemScheme() {
    return mqDark.matches ? 'dark' : 'light';
  }
  function getStoredScheme() {
    try {
      var v = localStorage.getItem('castor-color-scheme');
      return (v === 'light' || v === 'dark') ? v : null;
    } catch (e) {
      return null;
    }
  }
  function getRenderedScheme() {
    return getStoredScheme() || getSystemScheme();
  }
  function applyScheme(value) {
    metaScheme.content = value || 'light dark';
  }

  if (btnTema) {
    btnTema.addEventListener('click', function () {
      var target = getRenderedScheme() === 'dark' ? 'light' : 'dark';
      if (target === getSystemScheme()) {
        try { localStorage.removeItem('castor-color-scheme'); } catch (e) {}
        applyScheme(null);
      } else {
        try { localStorage.setItem('castor-color-scheme', target); } catch (e) {}
        applyScheme(target);
      }
    });
  }
  window.addEventListener('storage', function (ev) {
    if (ev.key === 'castor-color-scheme') {
      applyScheme(ev.newValue === 'light' || ev.newValue === 'dark' ? ev.newValue : null);
    }
  });

  /* 3. Pestañas con navegación por teclado (ArrowLeft, ArrowRight, Home, End) */
  var tabs = Array.prototype.slice.call(document.querySelectorAll('.nav [role="tab"]'));
  var panels = Array.prototype.slice.call(document.querySelectorAll('[role="tabpanel"]'));

  function selectTab(tab, shouldFocus) {
    var targetId = 'p' + tab.dataset.p;
    tabs.forEach(function (t) {
      var active = t === tab;
      t.setAttribute('aria-selected', active ? 'true' : 'false');
      t.tabIndex = active ? 0 : -1;
    });
    panels.forEach(function (p) {
      p.hidden = p.id !== targetId;
    });
    tab.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    if (shouldFocus) tab.focus();
  }

  tabs.forEach(function (tab, idx) {
    tab.addEventListener('click', function () {
      selectTab(tab, false);
    });
    tab.addEventListener('keydown', function (e) {
      var nextIdx = null;
      if (e.key === 'ArrowRight' || e.key === 'ArrowDown') nextIdx = (idx + 1) % tabs.length;
      else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') nextIdx = (idx - 1 + tabs.length) % tabs.length;
      else if (e.key === 'Home') nextIdx = 0;
      else if (e.key === 'End') nextIdx = tabs.length - 1;
      if (nextIdx !== null) {
        e.preventDefault();
        selectTab(tabs[nextIdx], true);
      }
    });
  });

  /* Enlaces internos entre pantallas (ej. "Revisar y aprobar hito" -> pantalla 6) */
  document.querySelectorAll('[data-go]').forEach(function (el) {
    el.addEventListener('click', function () {
      var targetTab = tabs.find(function (t) { return t.dataset.p === el.dataset.go; });
      if (targetTab) selectTab(targetTab, true);
    });
  });

  /* Selección inicial por hash (#p1..#p8) si está presente */
  if (/^#p[1-8]$/.test(location.hash)) {
    var initTab = tabs.find(function (t) { return t.dataset.p === location.hash.slice(2); });
    if (initTab) selectTab(initTab, false);
  }

  /* 4. Chat interactivo (Pantalla 5) */
  var chatForm = document.getElementById('chat-form');
  var chatInput = document.getElementById('chat-input');
  var chatLog = document.getElementById('chat-log');
  if (chatForm && chatInput && chatLog) {
    chatForm.addEventListener('submit', function (e) {
      e.preventDefault();
      var txt = chatInput.value.trim();
      if (!txt) return;
      var msg = document.createElement('div');
      msg.className = 'msg out';
      msg.textContent = txt;
      var meta = document.createElement('span');
      meta.className = 'msg-meta';
      meta.textContent = 'Tú · ahora';
      msg.appendChild(meta);
      chatLog.appendChild(msg);
      chatLog.scrollTop = chatLog.scrollHeight;
      chatInput.value = '';
      chatInput.focus();
    });
  }

  /* 5. Aprobación de hito y liberación de pago (Pantalla 6) */
  var confHito = document.getElementById('conf-hito');
  var btnLiberar = document.getElementById('btn-liberar');
  var btnAjustes = document.getElementById('btn-ajustes');
  var pagoEstado = document.getElementById('pago-estado');
  if (btnLiberar && confHito && pagoEstado) {
    btnLiberar.addEventListener('click', function () {
      if (!confHito.checked) {
        pagoEstado.className = 'aviso warn';
        pagoEstado.textContent = 'Marca la casilla de confirmación antes de liberar el pago.';
        pagoEstado.hidden = false;
        confHito.focus();
        return;
      }
      pagoEstado.className = 'aviso ok';
      pagoEstado.textContent = 'Hito 1 aprobado. Se liberaron $300.00 a Ana Mora y se activó el Hito 2.';
      pagoEstado.hidden = false;
      btnLiberar.disabled = true;
    });
  }
  if (btnAjustes && pagoEstado) {
    btnAjustes.addEventListener('click', function () {
      pagoEstado.className = 'aviso warn';
      pagoEstado.textContent = 'Solicitud de ajustes abierta. Puedes detallar los cambios en el chat del trabajo.';
      pagoEstado.hidden = false;
    });
  }

  /* 6. Estrellas interactivas por criterio (Pantalla 7) */
  var criterios = Array.prototype.slice.call(document.querySelectorAll('.criterio'));
  var promedioEl = document.getElementById('promedio-calif');

  function actualizarPromedio() {
    if (!promedioEl || !criterios.length) return;
    var suma = criterios.reduce(function (acc, c) { return acc + Number(c.dataset.valor || 0); }, 0);
    promedioEl.textContent = (suma / criterios.length).toFixed(1);
  }

  criterios.forEach(function (crit) {
    var grupo = crit.querySelector('.estrellas-grupo');
    if (!grupo) return;
    var valor = Number(crit.dataset.valor || 5);
    var btns = [];

    function pintar(v) {
      crit.dataset.valor = String(v);
      btns.forEach(function (b, idx) {
        var n = idx + 1;
        b.classList.toggle('on', n <= v);
        b.setAttribute('aria-checked', n === v ? 'true' : 'false');
        b.tabIndex = n === v ? 0 : -1;
      });
      actualizarPromedio();
    }

    for (var n = 1; n <= 5; n++) {
      (function (num) {
        var b = document.createElement('button');
        b.type = 'button';
        b.className = 'estrella-btn';
        b.setAttribute('role', 'radio');
        b.setAttribute('aria-label', num + (num === 1 ? ' estrella de 5' : ' estrellas de 5'));
        b.innerHTML = '<svg aria-hidden="true" viewBox="0 0 24 24" fill="currentColor"><path d="M12 2.5 14.9 8.4l6.5.9-4.7 4.6 1.1 6.5L12 17.3l-5.8 3.1 1.1-6.5-4.7-4.6 6.5-.9L12 2.5z"/></svg>';
        b.addEventListener('click', function () { pintar(num); });
        b.addEventListener('keydown', function (e) {
          var cur = Number(crit.dataset.valor || 5);
          var next = null;
          if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next = Math.min(5, cur + 1);
          else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next = Math.max(1, cur - 1);
          if (next !== null) {
            e.preventDefault();
            pintar(next);
            btns[next - 1].focus();
          }
        });
        btns.push(b);
        grupo.appendChild(b);
      })(n);
    }
    pintar(valor);
  });

  var formCalif = document.getElementById('form-calif');
  var califEstado = document.getElementById('calif-estado');
  if (formCalif && califEstado) {
    formCalif.addEventListener('submit', function (e) {
      e.preventDefault();
      califEstado.textContent = 'Calificación publicada (' + (promedioEl ? promedioEl.textContent : '4.8') + ' / 5). La puntuación de Ana Mora se ha actualizado.';
      califEstado.hidden = false;
    });
  }
})();
