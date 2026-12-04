<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { onDestroy } from "svelte";
  import type { Element } from "./service";
  import {
    visualGroups,
    changedStyles,
    visualInstruction,
    colorHex,
  } from "./visualStyles";
  let {
    element,
    disabled = false,
    onsave,
    onpending = () => {},
  }: {
    element: Element | null;
    disabled?: boolean;
    onsave: (instruction: string) => Promise<void>;
    onpending?: (pending: boolean) => void;
  } = $props();
  let draft = $state<Record<string, string>>({}),
    error = $state(""),
    saved = $state(false),
    saving = $state(false);
  let identity = "";
  $effect(() => {
    const current = element ? `${element.node}:${element.selector}` : "";
    if (current !== identity) {
      identity = current;
      draft = {};
      error = "";
      saved = false;
    }
  });
  const changes = $derived(changedStyles(element?.computed ?? {}, draft));
  $effect(() => {
    onpending(changes.length > 0);
  });
  onDestroy(() => onpending(false));
  function update(property: string, value: string) {
    draft = { ...draft, [property]: value };
    saved = false;
    error = "";
  }
  async function save() {
    if (!element || saving) return;
    saving = true;
    error = "";
    try {
      for (const [property, value] of changes) {
        if (!CSS.supports(property, value))
          throw new Error(`Valor no válido para ${property}: ${value}`);
      }
      await onsave(
        visualInstruction(element.selector, element.computed, draft),
      );
      draft = {};
      saved = true;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      saving = false;
    }
  }
  const options: Record<string, string[]> = {
    layout: ["block", "inline", "inline-block", "flex", "grid", "none"],
    direction: ["row", "column", "row-reverse", "column-reverse"],
    justify: [
      "flex-start",
      "center",
      "flex-end",
      "space-between",
      "space-around",
      "space-evenly",
    ],
    align: ["stretch", "flex-start", "center", "flex-end", "baseline"],
  };
</script>

<section class="visual-styles" aria-label="Estilos visuales">
  <header>
    <div>
      <span>MODO DISEÑO</span>
      <h2>Estilos visuales</h2>
    </div>
    {#if changes.length}<b>{changes.length} cambios</b>{/if}
  </header>
  {#if !element}<div class="visual-empty">
      <div aria-hidden="true">↖</div>
      <h3>Selecciona para diseñar</h3>
      <p>
        Pulsa «Seleccionar elemento» y elige algo de la página. Aquí aparecerán sus
        colores, tipografía y medidas.
      </p>
    </div>
  {:else}
    <div class="element-badge">
      <code>{element.selector}</code><small
        >{Math.round(element.rect.width)} × {Math.round(element.rect.height)} px</small
      >
    </div>
    <p class="visual-help">
      Edita los valores y guarda una anotación. Fiber aplicará los cambios al
      código cuando ejecutes la solicitud.
    </p>
    {#each visualGroups as group}<details use:plegable
        open={group.title === "Colores" || group.title === "Tipografía"}
      >
        <summary>{group.title}</summary>
        <div class="fields">
          {#each group.fields as [property, label, type]}
            {@const value = draft[property] ?? element.computed[property] ?? ""}
            <label
              class:changed={draft[property] !== undefined &&
                draft[property] !== element.computed[property]}
              ><span>{label}</span>
              <div class="field-input">
                {#if type === "color"}<div class="color-well">
                    <span style:background-color={value || "transparent"}
                    ></span><input
                      type="color"
                      aria-label={`Elegir color: ${label}`}
                      value={colorHex(value)}
                      disabled={disabled || saving}
                      oninput={(e) => update(property, e.currentTarget.value)}
                    />
                  </div>{/if}
                {#if options[type]}<select
                    aria-label={label}
                    {value}
                    disabled={disabled || saving}
                    onchange={(e) => update(property, e.currentTarget.value)}
                    ><option value="">Sin especificar</option
                    >{#if value && !options[type].includes(value)}<option
                        {value}>{value}</option
                      >{/if}{#each options[type] as option}<option
                        value={option}>{option}</option
                      >{/each}</select
                  >
                {:else}<input
                    aria-label={label}
                    {value}
                    placeholder={property === "padding"
                      ? "Ej. 12px 20px"
                      : property === "font-size"
                        ? "Ej. 16px"
                        : "No disponible"}
                    maxlength="200"
                    disabled={disabled || saving}
                    oninput={(e) => update(property, e.currentTarget.value)}
                  />{/if}
              </div>
            </label>
          {/each}
        </div>
      </details>{/each}
    {#if changes.length}<details use:plegable class="change-list">
        <summary>Revisar cambios ({changes.length})</summary
        >{#each changes as [property, value]}<div>
            <code>{property}</code><span>{value}</span>
          </div>{/each}
      </details>{/if}
    {#if error}<p transition:suave|global role="alert" class="visual-error">{error}</p>{/if}
    {#if saved}<p role="status" class="visual-saved">
        Anotación guardada. Pendiente de ejecutar con Fiber.
      </p>{/if}
    <div class="visual-actions">
      <button
        type="button"
        class="save-visual"
        disabled={disabled || saving || !changes.length}
        onclick={save}
        >{saving ? "Guardando…" : "Guardar instrucción de diseño"}</button
      ><button
        type="button"
        disabled={saving || !changes.length}
        onclick={() => {
          draft = {};
          error = "";
          saved = false;
        }}>Restablecer</button
      >
    </div>
  {/if}
</section>

<style>
  .visual-styles {
    font-size: 0.75rem;
    color: var(--txt);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin: 16px 0;
  }
  header span {
    font-size: 0.5625rem;
    letter-spacing: 0.13em;
    color: var(--txt2);
  }
  header h2 {
    font-size: 1rem;
    margin: 4px 0;
    font-weight: 600;
    letter-spacing: -0.02em;
  }
  header b {
    font-size: 0.625rem;
    background: var(--okf);
    color: var(--txt);
    padding: 4px 6px;
    border-radius: 5px;
  }
  .element-badge {
    padding: 10px;
    border: 1px solid var(--linea);
    border-radius: 8px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .element-badge code {
    overflow-wrap: anywhere;
    font-size: 0.6875rem;
  }
  small,
  .visual-help {
    color: var(--txt2);
    font-size: 0.6875rem;
    line-height: 1.6;
  }
  .visual-help {
    margin: 12px 0 18px;
  }
  details {
    border-top: 1px solid var(--linea);
    padding: 12px 0;
  }
  summary {
    cursor: pointer;
    font-size: 0.75rem;
    font-weight: 550;
  }
  .fields {
    display: grid;
    gap: 10px;
    padding-top: 14px;
  }
  label > span {
    display: block;
    color: var(--txt2);
    font-size: 0.6875rem;
    margin-bottom: 5px;
  }
  .field-input {
    display: flex;
    gap: 5px;
  }
  input,
  select,
  button {
    font: inherit;
    color: var(--txt);
    background: var(--bg);
    border: 1px solid var(--linea);
    border-radius: 6px;
    padding: 8px;
    min-width: 0;
    box-sizing: border-box;
  }
  input:not([type="color"]),
  select {
    width: 100%;
    flex: 1;
  }
  .color-well {
    position: relative;
    width: 34px;
    height: 34px;
    flex-shrink: 0;
    border: 1px solid var(--linea);
    border-radius: 6px;
    background: repeating-conic-gradient(var(--panel-2) 0% 25%, #fff 0% 50%) 50% / 8px
      8px;
    overflow: hidden;
  }
  .color-well span {
    position: absolute;
    inset: 3px;
    border-radius: 3px;
  }
  .color-well input[type="color"] {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    opacity: 0;
    cursor: pointer;
  }
  input[type="color"] {
    width: 34px;
    height: 34px;
    padding: 3px;
    flex-shrink: 0;
  }
  .changed input,
  .changed select {
    border-color: var(--pri-t);
  }
  .change-list > div {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-top: 9px;
    font-size: 0.6875rem;
    overflow-wrap: anywhere;
  }
  .visual-actions {
    position: sticky;
    bottom: 0;
    background: var(--panel);
    padding: 14px 0 4px;
    display: grid;
    gap: 7px;
  }
  .save-visual {
    background: var(--sel);
    border-color: var(--focus-line);
  }
  button {
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .visual-error {
    color: var(--txt);
    background: var(--rojof);
    padding: 10px;
    border-radius: 6px;
  }
  .visual-saved {
    color: var(--txt);
    background: var(--okf);
    padding: 10px;
    border-radius: 6px;
    line-height: 1.5;
  }
  .visual-empty {
    text-align: center;
    padding: 28px 8px;
    color: var(--txt2);
    line-height: 1.6;
  }
  .visual-empty > div {
    font-size: 1.75rem;
    color: var(--pri-t);
  }
  .visual-empty h3 {
    color: var(--txt);
    font-size: 0.875rem;
    margin: 10px 0;
  }
  .visual-empty p {
    font-size: 0.75rem;
  }
  input:focus-visible,
  select:focus-visible,
  button:focus-visible {
    outline: 2px solid var(--pri-t);
    outline-offset: 2px;
  }
</style>
