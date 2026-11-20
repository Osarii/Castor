const $ = (selector) => document.querySelector(selector);
const kinds = {
  bug: "Error",
  recomendacion: "Idea",
  experiencia: "Experiencia",
};
const states = {
  nuevo: "Nuevo",
  en_revision: "En revisión",
  planificado: "Planificado",
  resuelto: "Resuelto",
  cerrado: "Cerrado",
};
let token = "";
function message(value, error = false) {
  $("#message").textContent = value;
  $("#message").classList.toggle("error", error);
}
async function api(path, options = {}) {
  const response = await fetch(path, {
    ...options,
    headers: {
      "Content-Type": "application/json",
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
      ...options.headers,
    },
  });
  const data = await response.json();
  if (!response.ok) {
    const error = new Error(data.error || "No se pudo completar la operación.");
    error.status = response.status;
    throw error;
  }
  return data;
}
function element(tag, value, className) {
  const node = document.createElement(tag);
  node.textContent = value;
  if (className) node.className = className;
  return node;
}
if (document.body.dataset.view === "portal") {
  const form = $("#report-form");
  form.addEventListener("change", () => {
    $("#bug-fields").hidden = form.elements.kind.value !== "bug";
  });
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    const button = form.querySelector("button[type=submit]");
    button.disabled = true;
    message("Enviando tu comentario…");
    const data = Object.fromEntries(new FormData(form));
    data.consent = form.elements.consent.checked;
    if (data.kind !== "bug") {
      data.steps = "";
      data.expected = "";
    }
    try {
      const report = await api("/api/reports", {
        method: "POST",
        body: JSON.stringify(data),
      });
      message("");
      form.hidden = true;
      $("#reference").value = report.id;
      $("#success").hidden = false;
      $("#success").focus();
    } catch (error) {
      message(error.message, true);
    } finally {
      button.disabled = false;
    }
  });
  $("#another").addEventListener("click", () => {
    form.reset();
    $("#bug-fields").hidden = false;
    form.hidden = false;
    $("#success").hidden = true;
    $("#title").focus();
  });
} else {
  let items = [],
    page = 1,
    total = 0,
    selected = null;
  const list = $("#report-list");
  function draw() {
    list.replaceChildren();
    const query = $("#query").value.toLocaleLowerCase();
    const visible = items.filter(
      (item) =>
        (!$("#status-filter").value ||
          item.status === $("#status-filter").value) &&
        (!$("#kind-filter").value || item.kind === $("#kind-filter").value) &&
        [item.title, item.email, item.id, item.name, item.description]
          .join(" ")
          .toLocaleLowerCase()
          .includes(query),
    );
    $("#count").textContent =
      `${total} reportes en total · ${visible.length} visibles en esta página`;
    for (const item of visible) {
      const button = element(
        "button",
        "",
        `report-row${item.id === selected ? " selected" : ""}`,
      );
      button.append(
        element(
          "span",
          `${kinds[item.kind]} · ${states[item.status]} · ${item.priority}`,
          "meta",
        ),
        element("strong", item.title),
        element(
          "span",
          `${item.name || "Anónimo"} · ${new Date(item.created_at).toLocaleDateString("es")}`,
          "quiet",
        ),
      );
      button.addEventListener("click", () => {
        selected = item.id;
        draw();
        detail(item);
      });
      list.append(button);
    }
    if (!visible.length)
      list.append(
        element(
          "p",
          "No hay comentarios que coincidan con estos filtros.",
          "empty",
        ),
      );
    $("#prev").disabled = page === 1;
    $("#next").disabled = page * 50 >= total;
    $("#page-label").textContent =
      `Página ${page} de ${Math.max(1, Math.ceil(total / 50))}`;
  }
  function detail(item) {
    const panel = $("#detail");
    panel.replaceChildren();
    panel.append(
      element("p", kinds[item.kind], "eyebrow"),
      element("h2", item.title),
    );
    for (const [label, value] of [
      ["Referencia", item.id],
      ["Descripción", item.description],
      ["Pasos para reproducir", item.steps],
      ["Resultado esperado", item.expected],
      [
        "Versión / sistema",
        [item.version, item.platform].filter(Boolean).join(" · "),
      ],
      ["Contacto", [item.name, item.email].filter(Boolean).join(" · ")],
      ["Recibido", new Date(item.created_at).toLocaleString("es")],
    ]) {
      if (!value) continue;
      panel.append(element("h3", label), element("p", value, "preserve"));
    }
    const form = document.createElement("form");
    for (const [name, label, options] of [
      ["status", "Estado", states],
      ["priority", "Prioridad", { baja: "Baja", media: "Media", alta: "Alta" }],
    ]) {
      const field = element("label", label);
      field.htmlFor = `edit-${name}`;
      const select = document.createElement("select");
      select.id = `edit-${name}`;
      select.name = name;
      for (const [value, title] of Object.entries(options)) {
        const option = element("option", title);
        option.value = value;
        select.append(option);
      }
      select.value = item[name];
      form.append(field, select);
    }
    const label = element("label", "Notas internas · solo para gestión");
    label.htmlFor = "edit-notes";
    const notes = document.createElement("textarea");
    notes.id = "edit-notes";
    notes.name = "notes";
    notes.rows = 5;
    notes.maxLength = 5000;
    notes.value = item.notes;
    const submit = element("button", "Guardar seguimiento", "primary");
    submit.type = "submit";
    const result = element("p", "");
    result.setAttribute("role", "status");
    form.append(label, notes, result, submit);
    panel.append(form);
    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      submit.disabled = true;
      result.textContent = "Guardando…";
      try {
        const { item: updated } = await api(`/api/admin/reports/${item.id}`, {
          method: "PATCH",
          body: JSON.stringify(Object.fromEntries(new FormData(form))),
        });
        items = items.map((row) => (row.id === updated.id ? updated : row));
        result.textContent = "Seguimiento guardado.";
        draw();
      } catch (error) {
        result.textContent = error.message;
      } finally {
        submit.disabled = false;
      }
    });
  }
  async function load() {
    message("Cargando reportes…");
    try {
      const data = await api(`/api/admin/reports?page=${page}`);
      items = data.items;
      total = data.total;
      $("#login").hidden = true;
      $("#dashboard").hidden = false;
      $("#logout").hidden = false;
      selected = null;
      $("#detail").replaceChildren(
        element(
          "p",
          "Selecciona un comentario para revisar sus detalles.",
          "empty",
        ),
      );
      draw();
      message("");
    } catch (error) {
      message(error.message, true);
      if (error.status === 401) logout(false);
    }
  }
  function logout(clearMessage = true) {
    token = "";
    items = [];
    selected = null;
    $("#token").value = "";
    $("#login").hidden = false;
    $("#dashboard").hidden = true;
    $("#logout").hidden = true;
    list.replaceChildren();
    $("#detail").replaceChildren();
    if (clearMessage) message("");
  }
  $("#login").addEventListener("submit", (event) => {
    event.preventDefault();
    token = $("#token").value;
    $("#token").value = "";
    page = 1;
    load();
  });
  $("#logout").addEventListener("click", () => logout());
  for (const selector of ["#query", "#status-filter", "#kind-filter"])
    $(selector).addEventListener("input", draw);
  $("#refresh").addEventListener("click", load);
  $("#prev").addEventListener("click", () => {
    page--;
    load();
  });
  $("#next").addEventListener("click", () => {
    page++;
    load();
  });
}
