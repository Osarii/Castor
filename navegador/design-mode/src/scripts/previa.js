(edit) => {
  const id = "__quimera_previa";
  const old = window.__quimeraPrevia;
  if (old) {
    if (old.nodo?.isConnected && old.nodo.nodeValue === old.puesto) old.nodo.nodeValue = old.texto;
    document.getElementById(id)?.remove();
    delete window.__quimeraPrevia;
  }
  if (!edit) return { quitada: true };
  let e;
  try { e = document.querySelector(edit.selector); } catch { return null; }
  if (!e) return null;
  // Solo reglas sueltas: una dentro de @media cambia con el tamaño y la edita el agente.
  const reglas = [];
  for (const hoja of document.styleSheets) {
    if (hoja.ownerNode?.id === id) continue;
    try {
      for (const r of hoja.cssRules)
        if (r.selectorText && !/::|:(hover|focus|active)/.test(r.selectorText) && e.matches(r.selectorText)) reglas.push(r);
    } catch { /* Hoja de otro origen. */ }
  }
  const general = (s) => /^(\*|:root|html|body|[a-z][a-z0-9]*)([,\s]|$)/i.test(s) || s.includes("*");
  const propia = reglas.findLast((r) => !general(r.selectorText));
  const css = [], estilos = {};
  for (const [nombre, valor] of Object.entries(edit.estilos || {})) {
    if (!CSS.supports(nombre, valor)) return { invalido: nombre };
    const declara = reglas.findLast((r) => !general(r.selectorText) && r.style.getPropertyValue(nombre));
    const regla = e.style.getPropertyValue(nombre) ? null : (declara || propia);
    let iguales = 1;
    try { if (regla) iguales = document.querySelectorAll(regla.selectorText).length; } catch { /* sin contar */ }
    estilos[nombre] = { regla: regla?.selectorText ?? null, iguales };
    css.push(`${regla?.selectorText ?? edit.selector}{${nombre}:${valor}!important}`);
  }
  if (css.length) {
    const hoja = document.createElement("style");
    hoja.id = id;
    hoja.textContent = css.join("\n") + `\n${edit.selector}{transition:none!important}`;
    document.head.append(hoja);
  }
  const estado = {};
  let texto = null;
  if (typeof edit.texto === "string") {
    const nodos = [...e.childNodes].filter((n) => n.nodeType === Node.TEXT_NODE && n.nodeValue.trim());
    if (nodos.length === 1) {
      const nodo = nodos[0];
      texto = nodo.nodeValue.trim();
      estado.nodo = nodo;
      estado.texto = nodo.nodeValue;
      nodo.nodeValue = nodo.nodeValue.replace(texto, () => edit.texto);
      estado.puesto = nodo.nodeValue;
    }
  }
  window.__quimeraPrevia = estado;
  const calculado = getComputedStyle(e);
  for (const nombre of Object.keys(estilos)) estilos[nombre].calculado = calculado.getPropertyValue(nombre);
  const r = e.getBoundingClientRect();
  return { estilos, texto, rect: { x: r.x, y: r.y, width: r.width, height: r.height } };
};
