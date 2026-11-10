<script>let { valor = 'pendiente' } = $props(); const etiquetas = { activo: 'En curso', verificado: 'Verificado', fallido: 'Falló', bloqueado: 'Bloqueado', cancelado: 'Cancelado', reparando: 'Reparando', pendiente: 'En espera' };</script>
<span class="status {valor}"><span class="status-dot"></span>{etiquetas[valor] ?? valor}</span>
