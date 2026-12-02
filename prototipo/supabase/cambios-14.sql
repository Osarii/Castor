-- Quimera · aplicar después de cambios-13. Limpieza acotada del contador compartido.
-- El contador persistente es interno. La Edge Function lo invoca con service_role.
begin;

create or replace function public.verificar_y_registrar_limite_escucha(
  p_origen text,
  p_max_intentos integer default 10,
  p_ventana_seg integer default 600
)
returns boolean
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_ahora timestamptz := clock_timestamp();
  v_ventana interval;
  v_origen text := coalesce(nullif(btrim(p_origen), ''), 'desconocida');
begin
  if length(v_origen) > 64
      or p_max_intentos is null or p_max_intentos not between 1 and 1000
      or p_ventana_seg is null or p_ventana_seg not between 1 and 86400 then
    return false;
  end if;
  v_ventana := make_interval(secs => p_ventana_seg);

  -- Ninguna ventana admitida supera un día. El índice limita el trabajo por petición.
  delete from public.escucha_limites_origen
  where origen in (
    select origen from public.escucha_limites_origen
    where ultima_peticion < v_ahora - interval '1 day'
    order by ultima_peticion limit 256
    for update skip locked
  );

  insert into public.escucha_limites_origen as limite
    (origen, intentos, primera_peticion, ultima_peticion)
  values (v_origen, 1, v_ahora, v_ahora)
  on conflict (origen) do update
  set intentos = case
        when limite.primera_peticion + v_ventana <= v_ahora then 1
        else limite.intentos + 1
      end,
      primera_peticion = case
        when limite.primera_peticion + v_ventana <= v_ahora then v_ahora
        else limite.primera_peticion
      end,
      ultima_peticion = greatest(limite.ultima_peticion, v_ahora)
  where limite.primera_peticion + v_ventana <= v_ahora
     or limite.intentos < p_max_intentos;
  return found;
end;
$$;

revoke all on function public.verificar_y_registrar_limite_escucha(text, integer, integer)
  from public, anon, authenticated;
grant execute on function public.verificar_y_registrar_limite_escucha(text, integer, integer)
  to service_role;

commit;
