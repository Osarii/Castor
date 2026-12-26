-- Ejecutar en una base de pruebas después de cambios-14.sql.
begin;

do $$
declare
  v_origen text := 'prueba-' || gen_random_uuid()::text;
  v_permitido boolean;
begin
  if has_function_privilege('anon', 'public.verificar_y_registrar_limite_escucha(text,integer,integer)', 'EXECUTE')
      or has_function_privilege('authenticated', 'public.verificar_y_registrar_limite_escucha(text,integer,integer)', 'EXECUTE')
      or not has_function_privilege('service_role', 'public.verificar_y_registrar_limite_escucha(text,integer,integer)', 'EXECUTE') then
    raise exception 'Permisos incorrectos del contador de Escucha';
  end if;

  for i in 1..3 loop
    v_permitido := public.verificar_y_registrar_limite_escucha(v_origen, 2, 600);
    if v_permitido is distinct from (i <= 2) then
      raise exception 'El límite persistente no admite exactamente dos intentos';
    end if;
  end loop;

  update public.escucha_limites_origen
    set primera_peticion = clock_timestamp() - interval '11 minutes'
    where origen = v_origen;
  v_permitido := public.verificar_y_registrar_limite_escucha(v_origen, 2, 600);
  if v_permitido is distinct from true
      or (select intentos from public.escucha_limites_origen where origen = v_origen) <> 1 then
    raise exception 'El límite persistente no reinicia al vencer la ventana';
  end if;

  -- El canje tiene un contador independiente y persistente.
  for i in 1..6 loop
    v_permitido := public.verificar_y_registrar_limite_escucha('canje:' || v_origen, 5, 60);
    if v_permitido is distinct from (i <= 5) then
      raise exception 'El canje no limita a cinco intentos';
    end if;
  end loop;
  update public.escucha_limites_origen
    set ultima_peticion = clock_timestamp() - interval '2 days'
    where origen = 'canje:' || v_origen;
  perform public.verificar_y_registrar_limite_escucha(v_origen, 2, 600);
  if exists (select 1 from public.escucha_limites_origen where origen = 'canje:' || v_origen) then
    raise exception 'No se limpió el contador vencido';
  end if;

  if public.verificar_y_registrar_limite_escucha(repeat('a', 65), 2, 600)
      or public.verificar_y_registrar_limite_escucha(v_origen, 0, 600)
      or public.verificar_y_registrar_limite_escucha(v_origen, 2, null) then
    raise exception 'El contador aceptó parámetros fuera de rango';
  end if;
end;
$$;

-- Ejecutar después de cambios-13.sql en la misma base desechable.
do $$
begin
  if has_table_privilege('anon', 'public.auditoria_seguridad', 'SELECT')
      or has_table_privilege('authenticated', 'public.auditoria_seguridad', 'SELECT')
      or exists (
        select 1 from pg_policies
        where schemaname = 'public' and tablename = 'auditoria_seguridad'
          and policyname = 'auditoria_seguridad_fde_ve'
      ) then
    raise exception 'La bitácora global todavía está expuesta a clientes';
  end if;
end;
$$;

-- Ejecutar después de cambios-15.sql en la misma base desechable.
do $$
begin
  if not exists (
    select 1 from pg_tables
    where schemaname = 'public' and tablename = 'equipos_movil' and rowsecurity = true
  ) then
    raise exception 'equipos_movil debe existir con RLS activa';
  end if;

  if has_table_privilege('anon', 'public.equipos_movil', 'SELECT')
      or has_table_privilege('anon', 'public.equipos_movil', 'INSERT')
      or has_table_privilege('anon', 'public.equipos_movil', 'UPDATE')
      or has_table_privilege('anon', 'public.equipos_movil', 'DELETE') then
    raise exception 'anon no debe tener acceso a equipos_movil';
  end if;

  if not has_table_privilege('authenticated', 'public.equipos_movil', 'SELECT')
      or not has_table_privilege('authenticated', 'public.equipos_movil', 'INSERT')
      or not has_table_privilege('authenticated', 'public.equipos_movil', 'UPDATE')
      or not has_table_privilege('authenticated', 'public.equipos_movil', 'DELETE') then
    raise exception 'authenticated debe tener acceso RLS a sus filas de equipos_movil';
  end if;

  if (select count(*) from pg_policies where schemaname = 'public' and tablename = 'equipos_movil') <> 4 then
    raise exception 'equipos_movil debe tener exactamente 4 políticas (select, insert, update, delete)';
  end if;
end;
$$;

rollback;
