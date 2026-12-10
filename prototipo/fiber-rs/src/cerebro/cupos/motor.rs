use super::*;
use crate::{agents::ConfigAgentes, isolation::{SalidaAislada, SolicitudAislada}};
use crate::proveedor_real::evento_terminal::{analizar, EstadoTerminal};

fn perfil<'a>(cfg: &'a ConfigAgentes, p: &str) -> &'a Path {
    match p { "codex" => &cfg.codex_home, "claude" => &cfg.claude_config_dir, _ => &cfg.agy_home }
}
fn comprobar(d: &Estado, p: &str, k: &str, ahora: u64, via_api: bool) -> Result<(), String> {
    if let Some(gasto) = &d.config.gasto { gasto.comprobar(p, d.reservado_centavos)?; }
    if d.config.recordar && !via_api {
        if let Some(b) = d.cuentas.get(k).and_then(|c| c.bloqueo.as_ref()) {
            if b.hasta.is_none_or(|t| t > ahora) {
                return Err(format!("CEREBRO_CUPOS_ESPERA: {p} sin cuota; {}", b.hasta.map_or("consulta Cuotas para confirmar disponibilidad".into(), |t| format!("reinicio en Unix {t}"))));
            }
        }
    }
    if d.config.diario.is_some_and(|max| d.invocaciones >= max) {
        return Err("CEREBRO_CUPOS_ESPERA: tope diario de invocaciones alcanzado; vuelve después de las 00:00 UTC".into());
    }
    Ok(())
}
fn via_api(d: &Estado, p: &str, k: &str, ahora: u64) -> bool {
    crate::api_cli::usa_llave(p) || (d.config.recordar &&
        d.cuentas.get(k).and_then(|c| c.bloqueo.as_ref()).is_some_and(|b| b.hasta.is_none_or(|t| t > ahora)) &&
        crate::api_cli::tiene_respaldo(p))
}

pub(crate) fn comprobar_mision(cfg: &ConfigAgentes, m: &crate::mission::ManifiestoMision) -> Result<(), String> {
    let Some(data) = super::super::datos() else { return Ok(()); };
    let mut d = almacen::leer(&data).map_err(error_almacen)?;
    if !d.config.activa() { return Ok(()); }
    let ahora = super::super::lecciones::ahora(); d.renovar(ahora);
    let mut agentes = vec![m.agente_auditor()];
    let fase = crate::fase_silencio::metadato_mision(m)?;
    let retoma_pruebas = match fase {
        Some((_, fase)) => Path::new(&fase.ruta).parent().and_then(Path::parent)
            .map(|data| crate::fase_silencio::checkpoint(data, &fase)).transpose()?.flatten().is_some(),
        None => false,
    };
    if m.plantilla.is_none() && !retoma_pruebas {
        agentes.push(m.agente_supervisor());
        agentes.extend(m.assignments.iter().map(|a| a.agent.as_str()));
    }
    for p in agentes {
        let p = if p == "antigravity" { "agy" } else { p };
        let k = clave(p, perfil(cfg, p));
        comprobar(&d, p, &k, ahora, via_api(&d, p, &k, ahora))?;
    }
    Ok(())
}

pub(crate) fn ejecutar(
    data: Option<&Path>, cfg: &ConfigAgentes, agente: &str, rol: &str, sol: &mut SolicitudAislada,
    invocar: impl FnOnce(&SolicitudAislada) -> Result<SalidaAislada, String>,
) -> Result<SalidaAislada, String> {
    let Some(data) = data else { return invocar(sol); };
    let inicial = almacen::leer(data).map_err(error_almacen)?;
    if !inicial.config.activa() { return invocar(sol); }
    let p = if agente == "antigravity" { "agy" } else { agente };
    proveedor(p)?;
    let k = clave(p, perfil(cfg, p));
    let rol = if rol == "reparación" { "implementer" } else { rol };
    let ahora = super::super::lecciones::ahora();
    let mut reserva = None;
    let mut invocar_api = false;
    let d = almacen::cambiar(data, |d| {
        if !d.config.activa() { return Ok(()); }
        d.renovar(ahora);
        invocar_api = if rol == "cierre" { crate::api_cli::usa_llave(p) } else { via_api(d, p, &k, ahora) };
        comprobar(d, p, &k, ahora, invocar_api)?;
        if let Some(gasto) = &d.config.gasto {
            let centavos = gasto.reserva(d.reservado_centavos);
            d.reservado_centavos = d.reservado_centavos.checked_add(centavos).ok_or("Presupuesto reservado agotado")?;
            reserva = Some(centavos);
        }
        d.invocaciones = d.invocaciones.checked_add(1).ok_or("Contador de invocaciones agotado")?;
        Ok(())
    }).map_err(error_almacen)?;
    if invocar_api { sol.env.push((crate::api_cli::CUOTA_CONOCIDA.into(), "1".into())); }
    if let Some(centavos) = reserva { gasto::aplicar(sol, centavos); }
    let paso = d.cuentas.get(&k).and_then(|c| c.pasos.get(rol)).copied().unwrap_or(0);
    let modelos = d.config.escalera.get(p);
    let modelo = modelos.and_then(|m| m.get(paso.min(m.len() - 1))).cloned();
    if let Some(m) = &modelo {
        let mut i = 0;
        // Gravity conserva opciones después del prompt: su contenido no es una opción.
        while i + 1 < sol.args.len() && !matches!(sol.args[i].as_str(), "-p" | "--print" | "--") {
            if matches!(sol.args[i].as_str(), "--model" | "-m") { sol.args.drain(i..i + 2); } else { i += 1; }
        }
        crate::agents::aplicar_modelo(sol, p, &crate::mission::ConfigModelo { modelo: Some(m.clone()), esfuerzo: None });
    }
    let resultado = invocar(sol);
    if reserva.is_some() && resultado.as_ref().is_ok_and(gasto::agotado) {
        // No convertir el límite monetario en un fallo que escale a un modelo más caro.
        return Err("CEREBRO_CUPOS_ESPERA: Claude alcanzó el presupuesto estimado de la invocación; revisa las reservas y las reglas de Cupos antes de continuar".into());
    }
    let terminal = resultado.as_ref().ok().map(|s| analizar(p, s));
    let exito = terminal.as_ref().is_some_and(EstadoTerminal::es_exito);
    let fallo = matches!(terminal, Some(EstadoTerminal::Fallo { .. } | EstadoTerminal::Permiso { .. }))
        && resultado.as_ref().is_ok_and(|s| !crate::proveedor_real::es_error_auth_claude(&format!("{}\n{}", s.stdout, s.stderr)));
    let cuota = match terminal {
        Some(EstadoTerminal::Cuota { hasta, .. }) if !invocar_api && d.config.recordar =>
            Some(Bloqueo { hasta, desde_ms: ahora_ms() }),
        _ => None,
    };
    let espera = cuota.is_some();
    if espera || (modelo.is_some() && (fallo || (exito && paso > 0))) {
        almacen::cambiar(data, |actual| {
            let c = actual.cuentas.entry(k).or_insert_with(|| Cuenta { proveedor: p.into(), ..Default::default() });
            if let Some(mut nuevo) = cuota.filter(|_| actual.config.recordar) {
                if let Some(anterior) = &c.bloqueo {
                    nuevo.hasta = match (anterior.hasta, nuevo.hasta) { (Some(a), Some(b)) => Some(a.max(b)), _ => None };
                    nuevo.desde_ms = nuevo.desde_ms.max(anterior.desde_ms);
                }
                c.bloqueo = Some(nuevo);
            }
            else if !espera && actual.config.escalera.get(p) == modelos {
                if let Some(modelos) = modelos {
                    // Nunca repetir una ejecución que pudo escribir: escalar el próximo turno autorizado.
                    let siguiente = if exito { 0 } else { (paso + 1).min(modelos.len() - 1) };
                    c.pasos.insert(rol.into(), siguiente);
                }
            }
            Ok(())
        }).map_err(error_almacen)?;
    }
    if espera {
        return Err(format!("CEREBRO_CUPOS_ESPERA: {p} sin cuota; revisa Cupos antes de continuar"));
    }
    // Mantener stdout y código para que el proveedor registre la invocación real.
    resultado
}
fn error_almacen(e: String) -> String {
    if e.starts_with("CEREBRO_CUPOS_ESPERA:") { e }
    else { format!("CEREBRO_CUPOS_ESPERA: no se pudo comprobar o guardar el control de cupos: {}", crate::secretos::redactar(&e)) }
}
