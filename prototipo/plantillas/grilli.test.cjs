const { test } = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const vm = require("node:vm");
const { join } = require("node:path");
const fuente = nombre => readFileSync(join(__dirname, "fuentes/grilli", nombre), "utf8");

// DOM mínimo para ejecutar los scripts reales sin dependencias ni navegador.
function abrir(telefono) {
  const nodos = {};
  const crear = () => ({
    children: [], attributes: {}, listeners: {}, value: "", textContent: "",
    append(...hijos) { this.children.push(...hijos); },
    addEventListener(tipo, accion) { this.listeners[tipo] = accion; },
    setAttribute(clave, valor) { this.attributes[clave] = valor; },
    getAttribute(clave) { return this.attributes[clave] ?? null; },
    removeAttribute(clave) { delete this[clave]; delete this.attributes[clave]; },
    focus() { documento.activeElement = this; },
    click() { if (!this.disabled) this.listeners.click(); }
  });
  const documento = { createElement: crear, getElementById: id => nodos[id] };
  for (const [, id] of fuente("index.html").matchAll(/id="([^"]+)"/g)) nodos[id] = crear();
  nodos.restaurante.textContent = 'Grilli & compañía';
  const contexto = { window: {}, document: documento, Intl, encodeURIComponent };
  vm.runInNewContext(fuente("datos.js"), contexto);
  contexto.window.GRILLI_CONFIG.telefono = telefono;
  vm.runInNewContext(fuente("app.js"), contexto);
  return { nodos, documento };
}

test("carrito, total exacto, codificación, foco y límite", () => {
  const { nodos: n, documento } = abrir("+34 (600) 000-000");
  const agregar = i => n.platos.children[i].children[3];
  const quitar = i => n.lineas.children[i].children[2];
  assert.equal(n.whatsapp.href, undefined);
  agregar(1).click(); agregar(1).click(); agregar(3).click();
  n.notas.value = "Sin cebolla & limón + <gracias>\nPara recoger";
  n.notas.listeners.input();
  const url = new URL(n.whatsapp.href);
  assert.equal(url.origin + url.pathname, "https://wa.me/34600000000");
  const mensaje = url.searchParams.get("text");
  assert.match(mensaje, /2 × Hamburguesa de la casa/);
  assert.match(mensaje, /1 × Limonada/);
  assert.match(mensaje, /28,50/);
  assert.ok(mensaje.includes(n.notas.value));
  assert.ok(mensaje.includes("Grilli & compañía"));
  assert.ok(n.whatsapp.href.includes("%26") && n.whatsapp.href.includes("%0A"));
  quitar(1).click(); quitar(1).click();
  assert.equal(documento.activeElement, agregar(1));
  quitar(3).click();
  assert.equal(n.whatsapp.href, undefined);
  assert.match(n.total.textContent, /0,00/);
  for (let i = 0; i < 110; i++) agregar(3).click();
  assert.equal(agregar(3).disabled, true);
  assert.match(new URL(n.whatsapp.href).searchParams.get("text"), /99 × Limonada/);
});

test("teléfono inválido nunca habilita WhatsApp", () => {
  for (const telefono of ["", "{{contacto.telefono}}", "00600000000", "123", "1234567890123456", "600abc00000"]) {
    const { nodos: n } = abrir(telefono);
    n.platos.children[0].children[3].click();
    assert.equal(n.whatsapp.href, undefined);
    assert.equal(n.whatsapp.getAttribute("aria-disabled"), "true");
  }
});
