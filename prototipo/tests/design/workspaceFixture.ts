import type { Page, Browser } from "@playwright/test";

export async function prepareWorkspace(page: Page, browser: Browser) {
  const fixture = await browser.newPage({
    viewport: { width: 1000, height: 700 },
  });
  await fixture.setContent(
    "<style>body{font-family:Arial;background:#faf9f6;padding:70px}h1{font-size:48px;color:#263f35}button{padding:16px;background:#263f35;color:white;border:0;border-radius:8px}</style><small>ESTUDIO ROBLE / PROYECTOS</small><h1>Ideas que toman forma.</h1><p>Un espacio para construir algo propio.</p><button>Explorar proyectos</button>",
  );
  const png = (await fixture.screenshot()).toString("base64");
  await fixture.close();
  await page.addInitScript(
    ({ png }) => {
      let session = 0;
      let previous: any = null;
      const notes: any[] = [];
      const privacy = {
        engine: "Brave adblock-rust",
        enabled: true,
        checked: 0,
        adblock_blocked: 0,
        policy_blocked: 0,
        allowed: 0,
        custom_rules: "",
        hosts: [],
      };
      const element = {
        node: 1,
        parent: null,
        tag: "button",
        selector: "#cta",
        attributes: { id: "cta" },
        text: "Explorar proyectos",
        html: '<button id="cta">Explorar proyectos</button>',
        rect: { x: 70, y: 240, width: 170, height: 50 },
        computed: {
          color: "rgb(255,255,255)",
          "font-size": "16px",
          padding: "16px",
        },
        inline: "",
      };
      const calls: unknown[] = [];
      (window as any).__calls = calls;
      (window as any).__TAURI_INTERNALS__ = {
        invoke: async (cmd: string, args: any) => {
          if (cmd !== "design_mode") return 1;
          calls.push(args);
          const snapshot = () =>
            (previous = {
              session_id: String(++session),
              url: "http://127.0.0.1:5173/",
              title: "Estudio Roble",
              width: 1000,
              height: 700,
              elements: [],
              paint: [],
              capabilities: ["cdp"],
              screenshot: png,
            });
          switch (args.action) {
            case "protection_status":
              return structuredClone(privacy);
            case "protection_enabled":
              if ((window as any).__failPrivacy) {
                (window as any).__failPrivacy = false;
                throw new Error("No se pudo actualizar la protección");
              }
              privacy.enabled = args.data.enabled;
              return structuredClone(privacy);
            case "protection_rules":
              privacy.custom_rules = args.data.rules;
              return structuredClone(privacy);
            case "protection_reset":
              privacy.checked =
                privacy.adblock_blocked =
                privacy.policy_blocked =
                privacy.allowed =
                  0;
              privacy.hosts = [];
              return structuredClone(privacy);
            case "open":
              return { ready: true, page: previous, reused: !!previous };
            case "files":
              return [{ path: "src/App.svelte", bytes: 100 }];
            case "annotations":
              return structuredClone(notes);
            case "inspect":
              return { element, styles: { computed: element.computed } };
            case "annotate": {
              const note = {
                id: "note-" + notes.length,
                project_id: "fixture",
                session_id: args.data.session_id,
                page_url: "http://127.0.0.1:5173/",
                element,
                comment: args.data.comment,
                status: "pending",
                created_at: 1,
                updated_at: 1,
              };
              notes.push(note);
              return note;
            }
            case "captures":
            case "operations":
              return [];
            case "tabs":
              return [
                {
                  id: "tab",
                  title: "Estudio Roble",
                  url: "http://127.0.0.1:5173/",
                  active: true,
                },
              ];
            case "navigate":
            case "input":
              return snapshot();
            case "poll":
              return null;
            default:
              return true;
          }
        },
      };
    },
    { png },
  );
  await page.goto("/tests/design/workspace.html");
}
