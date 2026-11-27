-- Quimera · cambio 05 (aplicar en SQL Editor después de cambios-04).
-- El FDE asignado puede renombrar el título de su trabajo sin cambiar estado, resumen ni asignación.
create or replace function public.guardar_trabajo()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
declare
  usuario uuid := auth.uid();
  rol_usuario text;
begin
  -- Las operaciones del servidor con service role pasan sin estas restricciones.
  if usuario is null then
    return new;
  end if;

  -- Nadie con sesión puede alterar el contador de reparaciones desde el cliente.
  if new.reparaciones is distinct from old.reparaciones then
    raise exception 'El contador de reparaciones solo puede cambiar desde el servidor.';
  end if;
  -- La pausa la establece el servidor cuando termina el flujo de reparación.
  if new.estado = 'pausado' and old.estado is distinct from 'pausado' then
    raise exception 'Solo el servidor puede pausar un trabajo.';
  end if;
  -- Estos datos son de control y no se editan desde una sesión de usuario.
  if new.empresario_id is distinct from old.empresario_id
     or new.creado is distinct from old.creado then
    raise exception 'No puedes cambiar el empresario ni la fecha de creación del trabajo.';
  end if;
  -- Un FDE puede tomar un trabajo abierto, asignándoselo a sí mismo una sola vez.
  if new.fde_id is distinct from old.fde_id
     and not (old.fde_id is null and new.fde_id = usuario
              and old.estado = 'recibido' and new.estado in (old.estado, 'revision')
              and new.titulo is not distinct from old.titulo
              and new.resumen is not distinct from old.resumen) then
    raise exception 'No puedes cambiar la asignación de este trabajo.';
  end if;

  rol_usuario := public.mi_rol();
  if rol_usuario = 'empresario' and old.empresario_id = usuario then
    -- El empresario solo acepta propuestas y edita título y resumen mientras el trabajo se recibe.
    if old.estado = 'propuesta' and new.estado = 'aceptado'
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen
       and new.fde_id is not distinct from old.fde_id then
      return new;
    end if;
    if old.estado = 'recibido' and new.estado is not distinct from old.estado
       and (new.titulo is distinct from old.titulo or new.resumen is distinct from old.resumen)
       and new.fde_id is not distinct from old.fde_id then
      return new;
    end if;
    raise exception 'El empresario solo puede editar título y resumen al recibir el trabajo, o aceptar una propuesta.';
  end if;

  if rol_usuario = 'fde' and (old.fde_id = usuario or (old.fde_id is null and new.fde_id = usuario)) then
    -- La única reanudación permitida es la de un trabajo pausado por su FDE asignado; el servidor reinicia reparaciones a 0.
    if old.estado = 'pausado' and new.estado = 'en_marcha'
       and old.fde_id = usuario
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen
       and new.fde_id is not distinct from old.fde_id then
      raise exception 'La reanudación debe ejecutarse desde el servidor para reiniciar las reparaciones.';
    end if;
    -- El FDE avanza recibido → revisión → propuesta.
    if (old.estado = 'recibido' and new.estado = 'revision'
        or old.estado = 'revision' and new.estado = 'propuesta')
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen
       and new.fde_id is not distinct from old.fde_id then
      return new;
    end if;
    -- Si toma un trabajo abierto, el FDE puede asignárselo y moverlo a revisión en la misma actualización.
    if old.fde_id is null and new.fde_id = usuario
       and old.estado = 'recibido' and new.estado = 'revision'
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen then
      return new;
    end if;
    -- El FDE avanza aceptado → en marcha → terminado.
    if (old.estado = 'aceptado' and new.estado = 'en_marcha'
        or old.estado = 'en_marcha' and new.estado = 'terminado')
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen
       and new.fde_id is not distinct from old.fde_id
       then
      return new;
    end if;
    -- El FDE asignado puede renombrar el título (solo el título) sin avanzar el trabajo.
    if old.fde_id = usuario
       and new.fde_id is not distinct from old.fde_id
       and new.estado is not distinct from old.estado
       and new.resumen is not distinct from old.resumen
       and new.titulo is distinct from old.titulo
       and length(btrim(new.titulo)) between 1 and 120 then
      return new;
    end if;
    -- Asignarse sin avanzar solo admite actualizar la relación del trabajo abierto.
    if old.fde_id is null and new.fde_id = usuario
       and new.estado is not distinct from old.estado
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen then
      return new;
    end if;
    raise exception 'El FDE solo puede asignarse trabajos abiertos y avanzar por las etapas permitidas.';
  end if;

  raise exception 'No tienes permiso para modificar este trabajo.';
end $$;
