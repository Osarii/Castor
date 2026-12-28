//! Al agotarse la cuota de una cuenta, la fase continúa con otra cuenta del mismo proveedor.

use std::collections::BTreeMap;
use std::path::Path;

use crate::cuentas_agente::{AlmacenCuentas, Proveedor, PREDETERMINADA};
use crate::objetivos::{Objetivo, Tarea};

const ARCHIVO: &str = "cuentas_agotadas.json";
/// La hora de reinicio del proveedor puede venir en otra zona horaria; se vuelve a probar sin fiarse de ella.
const MAXIMA_ESPERA_SECS: u64 = crate::cuota_espera::INTERVALO_REINTENTO_SECS;

/// Recuerda con qué cuentas arrancó el intento: otra fase puede cambiarlas antes de que termine.
pub(crate) fn registrar(o: &mut Objetivo, i: usize) {
    o.tareas[i].cuentas_intento = crate::fase_concurrencia::cuenta_para_tarea(o, i);
}

fn proveedor(agente: &str) -> Option<(usize, Proveedor)> {
    match agente {
        "codex" => Some((0, Proveedor::Codex)),
        "claude" => Some((1, Proveedor::Claude)),
        "agy" | "antigravity" => Some((2, Proveedor::Agy)),
        _ => None,
    }
}

fn fijada_por_la_persona(t: &Tarea, indice: usize) -> bool {
    t.cuenta.is_some() && t.entrada.variantes.get(t.variante)
        .and_then(|v| proveedor(&v.agente)).is_some_and(|(i, _)| i == indice)
}

/// En macOS el proceso aislado no abre el llavero: una cuenta de Claude sin sesión en archivo
/// no puede trabajar, así que rotar a ella solo cambiaría la espera por un fallo.
fn puede_trabajar(tipo: Proveedor, ruta: &Path) -> bool {
    !(cfg!(target_os = "macos") && tipo == Proveedor::Claude)
        || ["oauth-token", ".credentials.json"].iter().any(|archivo| ruta.join(archivo).is_file())
        || ["ANTHROPIC_API_KEY", "CLAUDE_CODE_OAUTH_TOKEN"].iter().any(|v| std::env::var_os(v).is_some())
}

/// Un perfil de Codex distinto del predeterminado necesita `auth.json` en su carpeta.
fn perfil_disponible(tipo: Proveedor, id: &str, ruta: &Path) -> bool {
    if tipo == Proveedor::Codex && id != PREDETERMINADA {
        return ruta.join("auth.json").is_file();
    }
    puede_trabajar(tipo, ruta)
}

/// Tras dejar la tarea en espera por cuota, la libera si queda otra cuenta sin agotar.
pub(crate) fn rotar(o: &mut Objetivo, i: usize, data: &Path) {
    let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) else { return };
    rotar_en(o, i, data, Path::new(&home), crate::cuota_espera::ahora_secs());
}

pub(crate) fn rotar_en(o: &mut Objetivo, i: usize, data: &Path, home: &Path, ahora: u64) {
    let Some(mut espera) = o.tareas[i].espera_cuota.clone() else { return };
    let Some((indice, tipo)) = proveedor(&espera.agente) else { return };
    if espera.hasta_unix > ahora + MAXIMA_ESPERA_SECS {
        espera.hasta_unix = ahora + MAXIMA_ESPERA_SECS;
        espera.hora_conocida = false;
        o.tareas[i].motivo = crate::cuota_espera::mensaje_espera(&espera);
        o.tareas[i].espera_cuota = Some(espera.clone());
    }
    let almacen = AlmacenCuentas::para(data, home, tipo);
    let usada = o.tareas[i].cuentas_intento[indice].clone().unwrap_or_else(|| PREDETERMINADA.into());

    let ruta = data.join(ARCHIVO);
    let mut agotadas: BTreeMap<String, u64> = std::fs::read(&ruta).ok()
        .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    agotadas.retain(|_, hasta| *hasta > ahora);
    let (lista, huellas) = match almacen.listar_con_huellas() {
        Ok((lista, huellas)) => (Some(lista), huellas),
        Err(_) => (None, Default::default()),
    };
    let clave_perfil = |id: &str| format!("{}/{id}", espera.agente);
    let clave_huella = |huella: &str| format!("{}/sha256:{huella}", espera.agente);
    let clave = |id: &str| huellas.get(id).map_or_else(|| clave_perfil(id), |huella| clave_huella(huella));
    // Los registros previos a las huellas se compartían solo por perfil.
    for (id, huella) in &huellas {
        if let Some(hasta) = agotadas.remove(&clave_perfil(id)) {
            let registrada = agotadas.entry(clave_huella(huella)).or_default();
            *registrada = (*registrada).max(hasta);
        }
    }
    if huellas.contains_key(&usada) {
        let registrada = agotadas.entry(clave(&usada)).or_default();
        *registrada = (*registrada).max(espera.hasta_unix);
    } else {
        agotadas.insert(clave(&usada), espera.hasta_unix);
    }
    // Si no se puede guardar, no se rota: sin ese registro las cuentas se alternarían sin fin.
    let Ok(bytes) = serde_json::to_vec(&agotadas) else { return };
    if crate::objetivos_store::JsonObjetivosStore::escribir_atomico(&ruta, &bytes).is_err() { return }
    if fijada_por_la_persona(&o.tareas[i], indice) { return }

    let actual = match indice { 0 => &o.cuenta_codex, 1 => &o.cuenta_claude, _ => &o.cuenta_agy }
        .clone().unwrap_or_else(|| PREDETERMINADA.into());
    let Some(lista) = lista else { return };
    let libre = [actual, PREDETERMINADA.into()].into_iter()
        .chain(lista.into_iter().map(|c| c.id))
        .find(|id| !agotadas.contains_key(&clave(id))
            && almacen.ruta(id).is_ok_and(|ruta| perfil_disponible(tipo, id, &ruta)));
    let Some(nueva) = libre else { return };

    match indice {
        0 => o.cuenta_codex = Some(nueva.clone()),
        1 => o.cuenta_claude = Some(nueva.clone()),
        _ => o.cuenta_agy = Some(nueva.clone()),
    }
    let aviso = format!("Cuota de {} agotada en la cuenta «{usada}»; continúa con «{nueva}».",
        crate::cuota_espera::nombre_proveedor(&espera.agente));
    let t = &mut o.tareas[i];
    t.espera_cuota = None;
    t.motivo = aviso.clone();
    if !o.avisos.contains(&aviso) { o.avisos.push(aviso); }
}

#[cfg(test)]
#[path = "rotacion_cuentas_tests.rs"]
mod tests;
