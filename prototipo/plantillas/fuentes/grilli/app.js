(function () {
  "use strict";
  var config = window.GRILLI_CONFIG;
  var telefono = config.telefono.replace(/[+() .-]/g, "");
  var telefonoValido = /^[1-9]\d{7,14}$/.test(telefono);
  var cantidades = config.menu.map(function () { return 0; });
  var filas = [];
  var notas = document.getElementById("notas");
  var enlace = document.getElementById("whatsapp");
  var estado = document.getElementById("estado");
  var moneda = new Intl.NumberFormat("es", { style: "currency", currency: "EUR" });

  function elemento(tipo, texto) {
    var nodo = document.createElement(tipo);
    if (texto !== undefined) nodo.textContent = texto;
    return nodo;
  }
  function boton(texto, accion) {
    var nodo = elemento("button", texto);
    nodo.type = "button";
    nodo.addEventListener("click", accion);
    return nodo;
  }
  function actualizar() {
    var total = 0;
    var unidades = 0;
    var pedido = ["Hola, quisiera pedir en " + document.getElementById("restaurante").textContent + ":"];
    config.menu.forEach(function (plato, i) {
      var cantidad = cantidades[i];
      filas[i].fila.hidden = cantidad === 0;
      filas[i].cantidad.textContent = cantidad + " × " + plato.nombre;
      filas[i].precio.textContent = moneda.format(cantidad * plato.precio / 100);
      filas[i].agregar.disabled = cantidad === 99;
      filas[i].mas.disabled = cantidad === 99;
      total += cantidad * plato.precio;
      unidades += cantidad;
      if (cantidad) pedido.push(cantidad + " × " + plato.nombre + " — " + moneda.format(cantidad * plato.precio / 100));
    });
    document.getElementById("vacio").hidden = unidades > 0;
    document.getElementById("total").textContent = moneda.format(total / 100);
    pedido.push("Total de platos: " + moneda.format(total / 100));
    if (notas.value.trim()) pedido.push("Notas: " + notas.value.trim());
    pedido.push("¿Pueden confirmar disponibilidad, precio final y horario?");
    var disponible = unidades > 0 && telefonoValido;
    enlace.setAttribute("aria-disabled", String(!disponible));
    enlace.tabIndex = disponible ? 0 : -1;
    if (disponible) enlace.href = "https://wa.me/" + telefono + "?text=" + encodeURIComponent(pedido.join("\n"));
    else enlace.removeAttribute("href");
    estado.textContent = !telefonoValido
      ? "Pedidos no disponibles: falta configurar un teléfono de WhatsApp internacional válido."
      : unidades ? unidades + " unidades en tu pedido. Revisa el total antes de enviarlo." : "Añade un plato para habilitar el envío.";
  }

  config.menu.forEach(function (plato, i) {
    var articulo = elemento("article");
    articulo.append(elemento("h3", plato.nombre), elemento("p", plato.descripcion), elemento("strong", moneda.format(plato.precio / 100)));
    var agregar = boton("Añadir " + plato.nombre, function () {
      if (cantidades[i] < 99) cantidades[i]++;
      actualizar();
    });
    articulo.append(agregar);
    document.getElementById("platos").append(articulo);
    var fila = elemento("li");
    var cantidad = elemento("span");
    var precio = elemento("strong");
    var menos = boton("Quitar uno de " + plato.nombre, function () {
      cantidades[i] = Math.max(0, cantidades[i] - 1);
      actualizar();
      if (!cantidades[i]) agregar.focus();
    });
    var mas = boton("Añadir uno de " + plato.nombre, function () {
      if (cantidades[i] < 99) cantidades[i]++;
      actualizar();
    });
    fila.append(cantidad, precio, menos, mas);
    document.getElementById("lineas").append(fila);
    filas.push({ fila: fila, cantidad: cantidad, precio: precio, agregar: agregar, mas: mas });
  });
  notas.addEventListener("input", actualizar);
  enlace.addEventListener("click", function (evento) {
    if (enlace.getAttribute("aria-disabled") === "true") evento.preventDefault();
  });
  actualizar();
})();
