#!/bin/zsh
# Lee únicamente los campos escalares del formato JSONL v1 escrito por Rust.
emulate -L zsh
setopt err_return no_unset pipe_fail
carpeta=''
desde=0
while (( $# )); do
  case $1 in
    --desde)
      (( $# >= 2 )) || { print -u2 'Falta fecha para --desde'; exit 2; }
      fecha=$2
      [[ $fecha == [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9] ]] || { print -u2 'Use AAAA-MM-DD'; exit 2; }
      integer anio=$fecha[1,4] mes=$fecha[6,7] dia=$fecha[9,10] dias=0 y m
      (( anio >= 1970 && mes >= 1 && mes <= 12 )) || { print -u2 'Fecha inválida'; exit 2; }
      meses=(31 28 31 30 31 30 31 31 30 31 30 31)
      (( anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0) )) && meses[2]=29
      (( dia >= 1 && dia <= meses[mes] )) || { print -u2 'Fecha inválida'; exit 2; }
      for (( y=1970; y<anio; y++ )); do
        (( dias += 365 + (y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)) ))
      done
      for (( m=1; m<mes; m++ )); do (( dias += meses[m] )); done
      (( desde = (dias + dia - 1) * 86400 )) || true
      shift 2 ;;
    --*) print -u2 "Opción desconocida: $1"; exit 2 ;;
    *) [[ -z $carpeta ]] || { print -u2 'Indique una sola carpeta'; exit 2; }; carpeta=$1; shift ;;
  esac
done
carpeta=${carpeta:-${CASTOR_DATA_DIR:-${ORCHESTOR_DATA_DIR:-}}}
[[ -n $carpeta ]] || { print -u2 'Indique carpeta de datos o CASTOR_DATA_DIR/ORCHESTOR_DATA_DIR'; exit 2; }
archivos=("$carpeta"/registro-fallos/[0-9][0-9][0-9][0-9]-[0-9][0-9].jsonl(N.))
awk -v desde="$desde" '
function campo(s,k, r) {
  r="\"" k "\"[ \t]*:[ \t]*\"[a-z_]+\""
  if (!match(s,r)) return ""
  s=substr(s,RSTART,RLENGTH); sub(/^[^:]*:[ \t]*"/,"",s); sub(/"$/,"",s); return s
}
{
  c=campo($0,"clasificacion"); s=campo($0,"subcausa")
  if (c !~ /^(ia|motor|entorno|indeterminado)$/ || s == "" || !match($0,/"ts"[ \t]*:[ \t]*[0-9]+/)) next
  t=substr($0,RSTART,RLENGTH); sub(/^[^:]*:[ \t]*/,"",t)
  if (t+0 < desde) next
  clases[c]++; causas[s]++; total++
}
END {
  printf "Total: %d\n\nClasificación\tConteo\tPorcentaje\n",total
  n=split("ia motor entorno indeterminado",orden," ")
  for(i=1;i<=n;i++) { c=orden[i]; printf "%s\t%d\t%.2f%%\n",c,clases[c],total?100*clases[c]/total:0 }
  print "\nSubcausa\tConteo\tPorcentaje"
  for(s in causas) printf "%s\t%d\t%.2f%%\n",s,causas[s],100*causas[s]/total
}' /dev/null "${archivos[@]}"
