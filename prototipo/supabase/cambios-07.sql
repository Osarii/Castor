-- Aplicar si cambios-06 ya fue ejecutado: habilita la publicación desde la sesión del FDE.
drop policy if exists lanzamiento_fde_cancela on public.lanzamientos;
drop policy if exists lanzamiento_fde_actualiza on public.lanzamientos;
create policy lanzamiento_fde_actualiza on public.lanzamientos for update
  using (fde_id = auth.uid() and exists (
    select 1 from public.trabajos t where t.id = trabajo_id and t.fde_id = auth.uid()
  ))
  with check (fde_id = auth.uid() and exists (
    select 1 from public.trabajos t where t.id = trabajo_id and t.fde_id = auth.uid()
  ));
