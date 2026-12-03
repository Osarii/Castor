/** Prepara las runas Svelte para ejecutar módulos `.svelte.ts` directamente con Bun. */
export function prepararRunasSvelteEnBun() {
  const global = globalThis as Record<string, unknown>;
  const state = Object.assign((valor: unknown) => valor, { snapshot: (valor: unknown) => valor });
  Object.defineProperty(global, '$state', { configurable: true, enumerable: true, writable: true, value: state });
  Object.defineProperty(global, '$derived', { configurable: true, enumerable: true, writable: true, value: undefined });
}
