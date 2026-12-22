use super::*;

/// Solo en macOS por ahora: es donde se puede fotografiar la vista.
pub(super) const NATIVA: bool = cfg!(target_os = "macos");

/// Quién muestra la página: el navegador propio, o el de fondo donde todavía no se puede.
pub(super) enum Motor {
    Cdp(ManagedBrowser),
    Nativa(nativa::VistaNativa),
}
impl Motor {
    pub(super) fn navegacion(&self) -> Arc<NavigationControl> {
        match self { Self::Cdp(b) => b.navigation.clone(), Self::Nativa(v) => v.navegacion.clone() }
    }
    /// La vista propia no gasta un proceso aparte: se cierra al salir de Diseño, no por tiempo.
    fn expired(&self, ahora: std::time::Instant) -> bool {
        matches!(self, Self::Cdp(b) if b.expired(ahora))
    }
    pub(super) fn inspect(&mut self, punto: Value) -> Result<Value, String> {
        match self { Self::Cdp(b) => b.get(true).inspect(punto), Self::Nativa(v) => v.inspect(&punto) }
    }
}

#[derive(Clone)]
pub(super) struct Session {
    pub(super) marco: nativa::Marco,
    pub(super) root: PathBuf,
    pub(super) preview_id: String,
    pub(super) generation: String,
    pub(super) cancel: CancellationToken,
    pub(super) page: Option<Arc<Snapshot>>,
    pub(super) pending_capture: Option<Arc<Snapshot>>,
    pub(super) dynamic: bool,
    pub(super) browser: Option<Arc<Mutex<Motor>>>,
    pub(super) navigation: Option<Arc<NavigationControl>>,
    pub(super) static_server: Arc<Mutex<Option<StaticServer>>>,
    pub(super) server: Arc<Mutex<Option<DevServer>>>,
    pub(super) agent: Arc<Mutex<Option<crate::design_agent::AgentRun>>>,
}

impl Session {
    pub(super) fn nativa(&self) -> bool { self.dynamic && NATIVA }
    pub(super) fn static_url(&self, enabled: bool, landing: Option<&str>) -> Result<Option<String>, String> {
        let mut server = self.static_server.lock().map_err(|e| e.to_string())?;
        if !enabled { server.take(); return Ok(None); }
        if server.is_none() { *server = Some(StaticServer::start(&self.root)?); }
        Ok(server.as_ref().map(|s| format!("{}{}", s.url, landing.unwrap_or("/"))))
    }

    pub(super) fn close_owned(&mut self, preview_id: &str) -> Option<Arc<Mutex<Motor>>> {
        if self.preview_id != preview_id { return None; }
        self.close_preview()
    }
    pub(super) fn close_preview(&mut self) -> Option<Arc<Mutex<Motor>>> {
        self.cancel.cancel();
        if let Some(navigation) = &self.navigation {
            navigation.cancel();
        }
        self.page = None;
        self.pending_capture = None;
        self.generation = uuid::Uuid::new_v4().to_string();
        self.static_server.lock().unwrap_or_else(|e| e.into_inner()).take();
        // Las misiones conservan su estado al cerrar la vista previa.
        self.browser.take()
    }
}
#[derive(Default, Clone)]
pub struct DesignState(
    pub(super) Arc<Mutex<HashMap<String, Session>>>,
    Arc<Mutex<std::collections::HashSet<String>>>,
);

pub(super) struct Opening {
    projects: Arc<Mutex<std::collections::HashSet<String>>>,
    project: String,
}

impl Drop for Opening {
    fn drop(&mut self) {
        self.projects.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.project);
    }
}

impl DesignState {
    pub(super) fn reserve_open(&self, project: &str) -> Result<Opening, String> {
        if !self.1.lock().map_err(|e| e.to_string())?.insert(project.to_owned()) {
            return Err("El proyecto ya se está abriendo".into());
        }
        Ok(Opening { projects: self.1.clone(), project: project.to_owned() })
    }
    pub fn close(&self) {
        let sessions = std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()));
        for session in sessions.values() {
            session.cancel.cancel();
            session.static_server.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(navigation) = &session.navigation {
                navigation.cancel();
            }
        }
        drop(sessions);
    }

    pub fn recoger_vistas(&self, app: &tauri::AppHandle) {
        let motores: Vec<_> = self.0.lock().unwrap_or_else(|e| e.into_inner()).values_mut()
            .filter(|s| s.nativa()).filter_map(Session::close_preview).collect();
        drop(motores);
        nativa::recoger(app);
    }
    pub fn expire(&self) {
        let mut expired = Vec::new();
        if let Ok(mut sessions) = self.0.try_lock() {
            let ids: Vec<_> = sessions
                .iter()
                .filter_map(|(id, s)| {
                    let browser = s.browser.as_ref()?;
                    if Arc::strong_count(browser) != 1 {
                        return None;
                    }
                    let idle = browser.try_lock().ok()?.expired(std::time::Instant::now());
                    let agent = s.agent.try_lock().ok()?;
                    let running = match agent.as_ref() {
                        Some(run) => run.result.try_lock().ok()?["status"] == "running",
                        None => false,
                    };
                    (idle && !running).then(|| id.clone())
                })
                .collect();
            for id in ids {
                if let Some(session) = sessions.get_mut(&id)
                    && let Some(browser) = session.close_preview()
                {
                    expired.push(browser);
                }
            }
        }
        drop(expired);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_is_exclusive_per_project_and_released_on_error() {
        let state = DesignState::default();
        let opening = state.reserve_open("a").unwrap();
        assert!(state.clone().reserve_open("a").is_err());
        assert!(state.reserve_open("b").is_ok());
        drop(opening);
        assert!(state.reserve_open("a").is_ok());
    }

    #[test]
    fn session_clones_share_captures_and_close_cancels_navigation() {
        let page: Snapshot = serde_json::from_value(json!({
            "session_id":"test", "url":"http://localhost", "title":"Prueba",
            "width":1000, "height":700, "elements":[], "paint":[], "capabilities":[],
            "screenshot":"captura"
        }))
        .unwrap();
        let state = DesignState::default();
        let session = Session {
            root: PathBuf::from("/tmp"),
            preview_id: "owner".into(),
            generation: "test".into(),
            cancel: CancellationToken::new(),
            page: Some(Arc::new(page)),
            pending_capture: None,
            dynamic: false,
            marco: Default::default(),
            browser: None,
            navigation: None,
            server: Arc::default(),
            static_server: Arc::default(),
            agent: Arc::default(),
        };
        let copy = session.clone();
        assert!(Arc::ptr_eq(
            session.page.as_ref().unwrap(),
            copy.page.as_ref().unwrap()
        ));
        let mut preview = session.clone();
        preview.close_owned("old-owner");
        assert!(preview.page.is_some());
        preview.close_preview();
        assert!(preview.page.is_none());
        assert!(Arc::ptr_eq(&preview.agent, &session.agent));
        assert!(Arc::ptr_eq(&preview.server, &session.server));
        assert_eq!(preview.dynamic, session.dynamic);
        state.0.lock().unwrap().insert("test".into(), session);
        state.close();
        assert!(state.0.lock().unwrap().is_empty());
        assert!(copy.cancel.is_cancelled());
        assert_eq!(copy.page.unwrap().screenshot.as_deref(), Some("captura"));
    }
}
