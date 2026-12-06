import { getContext, onMount, untrack } from "svelte";

export function previewVisibility(available: () => boolean, suspend: () => void, resume: () => void) {
  const visible = getContext<() => boolean>("quimera:seccion-visible") ?? (() => true);
  let documentVisible = $state(true);
  let hidden = false;
  let suspended = false;
  onMount(() => {
    const update = () => { documentVisible = !document.hidden; };
    update();
    document.addEventListener("visibilitychange", update);
    return () => document.removeEventListener("visibilitychange", update);
  });
  $effect(() => {
    const sectionVisible = visible();
    const shown = sectionVisible && documentVisible;
    if (!shown) {
      hidden = true;
      if (suspended) return;
      if (!sectionVisible) { suspended = true; untrack(suspend); return; }
      const timeout = setTimeout(() => { suspended = true; suspend(); }, 15 * 60_000);
      return () => clearTimeout(timeout);
    }
    if (hidden && available()) {
      hidden = false;
      suspended = false;
      untrack(resume);
    }
  });
}
