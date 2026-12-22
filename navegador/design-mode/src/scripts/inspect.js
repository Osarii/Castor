(point) => {
  const safe = (e) =>
    e &&
    !e.matches(
      'input,textarea,[contenteditable]:not([contenteditable="false"]),script,style',
    );
  const esc = (value) => CSS.escape(value);
  const selector = (e) => {
    if (e.id && document.querySelectorAll("#" + esc(e.id)).length === 1)
      return "#" + esc(e.id);
    for (const key of ["data-testid", "data-test"])
      if (e.hasAttribute(key)) {
        const s = "[" + key + '="' + esc(e.getAttribute(key)) + '"]';
        if (document.querySelectorAll(s).length === 1) return s;
      }
    for (const key of ["aria-label", "role"])
      if (e.getAttribute(key)) {
        const s =
          e.localName + "[" + key + '="' + esc(e.getAttribute(key)) + '"]';
        if (document.querySelectorAll(s).length === 1) return s;
      }
    const classes = [...e.classList]
      .filter((c) => !c.startsWith("svelte-") && !c.startsWith("css-"))
      .slice(0, 3);
    if (classes.length) {
      const s = e.localName + classes.map((c) => "." + esc(c)).join("");
      if (document.querySelectorAll(s).length === 1) return s;
    }
    const parts = [];
    while (e && parts.length < 12) {
      let part = e.localName;
      if (e.id && document.querySelectorAll("#" + esc(e.id)).length === 1) {
        parts.unshift("#" + esc(e.id));
        break;
      }
      const peers = e.parentElement
        ? [...e.parentElement.children].filter(
            (x) => x.localName === e.localName,
          )
        : [];
      if (peers.length > 1)
        part += ":nth-of-type(" + (peers.indexOf(e) + 1) + ")";
      parts.unshift(part);
      e = e.parentElement;
    }
    return parts.join(" > ");
  };
  let e = point.selector
    ? document.querySelector(point.selector)
    : document.elementFromPoint(point.x, point.y);
  if (point.parent) e = e?.parentElement;
  if (!safe(e)) return null;
  const attrs = {};
  for (const k of [
    "id",
    "class",
    "role",
    "aria-label",
    "aria-labelledby",
    "alt",
    "title",
    "data-testid",
    "data-test",
  ])
    if (e.hasAttribute(k)) attrs[k] = e.getAttribute(k).slice(0, 300);
  const isVisible = (node) =>
    node.checkVisibility
      ? node.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })
      : node.getClientRects().length > 0;
  const escape = (s) =>
    s
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replaceAll('"', "&quot;");
  const allowed = [
    "id",
    "class",
    "role",
    "aria-label",
    "alt",
    "title",
    "data-testid",
  ];
  let budget = 40;
  const htmlFor = (node, depth) => {
    if (--budget < 0) return "";
    if (node.nodeType === Node.TEXT_NODE)
      return safe(node.parentElement)
        ? escape((node.textContent || "").slice(0, 300))
        : "";
    if (
      node.nodeType !== Node.ELEMENT_NODE ||
      !safe(node) ||
      node.hidden ||
      !isVisible(node)
    )
      return "";
    const attr = [...node.attributes]
      .filter((a) => allowed.includes(a.name))
      .map((a) => " " + a.name + '="' + escape(a.value.slice(0, 300)) + '"')
      .join("");
    const children =
      depth > 0
        ? [...node.childNodes]
            .slice(0, 20)
            .map((n) => htmlFor(n, depth - 1))
            .join("")
        : "";
    return (
      "<" + node.localName + attr + ">" + children + "</" + node.localName + ">"
    );
  };
  const html = htmlFor(e, 3).slice(0, 8000);
  const walker = document.createTreeWalker(e, NodeFilter.SHOW_TEXT);
  let visible = "",
    n,
    count = 0;
  while ((n = walker.nextNode()) && count++ < 200 && visible.length < 600) {
    const parent = n.parentElement;
    if (safe(parent) && isVisible(parent)) visible += (n.textContent || "") + " ";
  }
  const css = getComputedStyle(e),
    computed = {},
    inline = {},
    inherited = {};
  const properties = [
    "color",
    "background-color",
    "font-family",
    "font-size",
    "font-weight",
    "line-height",
    "width",
    "height",
    "min-width",
    "max-width",
    "margin",
    "padding",
    "border",
    "border-radius",
    "box-shadow",
    "display",
    "position",
    "flex-direction",
    "justify-content",
    "align-items",
    "grid-template-columns",
    "gap",
    "opacity",
    "transform",
    "transition",
  ];
  for (const k of properties) computed[k] = css.getPropertyValue(k);
  for (const k of e.style)
    if (properties.includes(k)) inline[k] = e.style.getPropertyValue(k);
  if (e.parentElement) {
    const p = getComputedStyle(e.parentElement);
    for (const k of [
      "color",
      "font-family",
      "font-size",
      "font-weight",
      "line-height",
    ])
      inherited[k] = p.getPropertyValue(k);
  }
  const rules = [];
  for (const sheet of [...document.styleSheets]) {
    try {
      for (const rule of [...sheet.cssRules])
        if (rule.selectorText && e.matches(rule.selectorText))
          rules.push({
            selector: rule.selectorText,
            css: rule.style.cssText.slice(0, 2000),
            source: sheet.href
              ? new URL(sheet.href).pathname
              : "inline stylesheet",
          });
    } catch {}
    if (rules.length >= 30) break;
  }
  const r = e.getBoundingClientRect();
  const element = {
    node: 1,
    parent: e.parentElement ? 2 : null,
    tag: e.localName,
    selector: selector(e),
    attributes: attrs,
    text: visible.trim().slice(0, 600),
    html,
    rect: { x: r.x, y: r.y, width: r.width, height: r.height },
    computed,
    inline: JSON.stringify(inline),
    details: {
      // Texto propio, editable solo si es un único tramo.
      own_text: (() => {
        const own = [...e.childNodes].filter((c) => c.nodeType === Node.TEXT_NODE && c.nodeValue.trim());
        return own.length === 1 && own[0].nodeValue.length <= 2000 ? own[0].nodeValue.trim() : null;
      })(),
      styles: { inline, parent_values: inherited, rules: rules.slice(0, 30) },
      parent: e.parentElement
        ? {
            tag: e.parentElement.localName,
            selector: selector(e.parentElement),
          }
        : null,
      children: [...e.children]
        .filter(safe)
        .slice(0, 12)
        .map((c) => ({ tag: c.localName, selector: selector(c) })),
    },
  };
  return {
    element,
    styles: {
      computed,
      inline,
      parent_values: inherited,
      rules: rules.slice(0, 30),
    },
  };
};
