use crate::json::{escribir, leer};
use crate::{Almacen, Automatizacion, Corrida, Disparador, Motivo};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, time::UNIX_EPOCH};

pub const MAX_ARCHIVOS_REVISION: usize = 100;
const MAX_FOTO: usize = 10000;
/// Deja lugar para el resto del registro dentro del tope de 64 KB por corrida.
const MAX_DATOS: usize = 60 * 1024;

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Foto {
    pub anterior: BTreeMap<String, Value>,
    pub entregada: BTreeMap<String, Value>,
}

fn recorrer(
    raiz: &Path,
    subcarpetas: bool,
    extension: Option<&str>,
    excluida: &Path,
) -> Result<BTreeMap<String, Value>, String> {
    let raiz = fs::canonicalize(raiz).map_err(|_| "No se pudo abrir la carpeta del disparador.")?;
    let excluida = fs::canonicalize(excluida).unwrap_or_else(|_| excluida.to_owned());
    if raiz.starts_with(&excluida) {
        return Ok(BTreeMap::new());
    }
    let mut pendientes = vec![raiz.clone()];
    let mut foto = BTreeMap::new();
    let mut revisadas = 0;
    while let Some(carpeta) = pendientes.pop() {
        let meta =
            fs::symlink_metadata(&carpeta).map_err(|_| "La carpeta cambió durante la revisión.")?;
        let real =
            fs::canonicalize(&carpeta).map_err(|_| "La carpeta cambió durante la revisión.")?;
        if meta.file_type().is_symlink() || !real.starts_with(&raiz) || real.starts_with(&excluida)
        {
            continue;
        }
        for entrada in
            fs::read_dir(&carpeta).map_err(|_| "No se pudo revisar la carpeta del disparador.")?
        {
            revisadas += 1;
            if revisadas > MAX_FOTO {
                return Err("La carpeta supera el límite de 10 000 entradas por revisión.".into());
            }
            let ruta = entrada
                .map_err(|_| "No se pudo leer una entrada de la carpeta.")?
                .path();
            if ruta.starts_with(&excluida) {
                continue;
            }
            let meta = fs::symlink_metadata(&ruta)
                .map_err(|_| "No se pudo consultar un archivo del disparador.")?;
            // No se sigue ningún enlace, incluso si apunta dentro de la raíz.
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() && subcarpetas {
                pendientes.push(ruta);
                continue;
            }
            if !meta.is_file()
                || extension.is_some_and(|e| {
                    !e.is_empty()
                        && !ruta
                            .extension()
                            .is_some_and(|x| x.to_string_lossy().eq_ignore_ascii_case(e))
                })
            {
                continue;
            }
            let fecha = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_nanos().to_string());
            let ruta = ruta.to_string_lossy().into_owned();
            foto.insert(
                ruta.clone(),
                json!({"ruta": ruta, "tamano": meta.len(), "fecha": fecha}),
            );
        }
    }
    Ok(foto)
}

impl Almacen {
    pub(crate) fn reiniciar_disparador(&self, id: &str) -> Result<(), String> {
        let ruta = self.ruta_foto(id)?;
        match fs::remove_file(ruta) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err("No se pudo reiniciar el disparador.".into()),
        }
    }

    // La misma cerradura protege foto, reserva e historial. Se guarda la novedad
    // consumida antes de encolarla: un cierre no puede repetirla.
    pub fn revisar_disparador(
        &self,
        a: &Automatizacion,
        fases: &BTreeMap<String, Value>,
        ahora: i64,
    ) -> Result<Option<(Automatizacion, Corrida)>, String> {
        let _guardia = self.bloquear()?;
        let (_, lista, indice) = self.buscar(&a.id)?;
        let a = &lista[indice];
        let (actual, estable, campo) = match &a.disparador {
            Disparador::Carpeta {
                carpeta,
                subcarpetas,
                extension,
            } => (
                recorrer(
                    carpeta,
                    *subcarpetas,
                    extension.as_deref(),
                    &self.directorio,
                )?,
                true,
                "archivos",
            ),
            Disparador::Fase { proyecto_id } => (
                fases
                    .iter()
                    .filter(|(_, v)| v["proyecto_id"].as_str() == Some(proyecto_id))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
                false,
                "fases",
            ),
            _ => return Ok(None),
        };
        let ruta = self.ruta_foto(&a.id)?;
        let anterior: Option<Foto> = leer(&ruta)?;
        let corridas = self.leer_corridas(&a.id)?;
        let activa = crate::almacen::limite_esperas(&corridas)
            || corridas
                .iter()
                .any(|c| c.estado == crate::Estado::Corriendo);
        let Some(mut foto) = anterior else {
            escribir(
                &ruta,
                &Some(Foto {
                    anterior: actual.clone(),
                    entregada: actual,
                }),
            )?;
            return Ok(None);
        };
        // Pausada no acumula. Si ya hay una corrida, lo nuevo queda pendiente en la
        // foto y sale en la próxima revisión libre; nunca se pierde ni se encima.
        let mut cambios = Vec::new();
        let mut peso = 0;
        if a.pausada {
            foto.entregada = actual.clone();
        } else {
            for (id, valor) in &actual {
                if estable && self.escritura_propia(id)? {
                    foto.entregada.insert(id.clone(), valor.clone());
                    continue;
                }
                if activa {
                    continue;
                }
                if foto.entregada.get(id) == Some(valor)
                    || (estable && foto.anterior.get(id) != Some(valor))
                {
                    continue;
                }
                // Solo finales de fase; los estados intermedios mantienen la foto.
                if estable || matches!(valor["estado"].as_str(), Some("verificada" | "fallida")) {
                    peso += valor.to_string().len() + 1;
                    if cambios.len() >= MAX_ARCHIVOS_REVISION
                        || (peso > MAX_DATOS && !cambios.is_empty())
                    {
                        break;
                    }
                    cambios.push(valor.clone());
                }
                foto.entregada.insert(id.clone(), valor.clone());
            }
        }
        foto.entregada.retain(|id, _| actual.contains_key(id));
        foto.anterior = actual;
        escribir(&ruta, &Some(foto))?;
        if cambios.is_empty() {
            return Ok(None);
        }
        let mut corrida = Corrida::nueva(a, Motivo::Disparador, ahora);
        corrida.disparador = json!({campo: cambios});
        // Mantener el límite de datos antes de gastar cuota.
        if corrida.disparador.to_string().len() > 64 * 1024 {
            return Err("Los datos del disparador superan el tamaño permitido.".into());
        }
        self.insertar_corrida(a, &corrida)?;
        Ok(Some((a.clone(), corrida)))
    }
}
