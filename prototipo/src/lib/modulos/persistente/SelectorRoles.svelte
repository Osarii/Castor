<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import SelectorCuentaCodex from './SelectorCuentaCodex.svelte';
  import SelectorCuentaAgente from './SelectorCuentaAgente.svelte';
  import {
    AGENTES,
    ESFUERZOS,
    ETIQUETA_ESFUERZO,
    MODELOS_SUGERIDOS,
    NOMBRE_AGENTE,
    auditorIndependiente,
    crearConfigRolesPorDefecto,
    validarNombreModelo,
    type Agente,
    type ConfigRolesMision,
    type Esfuerzo,
  } from '$lib/util/rolesAgentes';

  type ClaveRol = keyof ConfigRolesMision;

  const METADATOS_ROL: ReadonlyArray<{ clave: ClaveRol; titulo: string; ayuda: string }> = [
    { clave: 'supervisor', titulo: 'Supervisor', ayuda: 'Planifica y revisa el plan antes de escribir.' },
    { clave: 'implementador', titulo: 'Implementador', ayuda: 'Edita los archivos dentro del alcance.' },
    { clave: 'auditor', titulo: 'Auditor', ayuda: 'Verifica pruebas y cambios (siempre distinto al implementador).' },
  ];

  const VALOR_OTRO = '__otro__';

  let {
    roles = $bindable<ConfigRolesMision>(crearConfigRolesPorDefecto()),
    cuentaCodex = $bindable(''),
    cuentaClaude = $bindable(''),
    cuentaAgy = $bindable(''),
    deshabilitado = false,
    compacto = false,
  }: {
    roles?: ConfigRolesMision;
    cuentaCodex?: string;
    cuentaClaude?: string;
    cuentaAgy?: string;
    deshabilitado?: boolean;
    compacto?: boolean;
  } = $props();

  let modoPersonalizado = $state<Record<ClaveRol, boolean>>({
    supervisor: false,
    implementador: false,
    auditor: false,
  });

  function opcionesAgente(clave: ClaveRol): readonly Agente[] {
    if (clave === 'auditor') {
      return AGENTES.filter((a) => a !== roles.implementador.agente);
    }
    return AGENTES;
  }

  function esPreset(agente: Agente, modelo: string): boolean {
    return MODELOS_SUGERIDOS[agente].some((m) => m.valor === modelo);
  }

  function valorSelectModelo(clave: ClaveRol): string {
    const rol = roles[clave];
    if (modoPersonalizado[clave]) return VALOR_OTRO;
    if (!rol.modelo) return '';
    return esPreset(rol.agente, rol.modelo) ? rol.modelo : VALOR_OTRO;
  }

  function cambiarAgente(clave: ClaveRol, nuevo: Agente) {
    const anterior = roles[clave].agente;
    const modeloActual = roles[clave].modelo;
    const mantenerModelo = anterior === nuevo || (modoPersonalizado[clave] && !esPreset(anterior, modeloActual));
    const siguiente: ConfigRolesMision = {
      ...roles,
      [clave]: {
        ...roles[clave],
        agente: nuevo,
        modelo: mantenerModelo ? modeloActual : '',
      },
    };
    if (!mantenerModelo) {
      modoPersonalizado[clave] = false;
    }
    if (clave === 'implementador') {
      const aud = auditorIndependiente(nuevo, siguiente.auditor.agente);
      if (aud !== siguiente.auditor.agente) {
        siguiente.auditor = { ...siguiente.auditor, agente: aud, modelo: '' };
        modoPersonalizado.auditor = false;
      }
    }
    roles = siguiente;
  }

  function cambiarSelectModelo(clave: ClaveRol, valor: string) {
    if (valor === VALOR_OTRO) {
      modoPersonalizado[clave] = true;
      return;
    }
    modoPersonalizado[clave] = false;
    roles = {
      ...roles,
      [clave]: { ...roles[clave], modelo: valor },
    };
  }

  function cambiarModeloPersonalizado(clave: ClaveRol, valor: string) {
    roles = {
      ...roles,
      [clave]: { ...roles[clave], modelo: valor },
    };
  }

  function cambiarEsfuerzo(clave: ClaveRol, valor: string) {
    roles = {
      ...roles,
      [clave]: { ...roles[clave], esfuerzo: valor as Esfuerzo | '' },
    };
  }

  function errorModelo(clave: ClaveRol): string | null {
    const limpio = roles[clave].modelo.trim();
    if (!limpio) return null;
    if (!validarNombreModelo(limpio)) {
      return 'Usa letras, números o . _ : - (sin guion al inicio, máx. 64).';
    }
    return null;
  }
</script>

<div class="selector-roles" class:compacto role="group" aria-label="Configuración de agentes por rol">
  {#each METADATOS_ROL as meta (meta.clave)}
    {@const rol = roles[meta.clave]}
    {@const selModelo = valorSelectModelo(meta.clave)}
    {@const errMod = errorModelo(meta.clave)}
    <fieldset class="tarjeta-rol" disabled={deshabilitado}>
      <div class="rol-cab">
        <legend class="rol-titulo">{meta.titulo}</legend>
        {#if !compacto}
          <span class="rol-ayuda">{meta.ayuda}</span>
        {/if}
      </div>

      <div class="rol-controles">
        <label class="rol-campo">
          <span class="rol-lbl">Agente</span>
          <select
            aria-label={`Agente para ${meta.titulo.toLowerCase()}`}
            value={rol.agente}
            onchange={(e) => cambiarAgente(meta.clave, e.currentTarget.value as Agente)}
          >
            {#each opcionesAgente(meta.clave) as ag (ag)}
              <option value={ag}>{NOMBRE_AGENTE[ag]}</option>
            {/each}
          </select>
        </label>

        <label class="rol-campo">
          <span class="rol-lbl">Modelo</span>
          <select
            aria-label={`Modelo para ${meta.titulo.toLowerCase()}`}
            value={selModelo}
            onchange={(e) => cambiarSelectModelo(meta.clave, e.currentTarget.value)}
          >
            <option value="">Por defecto del agente</option>
            {#each MODELOS_SUGERIDOS[rol.agente] as opcion (opcion.valor)}
              <option value={opcion.valor}>{opcion.etiqueta}</option>
            {/each}
            <option value={VALOR_OTRO}>Otro modelo…</option>
          </select>
        </label>

        <label class="rol-campo">
          <span class="rol-lbl">Esfuerzo</span>
          <select
            aria-label={`Esfuerzo para ${meta.titulo.toLowerCase()}`}
            value={rol.esfuerzo}
            onchange={(e) => cambiarEsfuerzo(meta.clave, e.currentTarget.value)}
          >
            <option value="">Por defecto</option>
            {#each ESFUERZOS as esf (esf)}
              <option value={esf}>{ETIQUETA_ESFUERZO[esf]}</option>
            {/each}
          </select>
        </label>
      </div>

      {#if selModelo === VALOR_OTRO}
        <label class="rol-campo rol-modelo-custom">
          <span class="rol-lbl">Identificador exacto del modelo</span>
          <input
            type="text"
            class="mono"
            maxlength="64"
            autocomplete="off"
            placeholder="ej: claude-sonnet-4-6"
            value={rol.modelo}
            aria-invalid={Boolean(errMod)}
            oninput={(e) => cambiarModeloPersonalizado(meta.clave, e.currentTarget.value)}
          />
          {#if errMod}
            <span transition:suave|global class="rol-error" role="alert">{errMod}</span>
          {/if}
        </label>
      {/if}
    </fieldset>
  {/each}
  {#if Object.entries(roles).some(([rol, agente]) => agente.agente === 'codex' && rol !== 'auditor')}<SelectorCuentaCodex bind:cuentaCodex {deshabilitado} />{/if}
  {#if Object.entries(roles).some(([rol, agente]) => agente.agente === 'claude' && rol !== 'auditor')}<SelectorCuentaAgente proveedor="claude" bind:cuenta={cuentaClaude} {deshabilitado} />{/if}
  {#if Object.entries(roles).some(([rol, agente]) => agente.agente === 'antigravity' && rol !== 'auditor')}<SelectorCuentaAgente proveedor="agy" bind:cuenta={cuentaAgy} {deshabilitado} />{/if}
</div>

<style>
  .selector-roles {
    display: grid;
    gap: 12px;
  }

  .selector-roles.compacto {
    gap: 8px;
  }

  .tarjeta-rol {
    margin: 0;
    padding: 12px;
    border: 1px solid var(--linea);
    border-radius: 10px;
    background: var(--panel);
    display: grid;
    gap: 8px;
    min-width: 0;
  }

  .compacto .tarjeta-rol {
    padding: 10px;
    border-radius: 8px;
    background: var(--campo);
  }

  .rol-cab {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }

  .rol-titulo {
    padding: 0;
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--txt);
  }

  .rol-ayuda {
    font-size: 0.75rem;
    color: var(--txt3);
    line-height: 1.4;
  }

  .rol-controles {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }

  .rol-campo {
    display: grid;
    gap: 4px;
    min-width: 0;
  }

  .rol-lbl {
    font-size: 0.71875rem;
    font-weight: 600;
    color: var(--txt2);
  }

  .tarjeta-rol select,
  .tarjeta-rol input {
    width: 100%;
    min-height: 32px;
    padding: 6px 8px;
    border-radius: 8px;
    border: 1px solid var(--linea2);
    background: var(--bg);
    color: var(--txt);
    font: 0.78125rem var(--sans);
  }

  .tarjeta-rol input.mono {
    font: 0.75rem var(--mono);
  }

  .tarjeta-rol select:focus-visible,
  .tarjeta-rol input:focus-visible {
    outline: 2px solid var(--focus-line);
    outline-offset: 2px;
    border-color: var(--pri-t);
  }

  .rol-modelo-custom {
    margin-top: 2px;
  }

  .rol-error {
    font-size: 0.71875rem;
    color: var(--rojo);
    line-height: 1.4;
  }

  @media (max-width: 720px) {
    .rol-controles {
      grid-template-columns: 1fr;
    }
  }
</style>
