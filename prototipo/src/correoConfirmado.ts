import './app.css';
import './correoConfirmado.css';

// Supabase verifica el enlace antes del retorno; aquí nunca se canjean ni guardan sesiones.
const parametros = new URLSearchParams(window.location.search);
const fragmento = new URLSearchParams(window.location.hash.slice(1));
const fallo = parametros.has('error') || fragmento.has('error');
window.history.replaceState(null, '', window.location.pathname);
if (fallo) {
  const resultado = document.getElementById('resultado');
  if (resultado) resultado.textContent = 'No se pudo confirmar el enlace. Volvé a Cuenta en Quimera, actualiza el estado y, si sigue pendiente, reenvía la confirmación.';
}
