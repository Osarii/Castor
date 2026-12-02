#!/bin/zsh
emulate -LR zsh
setopt ERR_EXIT PIPE_FAIL
unsetopt XTRACE VERBOSE ALLEXPORT
export LC_ALL=C
umask 077

if (( $# != 1 )) || [[ ! -d $1 ]]; then
  print -u2 'Uso: scripts/guardar-token-claude.sh "/ruta/de/la/cuenta"'
  exit 1
fi
directorio=${1:A}
destino=$directorio/oauth-token
if [[ -d $destino || ${destino:h} == / ]]; then
  print -u2 'La ruta del token no es válida.'
  exit 1
fi

unset token
IFS= read -rs 'token?Token de Claude (pégalo completo): ' </dev/tty
# Un token copiado de una terminal suele venir en varias líneas: se leen las que lleguen de golpe.
while IFS= read -rs -t 0.5 extra </dev/tty; do token+=$extra; done
print >&2
token=${token//[[:space:]]/}
if (( ${#token} < 80 )); then
  print -u2 "El token parece incompleto (${#token} caracteres; uno completo tiene unos 108). Cópialo entero e inténtalo de nuevo."
  exit 1
fi
if [[ -z ${token//[[:space:]]/} ]] || (( ${#token} > 8192 )); then
  print -u2 'El token está vacío o supera el tamaño permitido.'
  exit 1
fi

temporal=$(mktemp "$directorio/.oauth-token.XXXXXXXX")
trap 'rm -f -- "$temporal"' EXIT
chmod 600 "$temporal"
printf '%s' "$token" > "$temporal"
unset token
if [[ $(stat -f '%u:%Lp' "$temporal") != "$EUID:600" ]]; then
  print -u2 'No se pudieron verificar el propietario y los permisos 0600.'
  exit 1
fi
mv -fh -- "$temporal" "$destino"
print 'Token guardado con permisos 0600.'
