type EntornoFigura = { reducido: boolean; webgl: boolean; fallo?: boolean };

export function usarRespaldoFigura({ reducido, webgl, fallo }: EntornoFigura) {
  return reducido || !webgl || fallo === true;
}

export function fuenteMarcaUnicorn(url: string) {
  return url === 'https://assets.unicorn.studio/media/made_in_us_small_web.svg'
    ? '/vendor/unicornstudio/recursos/free_user_logo.png' : url;
}
