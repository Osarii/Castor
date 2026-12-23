use crate::json::{archivos, danado, escribir, leer, ruta};
use crate::{
    Automatizacion, Corrida, EntradaAutomatizacion, Estado, Motivo, horario::proxima_desde,
    recortar_resumen, validar_id, vencidas,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};
use uuid::Uuid;

const MAX_AUTOMATIZACIONES: usize = 50;
const MAX_CORRIDAS: usize = 50;
const CORRIDA_ACTIVA: &str = "Espera a que termine o cancela la corrida.";

pub struct Almacen {
    pub(crate) directorio: PathBuf,
    mutaciones: Mutex<()>,
    pub(crate) puntos_cerrados: Mutex<Vec<Corrida>>,
    pub(crate) registrar_aviso: fn(&str),
}

#[derive(Deserialize, Serialize)]
struct Traslado {
    origen: String,
    automatizacion: Automatizacion,
}

impl Almacen {
    pub fn nuevo(datos: &Path) -> Self {
        Self {
            directorio: datos.join("automatizaciones"),
            mutaciones: Mutex::new(()),
            puntos_cerrados: Mutex::default(),
            registrar_aviso: |mensaje| eprintln!("{mensaje}"),
        }
    }

    pub fn con_registro(mut self, registrar_aviso: fn(&str)) -> Self {
        self.registrar_aviso = registrar_aviso;
        self
    }

    pub(crate) fn bloquear(&self) -> Result<MutexGuard<'_, ()>, String> {
        let guardia = self
            .mutaciones
            .lock()
            .map_err(|_| "No se pudo bloquear el almacén de automatizaciones.")?;
        let ruta = self.directorio.join(".traslado");
        if let Some(traslado) = leer(&ruta)? {
            self.aplicar_traslado(&traslado)?;
            fs::remove_file(ruta)
                .map_err(|_| "No se pudo cerrar el traslado de la automatización.")?;
        }
        Ok(guardia)
    }

    fn aplicar_traslado(&self, traslado: &Traslado) -> Result<(), String> {
        let a = &traslado.automatizacion;
        validar_id(&a.id)?;
        if traslado.origen == a.proyecto_id {
            return Err("El traslado de la automatización tiene un proyecto inválido.".into());
        }
        let mut origen = self.proyecto(&traslado.origen)?;
        let mut destino = self.proyecto(&a.proyecto_id)?;
        if !destino.iter().any(|actual| actual.id == a.id) {
            if destino.len() >= MAX_AUTOMATIZACIONES {
                return Err("Cada proyecto puede tener hasta 50 automatizaciones.".into());
            }
            destino.push(a.clone());
            self.escribir_proyecto(&self.ruta_proyecto(&a.proyecto_id)?, &destino)?;
        }
        let cantidad = origen.len();
        origen.retain(|actual| actual.id != a.id);
        if origen.len() != cantidad {
            self.escribir_proyecto(&self.ruta_proyecto(&traslado.origen)?, &origen)?;
        }
        Ok(())
    }

    fn ruta_proyecto(&self, id: &str) -> Result<PathBuf, String> {
        ruta(&self.directorio, id)
    }

    pub(crate) fn ruta_foto(&self, id: &str) -> Result<PathBuf, String> {
        ruta(&self.directorio.join("disparadores"), id)
    }

    pub(crate) fn insertar_corrida(
        &self,
        a: &Automatizacion,
        corrida: &Corrida,
    ) -> Result<(), String> {
        let mut lista = self.leer_corridas(&a.id)?;
        lista.insert(0, corrida.clone());
        conservar_corridas(&mut lista);
        escribir(&self.ruta_corridas(&a.id)?, &lista)
    }

    fn ruta_corridas(&self, id: &str) -> Result<PathBuf, String> {
        ruta(&self.directorio.join("corridas"), id)
    }

    fn proyecto(&self, id: &str) -> Result<Vec<Automatizacion>, String> {
        let ruta = self.ruta_proyecto(id)?;
        let valores: Vec<serde_json::Value> = leer(&ruta)?;
        let mut entradas = Vec::new();
        for valor in valores {
            let conocido = |v: &serde_json::Value, tipos: &[&str]| {
                v["tipo"].as_str().is_some_and(|t| tipos.contains(&t))
            };
            if !conocido(
                &valor["disparador"],
                &[
                    "manual",
                    "diario",
                    "semanal",
                    "intervalo",
                    "carpeta",
                    "fase",
                ],
            ) {
                continue;
            }
            let mut a: Automatizacion = serde_json::from_value(valor).map_err(|_| danado(&ruta))?;
            crate::Paso::normalizar(&mut a.pasos);
            entradas.push(a);
        }
        if entradas
            .iter()
            .any(|a| a.proyecto_id != id || validar_id(&a.id).is_err())
        {
            return Err(danado(&ruta));
        }
        Ok(entradas)
    }

    fn escribir_proyecto(&self, ruta: &Path, lista: &[Automatizacion]) -> Result<(), String> {
        // Una versión futura puede dejar tipos que esta app todavía no entiende.
        // Se mantienen intactos aunque se edite otra automatización del proyecto.
        let anteriores: Vec<serde_json::Value> = leer(ruta)?;
        let mut valores: Vec<serde_json::Value> = anteriores
            .into_iter()
            .filter(|v| serde_json::from_value::<Automatizacion>(v.clone()).is_err())
            .collect();
        for a in lista {
            valores.push(
                serde_json::to_value(a).map_err(|_| "No se pudo guardar la automatización.")?,
            );
        }
        escribir(ruta, &valores)
    }

    pub fn proyectos(&self) -> Result<Vec<String>, String> {
        archivos(&self.directorio)
    }

    pub fn listar(&self, proyecto: Option<&str>) -> Result<Vec<Automatizacion>, String> {
        let _guardia = self.bloquear()?;
        match proyecto {
            Some(id) => self.proyecto(id),
            None => self
                .proyectos()?
                .iter()
                .try_fold(Vec::new(), |mut lista, id| {
                    lista.extend(self.proyecto(id)?);
                    Ok(lista)
                }),
        }
    }

    pub(crate) fn buscar(&self, id: &str) -> Result<(String, Vec<Automatizacion>, usize), String> {
        validar_id(id)?;
        let mut error = None;
        for proyecto in self.proyectos()? {
            match self.proyecto(&proyecto) {
                Ok(entradas) => {
                    if let Some(i) = entradas.iter().position(|a| a.id == id) {
                        return Ok((proyecto, entradas, i));
                    }
                }
                Err(causa) => error = Some(causa),
            }
        }
        Err(error.unwrap_or_else(|| "No se encontró la automatización.".into()))
    }

    pub fn guardar(
        &self,
        mut entrada: EntradaAutomatizacion,
        ahora: i64,
    ) -> Result<Automatizacion, String> {
        crate::Paso::normalizar(&mut entrada.pasos);
        entrada.validar()?;
        let _guardia = self.bloquear()?;
        let anterior = entrada
            .id
            .as_deref()
            .map(|id| self.buscar(id))
            .transpose()?;
        let creada = anterior
            .as_ref()
            .map_or(ahora, |(_, lista, i)| lista[*i].creada);
        let proxima = proxima_desde(&entrada.disparador, ahora);
        let automatizacion = Automatizacion {
            id: entrada.id.unwrap_or_else(|| Uuid::new_v4().to_string()),
            proyecto_id: entrada.proyecto_id,
            nombre: entrada.nombre,
            disparador: entrada.disparador,
            pasos: entrada.pasos,
            salida: entrada.salida,
            pausada: entrada.pausada,
            creada,
            proxima,
        };
        let destino = self.ruta_proyecto(&automatizacion.proyecto_id)?;
        match anterior {
            Some((proyecto, mut lista, i)) if proyecto == automatizacion.proyecto_id => {
                lista[i] = automatizacion.clone();
                self.escribir_proyecto(&destino, &lista)?;
            }
            Some((origen, _, _)) => {
                if self.proyecto(&automatizacion.proyecto_id)?.len() >= MAX_AUTOMATIZACIONES {
                    return Err("Cada proyecto puede tener hasta 50 automatizaciones.".into());
                }
                self.comprobar_inactiva(&automatizacion.id)?;
                let traslado = Traslado {
                    origen,
                    automatizacion: automatizacion.clone(),
                };
                let ruta = self.directorio.join(".traslado");
                escribir(&ruta, &Some(&traslado))?;
                self.aplicar_traslado(&traslado)?;
                fs::remove_file(ruta)
                    .map_err(|_| "No se pudo cerrar el traslado de la automatización.")?;
            }
            None => {
                let mut lista = self.proyecto(&automatizacion.proyecto_id)?;
                if lista.len() >= MAX_AUTOMATIZACIONES {
                    return Err("Cada proyecto puede tener hasta 50 automatizaciones.".into());
                }
                lista.push(automatizacion.clone());
                self.escribir_proyecto(&destino, &lista)?;
            }
        }
        self.reiniciar_disparador(&automatizacion.id)?;
        Ok(automatizacion)
    }

    pub fn borrar(&self, id: &str) -> Result<(), String> {
        let _guardia = self.bloquear()?;
        let (proyecto, mut lista, i) = self.buscar(id)?;
        self.comprobar_inactiva(id)?;
        self.anular_esperas(id, crate::ahora())?;
        lista.remove(i);
        self.escribir_proyecto(&self.ruta_proyecto(&proyecto)?, &lista)
    }

    pub fn pausar(&self, id: &str, pausada: bool, ahora: i64) -> Result<Automatizacion, String> {
        let _guardia = self.bloquear()?;
        let (proyecto, mut lista, i) = self.buscar(id)?;
        if lista[i].pausada != pausada {
            let a = &mut lista[i];
            self.reiniciar_disparador(id)?;
            a.pausada = pausada;
            if !pausada {
                a.proxima = proxima_desde(&a.disparador, ahora);
            }
            self.escribir_proyecto(&self.ruta_proyecto(&proyecto)?, &lista)?;
        }
        Ok(lista.swap_remove(i))
    }

    pub(crate) fn leer_corridas(&self, id: &str) -> Result<Vec<Corrida>, String> {
        let ruta = self.ruta_corridas(id)?;
        let lista: Vec<Corrida> = leer(&ruta)?;
        if lista.iter().any(|c| {
            c.automatizacion_id != id
                || validar_id(&c.id).is_err()
                || validar_id(&c.proyecto_id).is_err()
        }) {
            return Err(danado(&ruta));
        }
        Ok(lista)
    }

    pub fn corridas(&self, id: &str) -> Result<Vec<Corrida>, String> {
        let _guardia = self.bloquear()?;
        self.leer_corridas(id)
    }

    fn comprobar_inactiva(&self, id: &str) -> Result<(), String> {
        if self
            .leer_corridas(id)?
            .iter()
            .any(|c| c.estado == Estado::Corriendo)
        {
            return Err(CORRIDA_ACTIVA.into());
        }
        Ok(())
    }

    pub fn iniciar_manual(
        &self,
        id: &str,
        ahora: i64,
    ) -> Result<(Automatizacion, Corrida), String> {
        let _guardia = self.bloquear()?;
        let (_, mut lista, i) = self.buscar(id)?;
        self.comprobar_inactiva(id)?;
        let automatizacion = lista.swap_remove(i);
        if limite_esperas(&self.leer_corridas(id)?) {
            return Err("Ya hay cinco corridas esperando aprobación.".into());
        }
        let corrida = self.registrar(
            &automatizacion,
            Motivo::Manual,
            ahora,
            self.leer_corridas(id)?,
        )?;
        Ok((automatizacion, corrida))
    }

    pub fn iniciar_programada(
        &self,
        proyecto: &str,
        id: &str,
        ahora: i64,
    ) -> Result<Option<(Automatizacion, Corrida, Option<String>)>, String> {
        let _guardia = self.bloquear()?;
        let mut lista = self.proyecto(proyecto)?;
        let Some(i) = lista.iter().position(|a| a.id == id) else {
            return Ok(None);
        };
        let a = &mut lista[i];
        let Some((_, motivo)) = vencidas(std::slice::from_ref(a), ahora).pop() else {
            return Ok(None);
        };
        let corridas = self.leer_corridas(id)?;
        // La corrida se guarda primero. Si un cierre interrumpe el segundo guardado,
        // el historial permite avanzar el horario sin repetir esa ocurrencia.
        if let Some(c) = corridas
            .iter()
            .find(|c| c.motivo != Motivo::Manual && a.proxima.is_some_and(|p| c.inicio >= p))
        {
            a.proxima = proxima_desde(&a.disparador, c.inicio);
            self.escribir_proyecto(&self.ruta_proyecto(proyecto)?, &lista)?;
            return Ok(None);
        }
        if limite_esperas(&corridas) || corridas.iter().any(|c| c.estado == Estado::Corriendo) {
            return Ok(None);
        }
        let corrida = self.registrar(a, motivo, ahora, corridas)?;
        a.proxima = proxima_desde(&a.disparador, ahora);
        let automatizacion = a.clone();
        let error = self
            .escribir_proyecto(&self.ruta_proyecto(proyecto)?, &lista)
            .err();
        Ok(Some((automatizacion, corrida, error)))
    }

    fn registrar(
        &self,
        a: &Automatizacion,
        motivo: Motivo,
        ahora: i64,
        mut lista: Vec<Corrida>,
    ) -> Result<Corrida, String> {
        let corrida = Corrida::nueva(a, motivo, ahora);
        lista.insert(0, corrida.clone());
        conservar_corridas(&mut lista);
        escribir(&self.ruta_corridas(&a.id)?, &lista)?;
        Ok(corrida)
    }

    pub fn terminar(&self, corrida: Corrida) -> Result<(), String> {
        let _guardia = self.bloquear()?;
        if !self
            .leer_corridas(&corrida.automatizacion_id)?
            .iter()
            .any(|c| c.id == corrida.id && c.estado == Estado::Corriendo)
        {
            return Err("No se encontró la corrida activa.".into());
        }
        self.actualizar_corrida(&corrida)
    }

    pub(crate) fn actualizar_corrida(&self, corrida: &Corrida) -> Result<(), String> {
        let mut corrida = corrida.clone();
        validar_id(&corrida.id)?;
        if let Some(resumen) = &mut corrida.resumen {
            recortar_resumen(resumen);
        }
        crate::acotar_corrida(&mut corrida);
        let mut lista = self.leer_corridas(&corrida.automatizacion_id)?;
        let anterior = lista
            .iter_mut()
            .find(|c| c.id == corrida.id)
            .ok_or("No se encontró la corrida activa.")?;
        let ruta = self.ruta_corridas(&corrida.automatizacion_id)?;
        *anterior = corrida;
        escribir(&ruta, &lista)
    }

    pub fn recuperar(&self, ahora: i64) -> Result<Vec<String>, String> {
        let _guardia = self.bloquear()?;
        let mut errores = Vec::new();
        if let Err(e) = self.recuperar_puntos_interno(ahora) {
            errores.push(e);
        }
        for id in archivos(&self.directorio.join("corridas"))? {
            let resultado = (|| {
                let mut lista = self.leer_corridas(&id)?;
                let mut cambio = false;
                for corrida in lista.iter_mut().filter(|c| c.estado == Estado::Corriendo) {
                    if self.ruta_punto(&corrida.id)?.exists() {
                        continue;
                    }
                    corrida.revision += 1;
                    corrida.estado = Estado::Error;
                    corrida.fin = Some(ahora.max(corrida.inicio));
                    corrida.error = Some("La app se cerró durante la corrida.".into());
                    for paso in corrida
                        .pasos
                        .iter_mut()
                        .filter(|p| p.estado == Estado::Corriendo)
                    {
                        paso.estado = Estado::Error;
                        paso.fin = corrida.fin;
                        paso.error = corrida.error.clone();
                    }
                    cambio = true;
                }
                if cambio {
                    escribir(&self.ruta_corridas(&id)?, &lista)?;
                }
                Ok::<_, String>(())
            })();
            if let Err(error) = resultado {
                errores.push(error);
            }
        }
        Ok(errores)
    }
}

pub(crate) fn limite_esperas(corridas: &[Corrida]) -> bool {
    corridas
        .iter()
        .filter(|c| c.estado == Estado::EsperaAprobacion)
        .count()
        >= 5
}
fn conservar_corridas(lista: &mut Vec<Corrida>) {
    while lista.len() > MAX_CORRIDAS {
        if let Some(i) = lista.iter().rposition(|c| {
            !matches!(
                c.estado,
                Estado::EsperaAprobacion | Estado::Corriendo | Estado::Ejecutando
            )
        }) {
            lista.remove(i);
        } else {
            break;
        }
    }
}
