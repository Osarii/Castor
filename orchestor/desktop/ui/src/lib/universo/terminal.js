export function textoSeguro(texto) {
  return texto.replace(/\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07]*(?:\x07|$))|[\x00-\x08\x0b-\x1f\x7f-\x9f]/g, '');
}
