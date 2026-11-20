// CRM básico: contactos, notas y seguimiento. Todo se guarda en el navegador (localStorage).
(function () {
  "use strict";
  var CLAVE = "crm-basico:" + (window.CRM_CONFIG ? window.CRM_CONFIG.empresa : "");
  var ESTADOS = { nuevo: "Nuevo", en_contacto: "En contacto", propuesta: "Propuesta", cliente: "Cliente", perdido: "Perdido" };
  var dias = parseInt(window.CRM_CONFIG && window.CRM_CONFIG.diasSeguimiento, 10);
  if (!(dias > 0)) dias = 7;

  var contactos = cargar();
  var seleccionado = null;
  var editando = null;

  var $ = function (id) { return document.getElementById(id); };

  function cargar() {
    try { return JSON.parse(localStorage.getItem(CLAVE)) || []; } catch (e) { return []; }
  }
  function guardar() {
    try { localStorage.setItem(CLAVE, JSON.stringify(contactos)); } catch (e) { /* sin almacenamiento */ }
  }
  function hoy() { return new Date().toISOString().slice(0, 10); }
  function enDias(n) { var d = new Date(); d.setDate(d.getDate() + n); return d.toISOString().slice(0, 10); }
  function vencido(c) { return !!c.seguimiento && c.seguimiento <= hoy() && c.estado !== "cliente" && c.estado !== "perdido"; }
  function nuevoId() { return String(Date.now()) + Math.random().toString(36).slice(2, 6); }
  function texto(tag, valor, clase) {
    var el = document.createElement(tag);
    el.textContent = valor;
    if (clase) el.className = clase;
    return el;
  }

  function filtrados() {
    var q = $("buscar").value.trim().toLowerCase();
    var f = $("filtro").value;
    return contactos.filter(function (c) {
      if (f !== "todos" && c.estado !== f) return false;
      return !q || [c.nombre, c.empresa, c.correo].join(" ").toLowerCase().indexOf(q) >= 0;
    }).sort(function (a, b) { return (a.seguimiento || "9999").localeCompare(b.seguimiento || "9999"); });
  }

  function pintarResumen() {
    var r = $("resumen");
    r.textContent = "";
    var venc = contactos.filter(vencido).length;
    [["Contactos", contactos.length, ""], ["Seguimientos vencidos", venc, venc ? "vencido" : ""]].forEach(function (p) {
      var d = document.createElement("div");
      d.className = p[2];
      d.appendChild(texto("b", String(p[1])));
      d.appendChild(texto("span", p[0]));
      r.appendChild(d);
    });
  }

  function pintarLista() {
    var ul = $("contactos");
    ul.textContent = "";
    var lista = filtrados();
    $("vacio").hidden = contactos.length > 0;
    lista.forEach(function (c) {
      var li = document.createElement("li");
      li.setAttribute("aria-selected", String(c.id === seleccionado));
      var izq = document.createElement("div");
      izq.appendChild(texto("strong", c.nombre));
      izq.appendChild(texto("small", [c.empresa, c.correo, c.telefono].filter(Boolean).join(" · ")));
      if (c.seguimiento) izq.appendChild(texto("small", "Seguimiento: " + c.seguimiento));
      li.appendChild(izq);
      li.appendChild(texto("span", vencido(c) ? "Vencido" : ESTADOS[c.estado], "etiqueta" + (vencido(c) ? " vencido-tag" : "")));
      li.addEventListener("click", function () { seleccionar(c.id); });
      ul.appendChild(li);
    });
  }

  function pintarDetalle() {
    var c = contactos.find(function (x) { return x.id === seleccionado; });
    $("detalle").hidden = !c;
    if (!c) return;
    $("detalle-nombre").textContent = c.nombre;
    var ul = $("notas");
    ul.textContent = "";
    (c.notas || []).slice().reverse().forEach(function (n) {
      var li = document.createElement("li");
      li.appendChild(texto("time", n.fecha));
      li.appendChild(texto("span", n.texto));
      ul.appendChild(li);
    });
  }

  function pintar() { pintarResumen(); pintarLista(); pintarDetalle(); }
  function seleccionar(id) { seleccionado = id; pintar(); }

  function limpiarFormulario() {
    editando = null;
    $("formulario").reset();
    $("formulario").elements.seguimiento.value = enDias(dias);
    $("titulo-form").textContent = "Nuevo contacto";
    $("cancelar").hidden = true;
  }

  $("formulario").addEventListener("submit", function (e) {
    e.preventDefault();
    var f = e.target.elements;
    var datos = { nombre: f.nombre.value.trim(), empresa: f.empresa.value.trim(), correo: f.correo.value.trim(),
      telefono: f.telefono.value.trim(), estado: f.estado.value, seguimiento: f.seguimiento.value };
    if (!datos.nombre) return;
    if (editando) {
      var c = contactos.find(function (x) { return x.id === editando; });
      Object.keys(datos).forEach(function (k) { c[k] = datos[k]; });
      seleccionado = c.id;
    } else {
      datos.id = nuevoId();
      datos.notas = [];
      contactos.push(datos);
      seleccionado = datos.id;
    }
    guardar();
    limpiarFormulario();
    pintar();
  });

  $("form-nota").addEventListener("submit", function (e) {
    e.preventDefault();
    var c = contactos.find(function (x) { return x.id === seleccionado; });
    var t = e.target.elements.texto.value.trim();
    if (!c || !t) return;
    c.notas = c.notas || [];
    c.notas.push({ fecha: new Date().toLocaleString("es"), texto: t });
    guardar();
    e.target.reset();
    pintarDetalle();
  });

  $("editar").addEventListener("click", function () {
    var c = contactos.find(function (x) { return x.id === seleccionado; });
    if (!c) return;
    editando = c.id;
    var f = $("formulario").elements;
    ["nombre", "empresa", "correo", "telefono", "estado", "seguimiento"].forEach(function (k) { f[k].value = c[k] || ""; });
    $("titulo-form").textContent = "Editar contacto";
    $("cancelar").hidden = false;
  });
  $("cancelar").addEventListener("click", limpiarFormulario);

  $("borrar").addEventListener("click", function () {
    var c = contactos.find(function (x) { return x.id === seleccionado; });
    if (!c || !window.confirm("¿Eliminar a " + c.nombre + " y sus notas?")) return;
    contactos = contactos.filter(function (x) { return x.id !== seleccionado; });
    seleccionado = null;
    guardar();
    pintar();
  });

  $("buscar").addEventListener("input", pintarLista);
  $("filtro").addEventListener("change", pintarLista);

  $("exportar").addEventListener("click", function () {
    var blob = new Blob([JSON.stringify(contactos, null, 2)], { type: "application/json" });
    var a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = "contactos.json";
    a.click();
    URL.revokeObjectURL(a.href);
  });

  limpiarFormulario();
  pintar();
})();
