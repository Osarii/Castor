<script>
  import { onMount } from "svelte";
  import {
    api,
    download,
    statuses,
    kinds,
    roles,
    actions,
    parseReceipt,
  } from "./api.js";
  let page = $state(
    location.pathname === "/admin"
      ? "admin"
      : location.pathname === "/seguimiento"
        ? "track"
        : "report",
  );
  let error = $state(""),
    notice = $state(""),
    busy = $state(false),
    user = $state(null);
  let report = $state({
    kind: "bug",
    title: "",
    description: "",
    steps: "",
    expected: "",
    version: "",
    platform: "",
    name: "",
    email: "",
    consent: false,
  });
  let files = $state([]),
    reviewed = $state(false),
    receipt = $state(null);
  let trackId = $state(""),
    trackToken = $state(""),
    tracking = $state(null),
    watching = $state(false),
    alerts = $state(false);
  let login = $state({ name: "", password: "" });
  let items = $state([]),
    total = $state(0),
    current = $state(1),
    q = $state(""),
    status = $state(""),
    kind = $state(""),
    priority = $state("");
  let selected = $state(null),
    tab = $state("reports"),
    users = $state([]),
    audit = $state([]),
    newUser = $state({ name: "", password: "", role: "agent" });
  let objective = $state(""),
    criteria = $state(""),
    mission = $state(null);
  let savedSelection = $state("");
  let trackGeneration = 0;
  let polling = false;
  let detailPanel = $state();
  const selectionKey = (item) =>
    JSON.stringify(item ? [item.status, item.priority, item.notes] : []);
  const dirty = $derived(selected && selectionKey(selected) !== savedSelection);
  async function run(fn) {
    if (busy) return;
    busy = true;
    error = "";
    notice = "";
    try {
      await fn();
    } catch (e) {
      error = e.message;
      if (e.status === 401 && user) {
        user = null;
        items = [];
        users = [];
        audit = [];
        error = "Tu sesión terminó. Inicia sesión para continuar.";
      }
    } finally {
      busy = false;
    }
  }
  async function importReceipt(event) {
    const file = event.target.files?.[0];
    if (!file) return;
    await run(async () => {
      if (file.size > 4096) throw Error("El comprobante es demasiado grande.");
      const data = parseReceipt(await file.text());
      trackGeneration++;
      watching = false;
      tracking = null;
      trackId = data.id;
      trackToken = data.token;
      notice = "Comprobante cargado. Consulta el estado cuando quieras.";
    });
    event.target.value = "";
  }
  function clearTracking() {
    trackGeneration++;
    tracking = null;
    watching = false;
    trackId = "";
    trackToken = "";
  }
  function allowDiscard() {
    return (
      !dirty ||
      window.confirm(
        "Hay cambios sin guardar en el reporte. ¿Quieres descartarlos?",
      )
    );
  }
  function resetFilters() {
    q = "";
    status = "";
    kind = "";
    priority = "";
    current = 1;
    run(load);
  }

  async function load() {
    const data = await api(
      "admin/reports?" +
        new URLSearchParams({ page: current, q, status, kind, priority }),
    );
    items = data.items;
    total = data.total;
  }
  async function addFiles(event) {
    await run(async () => {
      const chosen = [...event.target.files];
      if (
        chosen.length > 3 ||
        chosen.reduce((n, f) => n + f.size, 0) > 3 * 1024 * 1024
      )
        throw Error("Selecciona hasta tres archivos, 3 MiB en total.");
      const next = [];
      for (const file of chosen) {
        const mime = /\.(txt|log)$/i.test(file.name) ? "text/plain" : file.type;
        if (
          !["image/png", "image/jpeg", "image/webp", "text/plain"].includes(
            mime,
          )
        )
          throw Error("Solo PNG, JPEG, WebP y registros de texto.");
        const data = await new Promise((resolve, reject) => {
          const r = new FileReader();
          r.onload = () => resolve(r.result.split(",")[1]);
          r.onerror = () => reject(Error("No se pudo leer el archivo"));
          r.readAsDataURL(file);
        });
        next.push({ id: crypto.randomUUID(), name: file.name, mime, data });
      }
      files = next;
      reviewed = false;
    });
  }
  function submit(event) {
    event.preventDefault();
    run(async () => {
      receipt = await api("reports", "POST", {
        ...report,
        attachments: files,
        reviewed,
      });
      files = [];
      report = {
        kind: "bug",
        title: "",
        description: "",
        steps: "",
        expected: "",
        version: "",
        platform: "",
        name: "",
        email: "",
        consent: false,
      };
    });
  }
  function signIn(event) {
    event.preventDefault();
    run(async () => {
      user = (await api("login", "POST", login)).user;
      login.password = "";
      await load();
    });
  }
  async function checkTrack() {
    const generation = trackGeneration;
    const next = await api("track", "POST", { id: trackId, token: trackToken });
    if (generation !== trackGeneration) return;
    if (tracking && next.status !== tracking.status) {
      notice = "Tu reporte cambió a " + statuses[next.status];
      if (
        alerts &&
        "Notification" in window &&
        Notification.permission === "granted"
      )
        new Notification("Actualización de Castor", { body: notice });
    }
    tracking = next;
  }
  function track(event) {
    event.preventDefault();
    run(async () => {
      trackGeneration++;
      watching = false;
      tracking = null;
      await checkTrack();
      watching = true;
    });
  }
  async function enableAlerts() {
    if (!("Notification" in window)) {
      notice =
        "Este navegador no admite notificaciones. Los cambios aparecerán aquí.";
      return;
    }
    alerts = (await Notification.requestPermission()) === "granted";
    notice = alerts
      ? "Avisos activados mientras esta página permanezca abierta."
      : "Los cambios se mostrarán en esta página.";
  }
  function openItem(item) {
    if (busy || !allowDiscard()) return;
    selected = structuredClone($state.snapshot(item));
    savedSelection = selectionKey(selected);
    objective =
      item.mission?.objective ||
      `Resolver: ${item.title}\n\n${item.description}\n\nPasos: ${item.steps}`;
    criteria =
      item.mission?.criteria ||
      item.expected ||
      "Reproducir el error, añadir una prueba y verificar la corrección.";
    mission = item.mission || null;
    detailPanel?.focus();
  }
  async function saveItem(event) {
    event.preventDefault();
    run(async () => {
      selected = (
        await api("admin/reports/" + selected.id, "PATCH", {
          status: selected.status,
          priority: selected.priority,
          notes: selected.notes,
        })
      ).item;
      savedSelection = selectionKey(selected);
      await load();
      notice = "Seguimiento guardado.";
    });
  }
  async function getFile(file) {
    run(async () => {
      const f = await api(
        "admin/reports/" + selected.id + "/attachments/" + file.id,
      );
      const bytes = Uint8Array.from(atob(f.data), (c) => c.charCodeAt(0));
      const url = URL.createObjectURL(
        new Blob([bytes], { type: "application/octet-stream" }),
      );
      const a = document.createElement("a");
      a.href = url;
      a.download = f.name;
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
    });
  }
  async function changeTab(value) {
    if (busy || !allowDiscard()) return;
    selected = null;
    tab = value;
    await run(async () => {
      if (value === "users") users = (await api("admin/users")).items;
      else if (value === "audit") {
        audit = (await api("admin/audit")).items;
        users = (await api("admin/users")).items;
      } else await load();
    });
  }
  onMount(() => {
    if (page === "admin")
      run(async () => {
        try {
          user = await api("me");
        } catch (e) {
          if (e.status === 401) return;
          throw e;
        }
        await load();
      });
    const timer = setInterval(() => {
      if (watching && !busy && !polling) {
        polling = true;
        checkTrack()
          .catch((e) => {
            error = e.message;
            watching = false;
          })
          .finally(() => (polling = false));
      }
    }, 15000);
    const beforeLeave = (e) => {
      if (dirty) {
        e.preventDefault();
        e.returnValue = "";
      }
    };
    window.addEventListener("beforeunload", beforeLeave);
    return () => {
      clearInterval(timer);
      window.removeEventListener("beforeunload", beforeLeave);
      trackGeneration++;
    };
  });
</script>

<svelte:head>
  <title
    >Castor · {page === "admin"
      ? "Equipo"
      : page === "track"
        ? "Seguimiento"
        : "Escucha"}</title
  >
</svelte:head>
<a class="skip-link" href="#main">Saltar al contenido</a>
<header>
  <a class="brand" href="/">castor<span> / escucha</span></a>
  <nav aria-label="Principal">
    <a href="/" aria-current={page === "report" ? "page" : undefined}>
      Enviar reporte
    </a><a
      href="/seguimiento"
      aria-current={page === "track" ? "page" : undefined}
    >
      Seguimiento
    </a><a href="/admin" aria-current={page === "admin" ? "page" : undefined}>
      Equipo
    </a>
  </nav>
</header>
<main id="main" aria-busy={busy}>
  {#if busy}<div class="progress" role="status">Procesando…</div>{/if}
  {#if error}<p class="alert" role="alert">{error}</p>{/if}
  {#if notice}<p class="notice" role="status">{notice}</p>{/if}
  {#if page === "report"}
    <div class="portal">
      <aside>
        <p class="eyebrow">MEJOREMOS CASTOR</p>
        <h1>Tu experiencia nos ayuda a construir.</h1>
        <p>
          Cuéntanos qué falló o qué harías diferente. Recibirás una referencia
          privada para seguir el progreso.
        </p>
        <p class="muted">
          No incluyas contraseñas, claves API ni información confidencial.
          Revisa las capturas y los registros antes de enviarlos.
        </p>
      </aside>
      <section class="panel" aria-label="Enviar comentario">
        {#if receipt}<h2>Recibimos tu reporte</h2>
          <p>
            Guarda esta referencia y su clave privada. La clave no se podrá
            recuperar; el equipo puede reemplazarla si la pierdes.
          </p>
          <dl>
            <dt>Referencia</dt>
            <dd class="code">{receipt.id}</dd>
            <dt>Clave privada</dt>
            <dd class="code">{receipt.tracking_token}</dd>
          </dl>
          <button onclick={() => download("castor-seguimiento.json", receipt)}>
            Guardar comprobante
          </button><button
            class="secondary"
            onclick={() => {
              trackId = receipt.id;
              trackToken = receipt.tracking_token;
              page = "track";
              receipt = null;
            }}
          >
            Consultar seguimiento
          </button><button class="secondary" onclick={() => (receipt = null)}>
            Enviar otro reporte
          </button>
        {:else}<form onsubmit={submit}>
            <label>
              Qué quieres compartir<select bind:value={report.kind}>
                {#each Object.entries(kinds) as [key, label]}<option
                    value={key}
                  >
                    {label}
                  </option>{/each}
              </select>
            </label>
            <label>
              Título<input
                bind:value={report.title}
                required
                maxlength="160"
                placeholder="Describe el problema en una frase"
              />
            </label>
            <label>
              Descripción<textarea
                bind:value={report.description}
                required
                maxlength="5000"
                rows="5"></textarea>
            </label>
            {#if report.kind === "bug"}<label>
                Pasos para reproducir<textarea
                  bind:value={report.steps}
                  maxlength="3000"
                  rows="3"></textarea>
              </label><label>
                Resultado esperado<textarea
                  bind:value={report.expected}
                  maxlength="2000"
                  rows="2"></textarea>
              </label>{/if}
            <div class="row">
              <label>
                Versión de Castor<input
                  bind:value={report.version}
                  maxlength="80"
                />
              </label><label>
                Sistema operativo<input
                  bind:value={report.platform}
                  maxlength="120"
                />
              </label>
            </div>
            <label>
              Capturas o registros (opcional)<input
                type="file"
                multiple
                accept="image/png,image/jpeg,image/webp,.txt,.log"
                onchange={addFiles}
                disabled={busy}
              />
            </label><small>Tres archivos como máximo. 3 MiB en total.</small>
            {#each files as f}<article class="attachment">
                <strong>{f.name}</strong>{#if f.mime.startsWith("image/")}<img
                    src={"data:" + f.mime + ";base64," + f.data}
                    alt={"Vista previa de " + f.name}
                  />{:else}<pre>{new TextDecoder().decode(
                      Uint8Array.from(atob(f.data), (c) => c.charCodeAt(0)),
                    )}</pre>{/if}<button
                  type="button"
                  class="secondary"
                  onclick={() => {
                    files = files.filter((x) => x.id !== f.id);
                    reviewed = false;
                  }}
                >
                  Quitar archivo
                </button>
              </article>{/each}
            {#if files.length}<label class="check">
                <input type="checkbox" bind:checked={reviewed} required />Revisé
                estos archivos y eliminé los datos sensibles.
              </label>{/if}
            <details>
              <summary>Datos de contacto (opcional)</summary><label>
                Nombre<input bind:value={report.name} maxlength="120" />
              </label><label>
                Correo<input
                  type="email"
                  bind:value={report.email}
                  maxlength="254"
                />
              </label><label class="check">
                <input
                  type="checkbox"
                  bind:checked={report.consent}
                  required={!!report.email}
                />Autorizo el uso de mi correo para dar seguimiento.
              </label><small>
                El equipo podrá contactarte manualmente. El seguimiento privado
                no necesita correo.
              </small>
            </details>
            <button disabled={busy || (files.length > 0 && !reviewed)}>
              {busy ? "Enviando…" : "Enviar reporte"}
            </button>
          </form>{/if}
      </section>
    </div>
  {:else if page === "track"}
    <section class="narrow">
      <p class="eyebrow">SEGUIMIENTO PRIVADO</p>
      <h1>Así va tu reporte.</h1>
      <div class="receipt-import">
        <label>
          Usar un comprobante guardado<input
            type="file"
            accept=".json,application/json"
            onchange={importReceipt}
            disabled={busy}
          />
        </label><small>
          Se lee en tu navegador. La clave no se guarda en este dispositivo.
        </small>
      </div>
      <form class="panel" onsubmit={track}>
        <label>
          Referencia<input bind:value={trackId} required maxlength="36" />
        </label><label>
          Clave privada<input
            type="password"
            bind:value={trackToken}
            required
            maxlength="64"
            autocomplete="off"
          />
        </label><button disabled={busy}>Consultar estado</button>
      </form>
      {#if tracking}<article class="panel" aria-live="polite">
          <span class="badge">{statuses[tracking.status]}</span>
          <h2>{tracking.title}</h2>
          <ol>
            {#each tracking.history as event}<li>
                {statuses[event.status]} ·
                <time datetime={event.at}>
                  {new Date(event.at).toLocaleString("es")}
                </time>
              </li>{/each}
          </ol>
          <p class="muted">
            Se actualiza cada 15 segundos mientras esta página permanezca
            abierta.
          </p>
          <button class="secondary" onclick={enableAlerts}>
            Activar avisos del navegador
          </button><button class="secondary" onclick={clearTracking}>
            Cerrar consulta
          </button>
        </article>{/if}
    </section>
  {:else if !user}
    <section class="narrow">
      <p class="eyebrow">ACCESO DEL EQUIPO</p>
      <h1>Gestionar comentarios.</h1>
      <form class="panel" onsubmit={signIn}>
        <label>
          Usuario<input
            bind:value={login.name}
            required
            autocomplete="username"
            maxlength="80"
          />
        </label><label>
          Contraseña<input
            bind:value={login.password}
            type="password"
            required
            autocomplete="current-password"
            maxlength="128"
          />
        </label><button disabled={busy}>Entrar</button>
      </form>
    </section>
  {:else}
    <div class="heading">
      <div>
        <p class="eyebrow">BANDEJA DEL EQUIPO</p>
        <h1>Escuchar. Entender. Resolver.</h1>
        <p>
          {user.name} · {user.role === "admin"
            ? "Administrador"
            : user.role === "agent"
              ? "Gestión de reportes"
              : "Solo consulta"}
        </p>
      </div>
      <button
        class="secondary"
        onclick={() => {
          if (!allowDiscard()) return;
          run(async () => {
            await api("logout", "POST", {});
            user = null;
            items = [];
            selected = null;
            users = [];
            audit = [];
          });
        }}
      >
        Cerrar sesión
      </button>
    </div>
    <nav class="tabs" aria-label="Gestión">
      <button
        class:active={tab === "reports"}
        onclick={() => changeTab("reports")}
      >
        Reportes
      </button>{#if user.role === "admin"}<button
          class:active={tab === "users"}
          onclick={() => changeTab("users")}
        >
          Equipo
        </button><button
          class:active={tab === "audit"}
          onclick={() => changeTab("audit")}
        >
          Auditoría
        </button>{/if}
    </nav>
    {#if tab === "users"}
      <section class="panel">
        <h2>Cuentas del equipo</h2>
        <form
          onsubmit={(e) => {
            e.preventDefault();
            run(async () => {
              await api("admin/users", "POST", newUser);
              newUser = { name: "", password: "", role: "agent" };
              users = (await api("admin/users")).items;
              notice = "Cuenta creada.";
            });
          }}
        >
          <div class="row">
            <label>
              Usuario nuevo<input
                bind:value={newUser.name}
                required
                maxlength="80"
              />
            </label><label>
              Contraseña inicial<input
                type="password"
                bind:value={newUser.password}
                required
                minlength="12"
                maxlength="128"
                autocomplete="new-password"
              />
            </label><label>
              Rol<select bind:value={newUser.role}>
                <option value="agent">Gestión</option><option value="viewer">
                  Solo consulta
                </option><option value="admin">Administrador</option>
              </select>
            </label>
          </div>
          <button disabled={busy}>Crear cuenta</button>
        </form>
        <ul class="account-list">
          {#each users as u}<li>
              <strong>{u.name}</strong> · {roles[u.role] || u.role} · {u.active
                ? "Activa"
                : "Desactivada"}{#if u.id !== user.id}<select
                  aria-label={"Rol de " + u.name}
                  value={u.role}
                  onchange={(e) =>
                    run(async () => {
                      await api("admin/users/" + u.id, "PATCH", {
                        role: e.target.value,
                      });
                      users = (await api("admin/users")).items;
                    })}
                >
                  <option value="agent">Gestión</option><option value="viewer">
                    Solo consulta
                  </option><option value="admin">Administrador</option>
                </select><button
                  class="secondary"
                  disabled={busy}
                  onclick={() =>
                    run(async () => {
                      await api("admin/users/" + u.id, "PATCH", {
                        active: !u.active,
                      });
                      users = (await api("admin/users")).items;
                    })}
                >
                  {u.active ? "Desactivar" : "Reactivar"}
                </button>
                <form
                  onsubmit={(e) => {
                    e.preventDefault();
                    const password = new FormData(e.currentTarget).get(
                      "password",
                    );
                    run(async () => {
                      await api("admin/users/" + u.id, "PATCH", { password });
                      notice =
                        "Contraseña restablecida. Las sesiones anteriores se cerraron.";
                    });
                    e.currentTarget.reset();
                  }}
                >
                  <label>
                    Nueva contraseña para {u.name}<input
                      name="password"
                      type="password"
                      required
                      minlength="12"
                      maxlength="128"
                      autocomplete="new-password"
                    />
                  </label><button disabled={busy}>
                    Restablecer contraseña
                  </button>
                </form>{/if}
            </li>{/each}
        </ul>
      </section>
    {:else if tab === "audit"}<section class="panel">
        <h2>Últimas 200 acciones</h2>
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>Fecha</th><th>Cuenta</th><th>Acción</th><th>Referencia</th>
              </tr>
            </thead><tbody>
              {#each audit as event}<tr>
                  <td>{new Date(event.at).toLocaleString("es")}</td><td>
                    {event.actor === "public"
                      ? "Portal público"
                      : users.find((u) => u.id === event.actor)?.name ||
                        event.actor}
                  </td><td>{actions[event.action] || event.action}</td><td>
                    {event.target}
                  </td>
                </tr>{/each}
            </tbody>
          </table>
        </div>
      </section>
    {:else}
      <form
        class="filters"
        onsubmit={(e) => {
          e.preventDefault();
          current = 1;
          run(load);
        }}
      >
        <label>
          Buscar en todos los reportes<input
            bind:value={q}
            maxlength="200"
            placeholder="Título, descripción o referencia"
          />
        </label><label>
          Estado<select bind:value={status}>
            <option value="">
              Todos
            </option>{#each Object.entries(statuses) as [k, v]}<option
                value={k}
              >
                {v}
              </option>{/each}
          </select>
        </label><label>
          Tipo<select bind:value={kind}>
            <option value="">
              Todos
            </option>{#each Object.entries(kinds) as [k, v]}<option value={k}>
                {v}
              </option>{/each}
          </select>
        </label><label>
          Prioridad<select bind:value={priority}>
            <option value="">Todas</option><option>baja</option><option>
              media
            </option><option>alta</option>
          </select>
        </label><button disabled={busy}>Buscar</button><button
          type="button"
          class="secondary"
          disabled={busy || !(q || status || kind || priority)}
          onclick={resetFilters}
        >
          Limpiar filtros
        </button>
      </form>
      <p role="status">
        {total} reportes · Página {current} de {Math.max(
          1,
          Math.ceil(total / 50),
        )}
      </p>
      <div class="inbox">
        <section class="panel list" aria-label="Resultados">
          {#each items as item}<button
              class="report-item"
              class:chosen={selected?.id === item.id}
              aria-pressed={selected?.id === item.id}
              disabled={busy}
              onclick={() => openItem(item)}
            >
              <span class="badge">{statuses[item.status]}</span><strong>
                {item.title}
              </strong><small>
                {kinds[item.kind]} · {item.priority} · {new Date(
                  item.created_at,
                ).toLocaleDateString("es")}
              </small>
            </button>{:else}<div class="empty">
              <h2>
                {q || status || kind || priority
                  ? "Sin coincidencias"
                  : "Todo al día"}
              </h2>
              <p>
                {q || status || kind || priority
                  ? "Prueba con otra búsqueda o elimina los filtros."
                  : "Los nuevos comentarios aparecerán aquí cuando alguien envíe un reporte."}
              </p>
            </div>{/each}
          <div class="row">
            <button
              class="secondary"
              disabled={current === 1 || busy}
              onclick={() => {
                current--;
                run(load);
              }}
            >
              Anterior
            </button><button
              class="secondary"
              disabled={current * 50 >= total || busy}
              onclick={() => {
                current++;
                run(load);
              }}
            >
              Siguiente
            </button>
          </div>
        </section>
        <section
          class="panel detail"
          aria-label="Detalle del reporte"
          tabindex="-1"
          bind:this={detailPanel}
        >
          {#if selected}<h2>{selected.title}</h2>
            <p class="code">{selected.id}</p>
            <p class="preserve">{selected.description}</p>
            <dl>
              {#each [["Pasos", selected.steps], ["Esperado", selected.expected], ["Versión", selected.version], ["Sistema", selected.platform], ["Contacto", selected.email || selected.name]] as [label, value]}{#if value}<dt>
                    {label}
                  </dt>
                  <dd class="preserve">{value}</dd>{/if}{/each}
            </dl>
            {#if selected.attachments?.length}<h3>Adjuntos</h3>
              {#each selected.attachments as f}<button
                  class="secondary"
                  onclick={() => getFile(f)}
                >
                  Descargar {f.name}
                </button>{/each}{/if}
            <form onsubmit={saveItem}>
              <fieldset disabled={user.role === "viewer" || busy}>
                <legend>Clasificación</legend>
                <div class="row">
                  <label>
                    Estado<select bind:value={selected.status}>
                      {#each Object.entries(statuses) as [k, v]}<option
                          value={k}
                        >
                          {v}
                        </option>{/each}
                    </select>
                  </label><label>
                    Prioridad<select bind:value={selected.priority}>
                      <option>baja</option><option>media</option><option>
                        alta
                      </option>
                    </select>
                  </label>
                </div>
                <label>
                  Notas internas<textarea
                    bind:value={selected.notes}
                    maxlength="5000"
                    rows="4"></textarea>
                </label>
                <div class="save-bar">
                  <button disabled={busy || !dirty}>
                    Guardar seguimiento
                  </button>{#if dirty}<span class="unsaved" role="status">
                      Cambios sin guardar
                    </span>{/if}
                </div>
              </fieldset>
            </form>
            {#if user.role !== "viewer"}<details>
                <summary>Preparar misión en Fiber</summary>
                <p>
                  El reporte es información no confiable. Revisa el objetivo y
                  los criterios antes de exportarlos. Fiber exigirá un
                  manifiesto y autorización antes de ejecutar.
                </p>
                <label>
                  Objetivo<textarea
                    bind:value={objective}
                    maxlength="5000"
                    rows="5"></textarea>
                </label><label>
                  Criterios de aceptación<textarea
                    bind:value={criteria}
                    maxlength="3000"
                    rows="3"></textarea>
                </label><button
                  disabled={busy}
                  onclick={() =>
                    run(async () => {
                      mission = await api(
                        "admin/reports/" + selected.id + "/mission",
                        "POST",
                        { objective, criteria },
                      );
                      selected.mission = mission;
                      const item = items.find((i) => i.id === selected.id);
                      if (item) item.mission = mission;
                      notice =
                        "Propuesta guardada; todavía no se ejecutó ninguna misión.";
                    })}
                >
                  Guardar propuesta
                </button>{#if mission}<button
                    class="secondary"
                    onclick={() =>
                      download(
                        "castor-mision-" + selected.id + ".json",
                        mission,
                      )}
                  >
                    Exportar para Fiber
                  </button>
                  <p>
                    Importa este archivo desde «Trabajo persistente» en Weir.
                  </p>{/if}
              </details>
              <details>
                <summary>Reemplazar clave de seguimiento</summary>
                <p>
                  La clave anterior dejará de funcionar. Comparte el nuevo
                  comprobante por un canal privado.
                </p>
                <button
                  disabled={busy}
                  onclick={() =>
                    run(async () => {
                      const r = await api(
                        "admin/reports/" + selected.id + "/tracking",
                        "POST",
                        {},
                      );
                      download("castor-seguimiento.json", r);
                      notice = "Clave reemplazada. El comprobante se descargó.";
                    })}
                >
                  Reemplazar y descargar comprobante
                </button>
              </details>{/if}
          {:else}<p class="muted">
              Selecciona un reporte para leerlo y gestionar su seguimiento.
            </p>{/if}
        </section>
      </div>
    {/if}
  {/if}
</main>
<footer>Castor · Escucha <span>Un espacio para mejorar juntos.</span></footer>
