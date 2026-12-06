<script lang="ts">
  let { mensaje }: { mensaje: string } = $props();
</script>

<div role="status" class="carga">
  <span>{mensaje}</span>
  <div aria-hidden="true"><i></i><i></i><i></i></div>
</div>

<style>
  .carga { padding:8px; color:var(--txt2); font-size:var(--f-sec); }
  .carga div { display:grid; gap:6px; margin-top:8px; }
  i { height:30px; border-radius:var(--r-control); background:var(--hover); }
  i:nth-child(2) { width:86%; }
  i:nth-child(3) { width:94%; }
</style>
