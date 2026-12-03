import { integraciones } from '../comun/servicio';

/** El verifier y el token permanecen en Rust; esta llamada solo espera el resultado nativo. */
export function conectarOauth(proveedor: 'gmail' | 'spotify') {
  return integraciones.oauth(proveedor);
}
