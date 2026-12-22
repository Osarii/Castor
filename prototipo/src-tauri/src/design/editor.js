(datos) => {
  // Vive dentro de la página: dibuja el contorno de lo que se toca y anota el clic. No envía nada;
  // Quimera pregunta. Con `activo` en falso se retira por completo.
  let ed = window.__quimeraEditor;
  if (!datos.activo) { ed?.quitar(); return null; }
  if (!ed) {
    const raiz = document.createElement("div");
    raiz.style.cssText = "all:initial;position:fixed;inset:0;z-index:2147483647;pointer-events:none";
    const sombra = raiz.attachShadow({ mode: "closed" });
    const caja = (grosor) => {
      const c = document.createElement("div"), t = document.createElement("span");
      c.style.cssText = `position:absolute;display:none;box-sizing:border-box;border:${grosor}px solid;border-radius:3px`;
      t.style.cssText = "position:absolute;left:-2px;bottom:100%;padding:4px 6px;border-radius:4px 4px 0 0;font:600 13px/1 -apple-system,system-ui,sans-serif;white-space:nowrap;max-width:300px;overflow:hidden";
      c.append(t); sombra.append(c);
      return { c, t };
    };
    const sobre = caja(1), fijo = caja(2);
    let bajo = null, cuadro = 0, toque = null;
    const poner = ({ c, t }, e, nombre) => {
      const r = e?.isConnected ? e.getBoundingClientRect() : null;
      if (!r || (!r.width && !r.height)) { c.style.display = "none"; return; }
      c.style.display = "block";
      c.style.borderColor = ed.color;
      c.style.left = r.x + "px"; c.style.top = r.y + "px"; c.style.width = r.width + "px"; c.style.height = r.height + "px";
      t.textContent = nombre || ""; t.style.display = nombre ? "block" : "none";
      t.style.background = ed.color; t.style.color = ed.texto;
      // Sin sitio arriba, el nombre va por dentro.
      t.style.bottom = r.y < 22 ? "auto" : "100%"; t.style.top = r.y < 22 ? "0" : "auto";
    };
    const seguir = () => {
      let e = null;
      try { e = ed.selector ? document.querySelector(ed.selector) : null; } catch { /* selector viejo */ }
      poner(fijo, e, ed.nombre);
      poner(sobre, bajo !== e ? bajo : null, "");
      cuadro = requestAnimationFrame(seguir);
    };
    const frenar = (ev) => { ev.preventDefault(); ev.stopImmediatePropagation(); };
    const mover = (ev) => { bajo = document.elementFromPoint(ev.clientX, ev.clientY); };
    const tocar = (ev) => { frenar(ev); if (ev.type === "click") toque = { x: ev.clientX, y: ev.clientY }; };
    const tecla = (ev) => {
      if (ev.metaKey || ev.ctrlKey || ev.altKey) return;
      if (ev.key === "Escape") toque = { escape: true };
      if (!/^(Arrow|Page|Home|End| )/.test(ev.key)) frenar(ev);
    };
    const fuera = () => { bajo = null; };
    const eventos = [["pointermove", mover], ["pointerdown", tocar], ["pointerup", tocar], ["mousedown", tocar], ["mouseup", tocar], ["click", tocar], ["dblclick", tocar], ["submit", frenar], ["keydown", tecla]];
    for (const [n, f] of eventos) window.addEventListener(n, f, { capture: true, passive: false });
    document.documentElement.addEventListener("pointerleave", fuera);
    document.documentElement.append(raiz);
    ed = window.__quimeraEditor = {
      leer() { const t = toque; toque = null; return t; },
      ocultar(si) { raiz.style.display = si ? "none" : "block"; },
      quitar() {
        cancelAnimationFrame(cuadro); raiz.remove();
        for (const [n, f] of eventos) window.removeEventListener(n, f, { capture: true });
        document.documentElement.removeEventListener("pointerleave", fuera);
        delete window.__quimeraEditor;
      },
    };
    Object.assign(ed, datos);
    seguir();
  }
  Object.assign(ed, { selector: datos.selector || null, nombre: datos.nombre || "", color: datos.color, texto: datos.texto });
  return ed.leer();
};
