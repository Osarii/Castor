import { describe, it, expect } from "vitest";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

function listarTestJsx(dir, baseDir = dir) {
  const archivos = [];
  for (const item of readdirSync(dir)) {
    if (item === "helpers" || item === "node_modules") continue;
    const ruta = join(dir, item);
    const stat = statSync(ruta);
    if (stat.isDirectory()) {
      archivos.push(...listarTestJsx(ruta, baseDir));
    } else if (item.endsWith(".test.jsx")) {
      archivos.push({ ruta, rel: relative(baseDir, ruta) });
    }
  }
  return archivos;
}

describe("Convenciones de pruebas frontend", () => {
  it("las pruebas de componentes (*.test.jsx) importan solo de vitest y @testing-library/react, nunca node:test o node:assert", () => {
    const testsDir = dirname(fileURLToPath(import.meta.url));
    const archivos = listarTestJsx(testsDir);
    expect(archivos.length).toBeGreaterThan(0);

    const prohibidos = [
      /\bfrom\s+['"]node:test['"]/,
      /\bimport\s+['"]node:test['"]/,
      /\brequire\([\x27"]node:test[\x27"]\)/,
      /\bfrom\s+['"]node:assert(?:\/strict)?['"]/,
      /\bimport\s+['"]node:assert(?:\/strict)?['"]/,
      /\brequire\([\x27"]node:assert(?:\/strict)?[\x27"]\)/,
    ];

    const violaciones = [];
    for (const { ruta, rel } of archivos) {
      const contenido = readFileSync(ruta, "utf8");
      for (const patron of prohibidos) {
        if (patron.test(contenido)) {
          violaciones.push(
            `El archivo frontend/tests/${rel} importa módulos de Node.js (${patron}). ` +
            `Vitest no puede empaquetar node:test ni node:assert en el navegador/JSDOM. ` +
            `Usa vitest (con expect y describe) y @testing-library/react en su lugar.`
          );
        }
      }
    }

    expect(violaciones, violaciones.join("\n\n")).toEqual([]);
  });
});
