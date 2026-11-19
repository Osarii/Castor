<script lang="ts">
  import { irVistaTrabajos } from '$lib/estado';
</script>

<div class="trab-hoja">
  <span class="mono">Empresario · resumen</span>
  <h2 class="trab-h2">¿Esto refleja tu problema?</h2>

  <blockquote class="resumen">
    En tu ferretería hoy llevan el inventario en un Excel que se actualiza una vez por semana.
    Quieres que cada venta descuente existencias al instante sin anotarlo después.
    Presupuesto estimado: $900 – $1,400 en 3 hitos.
  </blockquote>

  <details class="trab-plegable">
    <summary>Ver detalles (51 requisitos · 2 por aclarar)</summary>
    <div class="trab-plegable-cuerpo">
      <p class="mono">Por aclarar antes de iniciar</p>
      <ul class="trab-lista">
        <li>¿Las actualizaciones actuales son los miércoles o los viernes?</li>
        <li>¿Cuál es el plazo de crédito para clientes frecuentes?</li>
      </ul>
      <p class="mono" style="margin-top:12px">Fuera de alcance</p>
      <p class="fuera">Facturación electrónica.</p>
    </div>
  </details>

  <div class="trab-acciones">
    <button type="button" class="trab-cta" onclick={() => irVistaTrabajos('tablero')}>Confirmar</button>
    <button type="button" class="trab-link" onclick={() => irVistaTrabajos('grabar')}>Corregir</button>
  </div>
</div>

<style>
  .resumen {
    margin: 14px 0 0;
    padding: 16px;
    border-radius: 15px;
    background: var(--bloque-2);
    font-size: 15px;
    line-height: 1.55;
    color: var(--tx);
  }
  .fuera { margin: 4px 0 0; color: var(--tx-2); }
</style>
