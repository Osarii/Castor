use crate::json::{archivos, escribir, leer, ruta};
use crate::{Almacen, Automatizacion, Cambio, Corrida, Estado, Solicitud, VIGENCIA, huella};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::Path};

#[derive(Clone, Serialize, Deserialize)]
struct Punto {
    automatizacion: Automatizacion,
    corrida: Corrida,
}

#[derive(Clone, Serialize, Deserialize)]
struct Escritura {
    huella: String,
    fecha: Option<std::time::SystemTime>,
}

impl Almacen {
    pub(crate) fn ruta_punto(&self, id: &str) -> Result<std::path::PathBuf, String> {
        ruta(&self.directorio.join("puntos"), id)
    }

    pub fn guardar_punto(&self, a: &Automatizacion, c: &Corrida) -> Result<(), String> {
        let _guardia = self.bloquear()?;
        self.guardar_punto_interno(a, c)
    }

    fn guardar_punto_interno(&self, a: &Automatizacion, c: &Corrida) -> Result<(), String> {
        escribir(
            &self.ruta_punto(&c.id)?,
            &Some(Punto {
                automatizacion: a.clone(),
                corrida: c.clone(),
            }),
        )
    }

    pub fn cerrar_punto(&self, id: &str) -> Result<(), String> {
        let _guardia = self.bloquear()?;
        let ruta = self.ruta_punto(id)?;
        if ruta.exists() {
            fs::remove_file(ruta).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn puntos(&self, ahora: i64) -> Result<Vec<Punto>, String> {
        let entradas = match fs::read_dir(self.directorio.join("puntos")) {
            Ok(entradas) => entradas,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.to_string()),
        };
        let mut puntos = Vec::new();
        for entrada in entradas {
            let ruta = match entrada {
                Ok(entrada) => entrada.path(),
                Err(e) => {
                    (self.registrar_aviso)(&format!(
                        "No se pudo consultar un punto de automatizaciones: {e}"
                    ));
                    continue;
                }
            };
            if ruta.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let id = ruta.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            match leer::<Option<Punto>>(&ruta) {
                Ok(Some(p)) if punto_valido(id, &p) => puntos.push(p),
                _ => self.aislar_punto(&ruta, id, ahora),
            }
        }
        puntos.sort_by(|a, b| a.corrida.id.cmp(&b.corrida.id));
        Ok(puntos)
    }

    fn aislar_punto(&self, ruta: &Path, id: &str, ahora: i64) {
        (self.registrar_aviso)(&format!("El punto de automatizaciones {id:?} está dañado."));
        if let Err(e) = self.cerrar_punto_danado(id, ahora) {
            (self.registrar_aviso)(&format!("No se pudo cerrar la corrida {id:?}: {e}"));
            return;
        }
        let aparte = self.directorio.join("puntos-danados");
        let sufijo = uuid::Uuid::new_v4();
        let nombre = if crate::validar_id(id).is_ok() {
            format!("{id}-{sufijo}.json")
        } else {
            format!("{sufijo}.json")
        };
        if let Err(e) =
            fs::create_dir_all(&aparte).and_then(|()| fs::rename(ruta, aparte.join(nombre)))
        {
            (self.registrar_aviso)(&format!("No se pudo aislar el punto {id:?}: {e}"));
        }
    }

    fn cerrar_punto_danado(&self, id: &str, ahora: i64) -> Result<(), String> {
        if crate::validar_id(id).is_err() {
            return Ok(());
        }
        // El nombre del archivo identifica la corrida incluso si el JSON es ilegible.
        for auto in archivos(&self.directorio.join("corridas"))? {
            let lista = match self.leer_corridas(&auto) {
                Ok(lista) => lista,
                Err(e) => {
                    (self.registrar_aviso)(&e);
                    continue;
                }
            };
            if let Some(mut c) = lista.into_iter().find(|c| c.id == id) {
                if !matches!(
                    c.estado,
                    Estado::Corriendo | Estado::EsperaAprobacion | Estado::Ejecutando
                ) {
                    break;
                }
                cerrar_corrida(
                    &mut c,
                    Estado::Error,
                    ahora,
                    "El punto guardado está dañado. No sabemos si se hizo.",
                );
                self.actualizar_corrida(&c)?;
                self.puntos_cerrados
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(c);
                break;
            }
        }
        Ok(())
    }

    pub fn solicitudes(&self) -> Result<Vec<Solicitud>, String> {
        let _guardia = self.bloquear()?;
        Ok(self
            .puntos(crate::ahora())?
            .into_iter()
            .filter(|p| p.corrida.estado == Estado::EsperaAprobacion)
            .filter_map(|p| p.corrida.solicitud)
            .collect())
    }

    fn actualizar_punto(&self, p: &Punto) -> Result<(), String> {
        self.guardar_punto_interno(&p.automatizacion, &p.corrida)?;
        self.actualizar_corrida(&p.corrida)
    }

    pub fn aprobar(
        &self,
        id: &str,
        firma: &str,
        ahora: i64,
    ) -> Result<(Automatizacion, Corrida), String> {
        let _guardia = self.bloquear()?;
        let mut p = self
            .puntos(ahora)?
            .into_iter()
            .find(|p| {
                p.corrida.estado == Estado::EsperaAprobacion
                    && p.corrida.solicitud.as_ref().is_some_and(|s| s.id == id)
            })
            .ok_or("La solicitud ya no está disponible.")?;
        self.buscar(&p.automatizacion.id)?;
        if !self.leer_corridas(&p.automatizacion.id)?.iter().any(|c| {
            c.id == p.corrida.id
                && c.estado == Estado::EsperaAprobacion
                && c.solicitud
                    .as_ref()
                    .is_some_and(|s| s.id == id && p.corrida.solicitud.as_ref() == Some(s))
        }) {
            return Err("La solicitud todavía no está disponible.".into());
        }
        let solicitud = p.corrida.solicitud.clone().unwrap();
        if ahora.saturating_sub(solicitud.fecha) >= VIGENCIA {
            self.finalizar_punto(&mut p, Estado::Rechazada, ahora, "La solicitud venció.")?;
            return Err("La solicitud venció.".into());
        }
        if !solicitud.coincide(firma) {
            return Err("La huella de la solicitud no coincide.".into());
        }
        let indice = p
            .corrida
            .pasos
            .iter()
            .position(|r| {
                format!("{}{}", r.ruta, r.id) == solicitud.ruta
                    && r.estado == Estado::EsperaAprobacion
            })
            .ok_or("No se encontró el paso de la solicitud.")?;
        p.corrida.revision += 1;
        p.corrida.estado = Estado::Ejecutando;
        p.corrida.pasos[indice].estado = Estado::Ejecutando;
        self.actualizar_punto(&p)?;
        // Se registra antes de escribir para cubrir también el cierre inmediatamente posterior.
        let accion = &solicitud.accion;
        let resultado = self
            .recordar_escritura(&accion.destino, &accion.contenido)
            .and_then(|anterior| {
                let resultado = accion.ejecutar();
                if resultado
                    .as_ref()
                    .is_err_and(|e| e != crate::cambios::ESCRITURA_INCIERTA)
                {
                    self.restaurar_escritura(&accion.destino, anterior)?;
                }
                resultado
            });
        let paso = &mut p.corrida.pasos[indice];
        paso.fin = Some(ahora);
        match resultado {
            Ok(()) => {
                let _ = self.confirmar_escritura(&accion.destino);
                paso.estado = Estado::Lista;
                paso.salida = Some(accion.destino.to_string_lossy().into_owned());
                paso.salida_json = Some(serde_json::json!({"ruta": accion.destino}));
                paso.entrada = serde_json::to_string(accion).map_err(|e| e.to_string())?;
                p.corrida.revision += 1;
                p.corrida.estado = Estado::Corriendo;
                p.corrida.reanudada = true;
                p.corrida.solicitud = None;
                self.actualizar_punto(&p)?;
                Ok((p.automatizacion, p.corrida))
            }
            Err(error) => {
                if seguir_si_falla(&p.automatizacion.pasos, &paso.id) {
                    paso.estado = Estado::Error;
                    paso.error = Some(error);
                    p.corrida.revision += 1;
                    p.corrida.estado = Estado::Corriendo;
                    p.corrida.reanudada = true;
                    p.corrida.solicitud = None;
                    self.actualizar_punto(&p)?;
                    Ok((p.automatizacion, p.corrida))
                } else {
                    self.finalizar_punto(&mut p, Estado::Error, ahora, &error)?;
                    Err(error)
                }
            }
        }
    }

    fn finalizar_punto(
        &self,
        p: &mut Punto,
        estado: Estado,
        ahora: i64,
        mensaje: &str,
    ) -> Result<(), String> {
        cerrar_corrida(&mut p.corrida, estado, ahora, mensaje);
        self.actualizar_punto(p)?;
        fs::remove_file(self.ruta_punto(&p.corrida.id)?).map_err(|e| e.to_string())
    }

    pub fn rechazar(&self, id: &str, ahora: i64) -> Result<Corrida, String> {
        let _guardia = self.bloquear()?;
        let mut p = self
            .puntos(ahora)?
            .into_iter()
            .find(|p| {
                p.corrida.estado == Estado::EsperaAprobacion
                    && p.corrida.solicitud.as_ref().is_some_and(|s| s.id == id)
            })
            .ok_or("La solicitud ya no está disponible.")?;
        self.finalizar_punto(&mut p, Estado::Rechazada, ahora, "Rechazaste la solicitud.")?;
        Ok(p.corrida)
    }

    pub fn cancelar_espera(&self, id: &str, ahora: i64) -> Result<Corrida, String> {
        let _guardia = self.bloquear()?;
        let mut p = self
            .puntos(ahora)?
            .into_iter()
            .find(|p| p.corrida.id == id && p.corrida.estado == Estado::EsperaAprobacion)
            .ok_or("No se encontró la corrida activa.")?;
        self.finalizar_punto(&mut p, Estado::Cancelada, ahora, "La corrida se canceló.")?;
        Ok(p.corrida)
    }

    pub(crate) fn anular_esperas(&self, id: &str, ahora: i64) -> Result<(), String> {
        for mut p in self.puntos(ahora)?.into_iter().filter(|p| {
            p.automatizacion.id == id
                && matches!(
                    p.corrida.estado,
                    Estado::EsperaAprobacion | Estado::Corriendo
                )
        }) {
            self.finalizar_punto(
                &mut p,
                Estado::Cancelada,
                ahora,
                "La automatización se borró.",
            )?;
        }
        Ok(())
    }

    pub fn vencer(&self, ahora: i64) -> Result<Vec<Corrida>, String> {
        let _guardia = self.bloquear()?;
        let mut cambios = Vec::new();
        for mut p in self.puntos(ahora)?.into_iter().filter(|p| {
            p.corrida.estado == Estado::EsperaAprobacion
                && p.corrida
                    .solicitud
                    .as_ref()
                    .is_some_and(|s| ahora.saturating_sub(s.fecha) >= VIGENCIA)
        }) {
            match self.finalizar_punto(&mut p, Estado::Rechazada, ahora, "La solicitud venció.") {
                Ok(()) => cambios.push(p.corrida),
                Err(e) => (self.registrar_aviso)(&e),
            }
        }
        cambios.extend(std::mem::take(
            &mut *self
                .puntos_cerrados
                .lock()
                .unwrap_or_else(|e| e.into_inner()),
        ));
        Ok(cambios)
    }

    pub fn recuperar_puntos(&self, ahora: i64) -> Result<Vec<(Automatizacion, Corrida)>, String> {
        let _guardia = self.bloquear()?;
        self.recuperar_puntos_interno(ahora)
    }

    pub(crate) fn recuperar_puntos_interno(
        &self,
        ahora: i64,
    ) -> Result<Vec<(Automatizacion, Corrida)>, String> {
        let mut trabajos = Vec::new();
        for p in self.puntos(ahora)? {
            let id = p.corrida.id.clone();
            match self.recuperar_punto(p, ahora) {
                Ok(Some(p)) => trabajos.push((p.automatizacion, p.corrida)),
                Ok(None) => {}
                Err(e) => {
                    (self.registrar_aviso)(&format!("No se pudo recuperar el punto {id:?}: {e}"))
                }
            }
        }
        Ok(trabajos)
    }

    fn recuperar_punto(&self, mut p: Punto, ahora: i64) -> Result<Option<Punto>, String> {
        // Si el historial final se guardó antes de que se borrara el punto,
        // la corrida terminó y ese punto ya no debe volver a la cola.
        if self.leer_corridas(&p.automatizacion.id)?.iter().any(|c| {
            c.id == p.corrida.id
                && c.revision >= p.corrida.revision
                && !matches!(
                    c.estado,
                    Estado::Corriendo | Estado::EsperaAprobacion | Estado::Ejecutando
                )
        }) {
            fs::remove_file(self.ruta_punto(&p.corrida.id)?).map_err(|e| e.to_string())?;
            return Ok(None);
        }
        match p.corrida.estado {
            Estado::Ejecutando => {
                self.finalizar_punto(&mut p, Estado::Error, ahora, "No sabemos si se hizo.")?
            }
            Estado::Corriendo => {
                self.actualizar_corrida(&p.corrida)?;
                return Ok(Some(p));
            }
            Estado::EsperaAprobacion => {
                if p.corrida
                    .solicitud
                    .as_ref()
                    .is_some_and(|s| ahora.saturating_sub(s.fecha) >= VIGENCIA)
                {
                    self.finalizar_punto(&mut p, Estado::Rechazada, ahora, "La solicitud venció.")?;
                } else {
                    self.actualizar_corrida(&p.corrida)?;
                }
            }
            _ => {
                if self
                    .leer_corridas(&p.automatizacion.id)?
                    .iter()
                    .any(|c| c.id == p.corrida.id)
                {
                    self.actualizar_corrida(&p.corrida)?;
                }
                fs::remove_file(self.ruta_punto(&p.corrida.id)?).map_err(|e| e.to_string())?;
            }
        }
        Ok(None)
    }

    fn recordar_escritura(
        &self,
        destino: &Path,
        contenido: &str,
    ) -> Result<Option<Escritura>, String> {
        let ruta = self.directorio.join(".escrituras");
        let mut escrituras: BTreeMap<String, Escritura> = leer(&ruta)?;
        let anterior = escrituras.insert(
            destino.to_string_lossy().into_owned(),
            Escritura {
                huella: huella(contenido.as_bytes()),
                fecha: None,
            },
        );
        escribir(&ruta, &escrituras)?;
        Ok(anterior)
    }

    fn restaurar_escritura(
        &self,
        destino: &Path,
        anterior: Option<Escritura>,
    ) -> Result<(), String> {
        let ruta = self.directorio.join(".escrituras");
        let mut escrituras: BTreeMap<String, Escritura> = leer(&ruta)?;
        let clave = destino.to_string_lossy().into_owned();
        if let Some(anterior) = anterior {
            escrituras.insert(clave, anterior);
        } else {
            escrituras.remove(&clave);
        }
        escribir(&ruta, &escrituras)
    }

    fn confirmar_escritura(&self, destino: &Path) -> Result<(), String> {
        let ruta = self.directorio.join(".escrituras");
        let mut escrituras: BTreeMap<String, Escritura> = leer(&ruta)?;
        if let Some(mut escritura) = escrituras.remove(destino.to_string_lossy().as_ref()) {
            escritura.fecha = fs::metadata(destino).and_then(|m| m.modified()).ok();
            let real = fs::canonicalize(destino).unwrap_or_else(|_| destino.to_owned());
            escrituras.insert(real.to_string_lossy().into_owned(), escritura);
        }
        escribir(&ruta, &escrituras)
    }

    pub(crate) fn escritura_propia(&self, destino: &str) -> Result<bool, String> {
        let ruta = self.directorio.join(".escrituras");
        let mut escrituras: BTreeMap<String, Escritura> = leer(&ruta)?;
        let clave = if escrituras.contains_key(destino) {
            destino.to_owned()
        } else {
            // Después de un cierre entre la escritura y la actualización de la
            // foto, el nombre guardado puede tener otra representación en el disco.
            let Some(clave) = escrituras.iter().find_map(|(k, v)| {
                (v.fecha.is_none() && fs::canonicalize(k).is_ok_and(|p| p == Path::new(destino)))
                    .then(|| k.clone())
            }) else {
                return Ok(false);
            };
            clave
        };
        let escritura = &escrituras[&clave];
        if fs::metadata(destino).is_ok_and(|m| {
            m.len() <= 256 * 1024 && escritura.fecha.is_none_or(|f| m.modified().ok() == Some(f))
        }) && fs::read(destino).is_ok_and(|bytes| huella(&bytes) == escritura.huella)
        {
            return Ok(true);
        }
        escrituras.remove(&clave);
        escribir(&ruta, &escrituras)?;
        Ok(false)
    }
}

fn seguir_si_falla(pasos: &[crate::Paso], id: &str) -> bool {
    buscar_fallo(pasos, id).unwrap_or(false)
}

fn buscar_fallo(pasos: &[crate::Paso], id: &str) -> Option<bool> {
    pasos.iter().enumerate().find_map(|(i, p)| {
        let seguir = p.fallos().si_falla == crate::SiFalla::Seguir;
        if p.id(i) == id {
            return Some(seguir);
        }
        let interno = match p {
            crate::Paso::Condicion { si, no, .. } => {
                buscar_fallo(si, id).or_else(|| buscar_fallo(no, id))
            }
            crate::Paso::Repetir { pasos, .. } => buscar_fallo(pasos, id),
            _ => None,
        };
        interno.map(|v| seguir || v)
    })
}

fn cerrar_corrida(c: &mut Corrida, estado: Estado, ahora: i64, mensaje: &str) {
    c.revision += 1;
    c.estado = estado;
    c.fin = Some(ahora.max(c.inicio));
    c.error = Some(mensaje.into());
    c.solicitud = None;
    for paso in &mut c.pasos {
        if matches!(
            paso.estado,
            Estado::EsperaAprobacion | Estado::Corriendo | Estado::Ejecutando
        ) {
            paso.estado = estado;
            paso.fin = Some(ahora.max(c.inicio));
            paso.error = Some(mensaje.into());
        }
    }
}

fn punto_valido(id: &str, p: &Punto) -> bool {
    crate::validar_id(id).is_ok()
        && p.corrida.id == id
        && p.corrida.automatizacion_id == p.automatizacion.id
        && crate::validar_id(&p.automatizacion.id).is_ok()
        && (p.corrida.estado != Estado::EsperaAprobacion
            || p.corrida.solicitud.as_ref().is_some_and(|s| {
                s.corrida_id == id
                    && s.automatizacion_id == p.automatizacion.id
                    && s.coincide(&s.huella)
                    && p.corrida.pasos.iter().any(|paso| {
                        paso.estado == Estado::EsperaAprobacion
                            && format!("{}{}", paso.ruta, paso.id) == s.ruta
                    })
            }))
}
