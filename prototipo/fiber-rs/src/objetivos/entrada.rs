use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use crate::contracts::sha256_hex;
use crate::mission::{validar_manifiesto, ManifiestoMision, MISSION_IMPLEMENTERS};
use super::*;

impl NuevoObjetivo {
    /// Valida exhaustivamente la solicitud de creación de un objetivo.
    pub fn validar(&self) -> Result<(), String> {
        self.politica.destrabador.validar()?;
        if let Some(id) = &self.cuenta_codex { crate::cuentas_agente::validar_id(id)?; }
        if let Some(id) = &self.cuenta_claude { crate::cuentas_agente::validar_id(id)?; }
        if let Some(id) = &self.cuenta_agy { crate::cuentas_agente::validar_id(id)?; }
        uuid::Uuid::parse_str(&self.solicitud_id)
            .map_err(|_| "El parámetro 'solicitud_id' debe ser un UUID válido")?;

        let tit = self.titulo.trim();
        if tit.is_empty() || tit.chars().count() > 200 {
            return Err("El título del objetivo debe tener entre 1 y 200 caracteres".into());
        }

        if self.politica.intentos_totales == 0 {
            return Err("La política debe permitir al menos 1 intento total".into());
        }
        if self.politica.intentos_por_agente == 0
            || self.politica.intentos_por_agente > self.politica.intentos_totales
        {
            return Err(
                "Los intentos por agente deben ser mayores a 0 y no exceder los intentos totales"
                    .into(),
            );
        }
        if self.politica.estancamiento == 0 {
            return Err("El umbral de estancamiento debe ser al menos 1".into());
        }
        if self.politica.max_fases_por_corrida == Some(0) {
            return Err("max_fases_por_corrida debe ser mayor que 0".into());
        }
        if !(1..=4).contains(&self.politica.concurrencia_maxima_fases) {
            return Err("concurrencia_maxima_fases debe ser un entero entre 1 y 4".into());
        }

        if self.tareas.is_empty() || self.tareas.len() > 50 {
            return Err("El objetivo debe tener entre 1 y 50 tareas".into());
        }

        let mut ids_vistos = HashSet::new();
        for t in &self.tareas {
            if let Some(id) = &t.cuenta {
                crate::cuentas_agente::validar_id(id)?;
            }
            let tid = t.id.trim();
            if tid.is_empty() || tid.len() > 64 {
                return Err("El id de cada tarea debe tener entre 1 y 64 caracteres".into());
            }
            if !tid.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                return Err(format!(
                    "El id de tarea '{tid}' contiene caracteres inválidos (solo alfanuméricos, guion y guion bajo)"
                ));
            }
            if !ids_vistos.insert(t.id.clone()) {
                return Err(format!("Id de tarea duplicado: '{}'", t.id));
            }
            if t.criterio.trim().is_empty() || t.criterio.chars().count() > 2000 {
                return Err(format!(
                    "El criterio de la tarea '{}' debe tener entre 1 y 2000 caracteres",
                    t.id
                ));
            }
            if t.variantes.is_empty() {
                return Err(format!("La tarea '{}' debe tener al menos una variante", t.id));
            }

            // Validar manifiesto de cada variante con el validador oficial S0 de fiber-rs
            let mut manifiestos_validados = Vec::new();
            for v in &t.variantes {
                if !MISSION_IMPLEMENTERS.contains(&v.agente.as_str()) {
                    return Err(format!(
                        "La tarea '{}' especifica un agente no soportado '{}'",
                        t.id, v.agente
                    ));
                }
                let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone())
                    .map_err(|e| format!("Manifiesto inválido en tarea '{}': {e}", t.id))?;
                validar_manifiesto(&m)
                    .map_err(|e| format!("Error en manifiesto de tarea '{}': {e}", t.id))?;
                if m.budget.as_ref().and_then(|b| b.max_repairs).unwrap_or(0) > self.politica.permisos.map(|p| p.limites().0).unwrap_or(0) {
                    return Err(format!(
                        "La tarea '{}' supera las reparaciones internas admitidas por su política de permisos",
                        t.id
                    ));
                }
                manifiestos_validados.push(m);
            }

            // Excluir archivos de aceptación del alcance de escritura
            for arch in &t.archivos_aceptacion {
                for m in &manifiestos_validados {
                    if crate::scope_audit::ruta_autorizada(arch, &m.authorized_files)
                        || m.assignments.iter().any(|a| crate::scope_audit::ruta_autorizada(arch, &a.write_scope))
                    {
                        return Err(format!(
                            "El archivo de aceptación '{arch}' no puede estar en el alcance de escritura de la tarea '{}'",
                            t.id
                        ));
                    }
                }
            }

            // Las variantes deben coincidir en proyecto, objetivo y presupuesto base
            let m0 = &manifiestos_validados[0];
            for m in &manifiestos_validados[1..] {
                if m.project != m0.project
                    || m.objective != m0.objective
                    || m.authorized_files != m0.authorized_files
                {
                    return Err(format!(
                        "Las variantes de la tarea '{}' solo pueden diferir en el implementador",
                        t.id
                    ));
                }
            }
        }

        // Validación de dependencias y detección de ciclos (Kahn / orden topológico)
        let mut in_degree: HashMap<&str, usize> = HashMap::new();
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
        for t in &self.tareas {
            in_degree.insert(&t.id, 0);
            adj.insert(&t.id, Vec::new());
        }
        for t in &self.tareas {
            for dep in &t.depende_de {
                if !in_degree.contains_key(dep.as_str()) {
                    return Err(format!(
                        "La tarea '{}' depende de '{}' que no existe en el objetivo",
                        t.id, dep
                    ));
                }
                if dep == &t.id {
                    return Err(format!("La tarea '{}' no puede depender de sí misma", t.id));
                }
                adj.get_mut(dep.as_str()).unwrap().push(&t.id);
                *in_degree.get_mut(t.id.as_str()).unwrap() += 1;
            }
        }

        let mut queue = VecDeque::new();
        for (&id, &deg) in &in_degree {
            if deg == 0 {
                queue.push_back(id);
            }
        }

        let mut visitados = 0;
        while let Some(u) = queue.pop_front() {
            visitados += 1;
            if let Some(vecinos) = adj.get(u) {
                for &v in vecinos {
                    let deg = in_degree.get_mut(v).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(v);
                    }
                }
            }
        }

        if visitados != self.tareas.len() {
            return Err("Las dependencias entre tareas contienen un ciclo o son inválidas".into());
        }

        // Exigir que las dependencias aparezcan antes en la lista para claridad operativa
        let mut vistos_en_orden = BTreeSet::new();
        for t in &self.tareas {
            for dep in &t.depende_de {
                if !vistos_en_orden.contains(dep) {
                    return Err(format!(
                        "La tarea '{}' debe aparecer después de su dependencia '{}'",
                        t.id, dep
                    ));
                }
            }
            vistos_en_orden.insert(t.id.clone());
        }

        Ok(())
    }

    /// Construye la entidad de objetivo persistente a partir de la entrada validada.
    pub fn construir(self) -> Objetivo {
        let canonical_str =
            serde_json::to_string(&self).expect("NuevoObjetivo debe ser serializable a JSON");
        let firma_solicitud = sha256_hex(&canonical_str);
        let ahora_rfc3339 = tiempo_actual_rfc3339();

        Objetivo {
            mensajes: Vec::new(),
            cuenta_codex: self.cuenta_codex,
            cuenta_claude: self.cuenta_claude,
            cuenta_agy: self.cuenta_agy,
            id: self.solicitud_id,
            firma_solicitud,
            titulo: self.titulo,
            politica: self.politica,
            pausado: true,
            cancelado: false,
            creado_en: ahora_rfc3339,
            invocaciones_reservadas: 0,
            invocaciones_cierre: 0,
            vencido: false,
            revision_plan: 0,
            observaciones_host: Vec::new(),
            tareas: self.tareas.into_iter().map(Tarea::nueva).collect(),
            avisos: Vec::new(),
            fases_verificadas_corrida: 0,
        }
    }
}

