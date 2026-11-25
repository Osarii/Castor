// Ejecutar tras abrir fuentes/grilli/index.html con playwright-cli:
// playwright-cli -s=grilli run-code --filename=prototipo/plantillas/verificar-grilli.js
async page => {
  function comprobar(condicion, mensaje) {
    if (!condicion) throw new Error(mensaje);
  }
  const errores = [];
  page.on("pageerror", error => errores.push(error.message));
  page.on("console", mensaje => { if (mensaje.type() === "error") errores.push(mensaje.text()); });
  const externos = [];
  page.on("request", peticion => { if (/^https?:/.test(peticion.url())) externos.push(peticion.url()); });
  await page.reload();
  const envio = page.locator("#whatsapp");
  comprobar(await envio.getAttribute("href") === null, "No debe enviar sin teléfono configurado");
  await page.getByRole("button", { name: "Añadir Limonada", exact: true }).click();
  comprobar(await envio.getAttribute("href") === null, "Un carrito no habilita un teléfono inválido");

  // Dato de prueba local: no navegar ni enviar mensajes a este número.
  await page.addInitScript(() => {
    Object.defineProperty(window, "GRILLI_CONFIG", {
      configurable: true,
      set(config) {
        Object.defineProperty(window, "GRILLI_CONFIG", { value: { ...config, telefono: "+34 (600) 000-000" }, configurable: true });
      }
    });
  });
  await page.reload();
  comprobar(await envio.getAttribute("aria-disabled") === "true", "Carrito vacío deshabilitado");
  await page.getByRole("button", { name: "Añadir Hamburguesa de la casa", exact: true }).click();
  await page.getByRole("button", { name: "Añadir Hamburguesa de la casa", exact: true }).click();
  await page.getByRole("button", { name: "Añadir Limonada", exact: true }).click();
  const nota = "Sin cebolla & limón + <gracias>\nPara recoger";
  await page.getByLabel("Notas para el restaurante (opcional)").fill(nota);
  const href = await envio.getAttribute("href");
  const url = new URL(href);
  comprobar(url.origin === "https://wa.me" && url.pathname === "/34600000000", "Destino internacional incorrecto");
  const texto = url.searchParams.get("text");
  comprobar(texto.includes("2 × Hamburguesa de la casa") && texto.includes("1 × Limonada"), "Faltan cantidades");
  comprobar(texto.includes("28,50") && texto.includes(nota), "Total o codificación del pedido incorrectos");
  comprobar(href.includes("%26") && href.includes("%2B") && href.includes("%0A"), "El pedido debe ir codificado");
  comprobar(await envio.getAttribute("aria-disabled") === "false", "Envío habilitado");
  for (const width of [320, 760, 1280]) {
    await page.setViewportSize({ width, height: 900 });
    comprobar(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "Desbordamiento a " + width);
  }
  await page.screenshot({ path: "/tmp/grilli-escritorio.png", fullPage: true });
  await page.setViewportSize({ width: 375, height: 812 });
  await page.screenshot({ path: "/tmp/grilli-movil.png", fullPage: true });
  await page.getByRole("button", { name: "Quitar uno de Hamburguesa de la casa", exact: true }).click();
  comprobar((await page.locator("#total").textContent()).includes("16,00"), "No resta el precio");
  await page.getByRole("button", { name: "Quitar uno de Hamburguesa de la casa", exact: true }).click();
  comprobar(await page.getByRole("button", { name: "Añadir Hamburguesa de la casa", exact: true }).evaluate(e => e === document.activeElement), "Se pierde el foco al quitar una fila");
  await page.getByRole("button", { name: "Quitar uno de Limonada", exact: true }).click();
  comprobar(await envio.getAttribute("href") === null, "Vaciar debe retirar el enlace");
  comprobar((await page.locator("#total").textContent()).includes("0,00"), "Total vacío incorrecto");
  const agregar = page.getByRole("button", { name: "Añadir Limonada", exact: true });
  await agregar.focus();
  await page.keyboard.press("Enter");
  comprobar((await page.locator("#total").textContent()).includes("3,50"), "No funciona con teclado");
  await page.evaluate(() => {
    const agregar = [...document.querySelectorAll("#platos button")].at(-1);
    for (let i = 0; i < 110; i++) agregar.click();
  });
  comprobar(await agregar.isDisabled(), "Falta límite de cantidad");
  comprobar(new URL(await envio.getAttribute("href")).searchParams.get("text").includes("99 × Limonada"), "Límite incorrecto");
  comprobar(errores.length === 0, "Errores de navegador: " + errores.join("; "));
  comprobar(externos.length === 0, "La plantilla hace peticiones externas");
  return "OK: carrito, total, teléfono, codificación, vaciado, teclado, límite, responsive y consola; no se envió ningún pedido.";
}
