#!/usr/bin/env bun
/**
 * Script de medición de RTK (Fase 1 — prueba con salidas reales de Política CR).
 * Solo usa Bun (nada de Node).
 *
 * Reproduce los comandos representativos de Política CR (fase 2, corrida a6c0202b)
 * y los 5 casos de prueba del encargo (bun test completo, bun test con fallo forzado,
 * script propio >1 MB JSON, cargo test y git diff grande), midiendo bytes antes/después,
 * código de salida, preservación de señal, reescritura de hook y `rtk gain`.
 */

import { spawnSync } from "child_process";
import { existsSync, mkdirSync, rmSync, writeFileSync, readFileSync, statSync } from "fs";
import { join, resolve } from "path";

const RTK_OSS = process.env.RTK_OSS_BIN ?? "/tmp/rtk-eval/bin-oss/rtk";
const RTK_FULL = process.env.RTK_FULL_BIN ?? "/tmp/rtk-eval/bin-full/rtk";
const POLITICA_DIR = process.env.POLITICA_F2_DIR ?? "/tmp/rtk-eval/politica-cr-f2";
const PROTOTIPO_DIR = resolve(import.meta.dir, "../..");
const MUESTRAS_DIR = resolve(import.meta.dir, "muestras");
const DB_DIR = "/tmp/rtk-eval/bench-db";

if (!existsSync(RTK_OSS)) {
  console.error(`No se encontró rtk-oss en ${RTK_OSS}`);
  process.exit(1);
}
if (!existsSync(POLITICA_DIR)) {
  console.error(`No se encontró copia reconstruida de Política CR F2 en ${POLITICA_DIR}`);
  process.exit(1);
}

rmSync(DB_DIR, { recursive: true, force: true });
mkdirSync(DB_DIR, { recursive: true });
mkdirSync(MUESTRAS_DIR, { recursive: true });

const DB_OSS = join(DB_DIR, "history-oss.db");
const RECALL_OSS = join(DB_DIR, "recall-oss.db");
const DB_FULL = join(DB_DIR, "history-full.db");
const RECALL_FULL = join(DB_DIR, "recall-full.db");

// Entorno limpio equivalente al que recibe Codex en fiber-rs/src/isolation/macos.rs (.env_clear())
// Importante: no heredar CLAUDECODE ni AI_AGENT (Bun 1.4.5 oculta líneas (pass) si detecta esas variables).
const codexPathDir = "/opt/homebrew/Caskroom/codex/0.177.4/codex-path";
const baseEnv: Record<string, string> = {
  PATH: `${existsSync(codexPathDir) ? codexPathDir + ":" : ""}/opt/homebrew/opt/rustup/bin:${process.env.HOME}/.bun/bin:/opt/homebrew/bin:/usr/bin:/bin`,
  HOME: process.env.HOME ?? "/tmp",
  TMPDIR: process.env.TMPDIR ?? "/tmp",
  USER: process.env.USER ?? "user",
  LANG: "en_US.UTF-8",
  TERM: "dumb",
  NO_COLOR: "1",
  RTK_SUPPRESS_HOOK_WARNING: "1",
  RTK_TELEMETRY_DISABLED: "1",
};

const ossEnv = { ...baseEnv, RTK_DB_PATH: DB_OSS, RTK_RECALL_DB: RECALL_OSS };
const fullEnv = { ...baseEnv, RTK_DB_PATH: DB_FULL, RTK_RECALL_DB: RECALL_FULL };

interface BenchCase {
  id: string;
  grupo: "politica-cr" | "extra-encargo";
  etiqueta: string;
  origen: string;
  cwd: string;
  rawShell: string;
  /** Comando explícito para probar un filtro RTK cuando el hook NO reescribe (opcional) */
  rtkDirectArgs?: string[];
  saveSample?: string;
  /** Opcional: truncar solo la copia guardada en muestras/ si supera N bytes (la medición SIEMPRE es sobre salida completa) */
  sampleMaxBytes?: number;
  ptyRaw?: boolean;
}

// Crear prueba temporal de fallo forzado para bun test <archivo>
const forcedFailDir = "/tmp/rtk-eval/forced-fail";
mkdirSync(forcedFailDir, { recursive: true });
const forcedFailFile = join(forcedFailDir, "fallo-forzado.test.ts");
writeFileSync(
  forcedFailFile,
  `import { describe, expect, test } from "bun:test";
describe("verificación forzada", () => {
  for (let i = 1; i <= 25; i++) {
    test(\`caso exitoso #\${i}\`, () => { expect(i * 2).toBe(i * 2); });
  }
  test("fallo deliberado de validación electoral", () => {
    expect({ partidos: 25, completos: 14 }).toEqual({ partidos: 25, completos: 25 });
  });
});
`
);

// Script propio que imprime JSON > 1 MB (1.4 MB)
const bigJsonScript = "/tmp/rtk-eval/emitir-json-1mb.ts";
writeFileSync(
  bigJsonScript,
  `const items = Array.from({ length: 3500 }, (_, i) => ({
  id: \`partido-\${String(i + 1).padStart(4, "0")}\`,
  nombre: \`Agrupación Histórica de Prueba \${i + 1}\`,
  eleccion: 1926 + (i % 25) * 4,
  provincia: ["San José", "Alajuela", "Cartago", "Heredia", "Guanacaste", "Puntarenas", "Limón"][i % 7],
  votos: 1000 + i * 37,
  escanos: i % 12,
  fuentes: [{ id: \`tse-\${1926 + (i % 25) * 4}\`, localizador: \`Declaratoria oficial folio \${i + 10}\` }],
}));
console.log(JSON.stringify({ total: items.length, registros: items }, null, 2));
`
);

const cases: BenchCase[] = [
  // === 10 MUESTRAS REPRESENTATIVAS DE POLÍTICA CR (a6c0202b) ===
  {
    id: "M01",
    grupo: "politica-cr",
    etiqueta: "bun test (Política CR F2 completo, 483k expect)",
    origen: "a6c0202b L36/L83/L169",
    cwd: POLITICA_DIR,
    rawShell: "bun test",
    saveSample: "01-bun-test-completo.txt",
  },
  {
    id: "M02",
    grupo: "politica-cr",
    etiqueta: "bun test tests/cobertura-electoral.test.js (1 fallo real)",
    origen: "a6c0202b L151",
    cwd: POLITICA_DIR,
    rawShell: "bun test tests/cobertura-electoral.test.js",
    saveSample: "02-bun-test-cobertura-fallo.txt",
  },
  {
    id: "M03",
    grupo: "politica-cr",
    etiqueta: "cat docs/cobertura-electoral.md docs/verificacion-historica.md && wc -c datos/*.json && cat tests/cobertura-electoral.test.js",
    origen: "a6c0202b L73",
    cwd: POLITICA_DIR,
    rawShell: "cat docs/cobertura-electoral.md docs/verificacion-historica.md && wc -c datos/*.json && cat tests/cobertura-electoral.test.js",
    saveSample: "03-cat-docs-y-tests-encadenado.txt",
  },
  {
    id: "M04",
    grupo: "politica-cr",
    etiqueta: "cat docs/cobertura-electoral.md (archivo único >42 KB)",
    origen: "a6c0202b L32/L73",
    cwd: POLITICA_DIR,
    rawShell: "cat docs/cobertura-electoral.md",
    saveSample: "04-cat-cobertura-electoral.txt",
  },
  {
    id: "M05",
    grupo: "politica-cr",
    etiqueta: "rg -n 'principal|aceptación|elegible|...' tests/cobertura-electoral.test.js; sed -n '1,120p' tests/partidos.test.js; sed -n '1,100p' tests/figuras.test.js",
    origen: "a6c0202b L34",
    cwd: POLITICA_DIR,
    rawShell: "rg -n 'principal|aceptación|elegible|10 %|5 diputados|motivoPrincipal' tests/cobertura-electoral.test.js; sed -n '1,120p' tests/partidos.test.js; sed -n '1,100p' tests/figuras.test.js",
    saveSample: "05-rg-y-sed-encadenado.txt",
  },
  {
    id: "M06",
    grupo: "politica-cr",
    etiqueta: "bun -e (volcado JSON de 5 figuras históricas)",
    origen: "a6c0202b L98",
    cwd: POLITICA_DIR,
    rawShell: `bun -e 'const a=await Bun.file("datos/figuras.json").json();for(const f of a.filter(x=>["carmen-lyra","joaquin-garcia-monge","manuel-mora-valverde","teodoro-picado-michalski","rafael-angel-calderon-guardia"].includes(x.id)))console.log(JSON.stringify(f,null,2))'`,
    saveSample: "06-bun-e-figuras-json.txt",
  },
  {
    id: "M07",
    grupo: "politica-cr",
    etiqueta: "bun -e (volcado JSON de cronologías de partidos)",
    origen: "a6c0202b L149",
    cwd: POLITICA_DIR,
    rawShell: `bun -e 'const a=await Bun.file("datos/cronologias-partidos.json").json();console.log(JSON.stringify(a.slice(0,3),null,2))'`,
    saveSample: "07-bun-e-cronologias-json.txt",
  },
  {
    id: "M08",
    grupo: "politica-cr",
    etiqueta: "bun -e (volcado JSON de elecciones 1942/1948)",
    origen: "a6c0202b L176",
    cwd: POLITICA_DIR,
    rawShell: `bun -e 'const r=await Bun.file("datos/elecciones.json").json();console.log(JSON.stringify(r.filter(x=>x.fecha.startsWith("1942")||x.fecha.startsWith("1948")),null,2))'`,
    saveSample: "08-bun-e-elecciones-json.txt",
  },
  {
    id: "M09",
    grupo: "politica-cr",
    etiqueta: "bun -e (volcado JSON completo datos/censo-electoral.json, 1.39 MB)",
    origen: "Patrón F2 (1–1.7 MB JSON)",
    cwd: POLITICA_DIR,
    rawShell: `bun -e 'console.log(await Bun.file("datos/censo-electoral.json").text())'`,
    rtkDirectArgs: ["json", join(POLITICA_DIR, "datos/censo-electoral.json")],
    saveSample: "09-bun-e-censo-json-cabecera.txt",
    sampleMaxBytes: 40000,
  },
  {
    id: "M10",
    grupo: "politica-cr",
    etiqueta: "git diff (4 archivos de datos/docs/tests, 326 KB)",
    origen: "a6c0202b diffs F2",
    cwd: POLITICA_DIR,
    rawShell: "git diff datos/partidos.json datos/figuras.json docs/cobertura-electoral.md tests/cobertura-electoral.test.js",
    saveSample: "10-git-diff-datos-grande.txt",
    sampleMaxBytes: 40000,
  },

  // === 5 CASOS ADICIONALES EXIGIDOS EN TAREA 4 ===
  {
    id: "E01",
    grupo: "extra-encargo",
    etiqueta: "bun test completo (Castor prototipo/, 1241 pruebas, 12 fallos)",
    origen: "Tarea 4 — bun test completo",
    cwd: PROTOTIPO_DIR,
    rawShell: "bun test",
  },
  {
    id: "E02",
    grupo: "extra-encargo",
    etiqueta: "bun test <archivo> con fallo forzado (25 pass + 1 fail)",
    origen: "Tarea 4 — fallo forzado",
    cwd: forcedFailDir,
    rawShell: `bun test ${forcedFailFile}`,
  },
  {
    id: "E03",
    grupo: "extra-encargo",
    etiqueta: "Script propio JSON > 1 MB (bun emitir-json-1mb.ts, ~1.2 MB)",
    origen: "Tarea 4 — script JSON >1 MB",
    cwd: "/tmp/rtk-eval",
    rawShell: `bun ${bigJsonScript}`,
  },
  {
    id: "E04",
    grupo: "extra-encargo",
    etiqueta: "cargo test --lib (fiber-rs, 763 pruebas)",
    origen: "Tarea 4 — cargo test",
    cwd: join(PROTOTIPO_DIR, "fiber-rs"),
    rawShell: "cargo test --lib",
  },
  {
    id: "E05",
    grupo: "extra-encargo",
    etiqueta: "git diff grande completo de Política CR F2 (18 archivos, ~11.4 MB)",
    origen: "Tarea 4 — git diff grande",
    cwd: POLITICA_DIR,
    rawShell: "git diff",
  },
];

function sanitize(text: string): string {
  return text
    .replace(/\/private\/tmp\/rtk-eval\/politica-cr-f2/g, "<repo-politica-cr>")
    .replace(/\/tmp\/rtk-eval\/politica-cr-f2/g, "<repo-politica-cr>")
    .replace(/\/Users\/[^/\s"']+/g, "<HOME>");
}

function runShell(cmd: string, cwd: string, env: Record<string, string | undefined>, usePty = false) {
  let res;
  if (usePty) {
    // script -q /dev/null ejecuta en PTY como Codex (hace que bun test imprima líneas (pass))
    res = spawnSync("/usr/bin/script", ["-q", "/dev/null", "/bin/zsh", "-c", cmd], {
      cwd,
      env,
      encoding: "utf8",
      maxBuffer: 50 * 1024 * 1024,
    });
  } else {
    res = spawnSync("/bin/zsh", ["-c", cmd], {
      cwd,
      env,
      encoding: "utf8",
      maxBuffer: 50 * 1024 * 1024,
    });
  }
  // Combine stdout + stderr (as Codex aggregated_output does)
  const out = (res.stdout ?? "") + (res.stderr ?? "");
  return { rc: res.status ?? -1, out, bytes: Buffer.byteLength(out, "utf8") };
}

function runRtkBinary(binPath: string, rawShell: string, cwd: string, env: Record<string, string | undefined>) {
  // First ask rtk rewrite if hook would rewrite this command
  const rw = spawnSync(binPath, ["rewrite", "--", rawShell], { cwd, env, encoding: "utf8" });
  const rewritten = (rw.status === 0 || rw.status === 3) ? rw.stdout.trim() : null;
  if (!rewritten) {
    return { rewritten: null, rc: null, out: null, bytes: null };
  }
  // Replace leading `rtk ` occurrences with absolute binPath so we measure the exact binary (oss vs full)
  const runnable = rewritten.replace(/(^|&&\s*|;\s*|\|\|\s*)rtk\b/g, `$1${binPath}`);
  const res = runShell(runnable, cwd, env, false);
  return { rewritten, ...res };
}

const results: any[] = [];

for (const c of cases) {
  process.stderr.write(`Midiendo ${c.id}: ${c.etiqueta}...\n`);
  const rawPipe = runShell(c.rawShell, c.cwd, baseEnv, false);
  const rawPty = c.ptyRaw ? runShell(c.rawShell, c.cwd, baseEnv, true) : null;
  // Si hay versión PTY (como la que ve Codex), medir contra esa también
  const rawPrimary = rawPty && rawPty.bytes > rawPipe.bytes ? rawPty : rawPipe;

  if (c.saveSample) {
    const clean = sanitize(rawPrimary.out);
    let toWrite = clean;
    if (c.sampleMaxBytes && Buffer.byteLength(clean, "utf8") > c.sampleMaxBytes) {
      toWrite = clean.slice(0, c.sampleMaxBytes) +
        `\n\n[... muestra recortada en disco a ${c.sampleMaxBytes} bytes para no inflar git; tamaño real medido: ${rawPrimary.bytes} bytes ...]\n`;
    }
    const header = `# Muestra ${c.id} — ${c.etiqueta}\n# Origen: ${c.origen}\n# Comando: ${c.rawShell}\n# Bytes reales completos: ${rawPrimary.bytes} (exit=${rawPrimary.rc})\n---\n`;
    writeFileSync(join(MUESTRAS_DIR, c.saveSample), header + toWrite, "utf8");
  }

  const oss = runRtkBinary(RTK_OSS, c.rawShell, c.cwd, ossEnv);
  const full = existsSync(RTK_FULL) ? runRtkBinary(RTK_FULL, c.rawShell, c.cwd, fullEnv) : null;

  let directOss = null;
  if (c.rtkDirectArgs) {
    const r = spawnSync(RTK_OSS, c.rtkDirectArgs, { cwd: c.cwd, env: ossEnv, encoding: "utf8", maxBuffer: 50 * 1024 * 1024 });
    const out = (r.stdout ?? "") + (r.stderr ?? "");
    directOss = { args: `rtk ${c.rtkDirectArgs.join(" ")}`, rc: r.status ?? -1, bytes: Buffer.byteLength(out, "utf8"), preview: out.slice(0, 200) };
  }

  const afterBytes = oss.bytes ?? rawPrimary.bytes;
  const savedPct = rawPrimary.bytes > 0 ? ((1 - afterBytes / rawPrimary.bytes) * 100) : 0;

  results.push({
    id: c.id,
    grupo: c.grupo,
    etiqueta: c.etiqueta,
    origen: c.origen,
    rawPipeBytes: rawPipe.bytes,
    rawPtyBytes: rawPty?.bytes ?? null,
    rawBytes: rawPrimary.bytes,
    rawRc: rawPrimary.rc,
    rewrittenByHook: oss.rewritten !== null,
    rewrittenCmd: oss.rewritten,
    ossBytes: oss.bytes,
    ossRc: oss.rc,
    fullBytes: full?.bytes ?? null,
    fullRc: full?.rc ?? null,
    ossVsFullEqual: full ? oss.bytes === full.bytes : null,
    effectiveAfterBytes: afterBytes,
    savedPct: Number(savedPct.toFixed(1)),
    hasRecallHint: oss.out?.includes("rtk recall") ?? false,
    ossPreviewHead: oss.out ? sanitize(oss.out).slice(0, 260) : null,
    directOss,
  });
}

// Leer rtk gain --all --format json y salida humana
const gainJsonRaw = spawnSync(RTK_OSS, ["gain", "--all", "--format", "json"], { env: ossEnv, encoding: "utf8" });
const gainTextRaw = spawnSync(RTK_OSS, ["gain", "--history"], { env: ossEnv, encoding: "utf8" });

const report = {
  fecha: new Date().toISOString(),
  rtk_version: spawnSync(RTK_OSS, ["--version"], { encoding: "utf8" }).stdout.trim(),
  resultados: results,
  rtk_gain_json: (() => { try { return JSON.parse(gainJsonRaw.stdout); } catch { return gainJsonRaw.stdout; } })(),
  rtk_gain_history: gainTextRaw.stdout,
};

writeFileSync("/tmp/rtk-eval/bench-results.json", JSON.stringify(report, null, 2));

console.log("\n=== RESUMEN DE MEDICIÓN (rtk-oss v1.4.0) ===");
for (const r of results) {
  console.log(
    `${r.id} | hook=${r.rewrittenByHook ? "SI" : "NO"} | raw=${String(r.rawBytes).padStart(8)} B -> after=${String(r.effectiveAfterBytes).padStart(8)} B (${String(r.savedPct).padStart(5)}%) | rc=${r.rawRc}->${r.ossRc ?? r.rawRc} | oss==full:${r.ossVsFullEqual} | ${r.etiqueta.slice(0, 55)}`
  );
  if (r.directOss) {
    console.log(`     [directo ${r.directOss.args.slice(0, 45)}]: ${r.directOss.bytes} B (${((1 - r.directOss.bytes / r.rawBytes) * 100).toFixed(1)}%)`);
  }
}
console.log("\n=== rtk gain --history ===");
console.log(gainTextRaw.stdout);
