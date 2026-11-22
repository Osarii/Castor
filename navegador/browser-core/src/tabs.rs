//! Small in-memory tab session for the development browser.
use thiserror::Error;
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::{
    basic_page::{BasicPage, StaticPage},
    dom::Document,
    layout::Layout,
    navigation::{NavigationId, NavigationState},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabId(u64);

impl TabId {
    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug)]
pub enum HistoryAction {
    New,
    History(usize),
    Reload,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TabError {
    #[error("límite de pestañas alcanzado")]
    TooManyTabs,
    #[error("pestaña inexistente")]
    UnknownTab,
}

pub struct Tab {
    id: TabId,
    navigation: NavigationState,
    history: Vec<Url>,
    current: Option<usize>,
    title: String,
    text: String,
    layout: Option<Layout>,
    document: Option<Document>,
    status: String,
    loading: bool,
}

impl Tab {
    fn new(id: TabId) -> Self {
        Self {
            id,
            navigation: NavigationState::default(),
            history: Vec::new(),
            current: None,
            title: String::new(),
            text: String::new(),
            layout: None,
            document: None,
            status: "Nueva pestaña".into(),
            loading: false,
        }
    }

    pub fn id(&self) -> TabId {
        self.id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn layout(&self) -> Option<&Layout> {
        self.layout.as_ref()
    }
    pub fn document(&self) -> Option<&Document> {
        self.document.as_ref()
    }
    pub fn status(&self) -> &str {
        &self.status
    }
    pub fn loading(&self) -> bool {
        self.loading
    }
    pub fn current_url(&self) -> Option<&Url> {
        self.current.and_then(|index| self.history.get(index))
    }
    pub fn label(&self) -> &str {
        if self.title.is_empty() {
            "Nueva pestaña"
        } else {
            &self.title
        }
    }

    pub fn begin(&mut self) -> (NavigationId, CancellationToken) {
        self.loading = true;
        self.status = "Cargando…".into();
        self.navigation.begin()
    }

    pub fn cancel(&mut self) {
        self.navigation.cancel();
        self.loading = false;
        self.status = "Navegación cancelada".into();
    }

    pub fn history_target(&self, offset: isize) -> Option<(usize, Url)> {
        self.current
            .and_then(|index| index.checked_add_signed(offset))
            .and_then(|index| self.history.get(index).cloned().map(|url| (index, url)))
    }

    pub fn commit(&mut self, id: NavigationId, action: HistoryAction, page: BasicPage) -> bool {
        if !self.navigation.finish(id) {
            return false;
        }
        self.loading = false;
        let BasicPage {
            url,
            title,
            text,
            links,
            had_decoding_errors,
        } = page;
        match action {
            HistoryAction::New => {
                self.history
                    .truncate(self.current.map_or(0, |index| index + 1));
                self.history.push(url.clone());
                self.current = Some(self.history.len() - 1);
            }
            HistoryAction::History(index) => {
                if let Some(entry) = self.history.get_mut(index) {
                    *entry = url.clone();
                    self.current = Some(index);
                }
            }
            HistoryAction::Reload => {
                if let Some(index) = self.current
                    && let Some(entry) = self.history.get_mut(index)
                {
                    *entry = url.clone();
                }
            }
        }
        self.title = title;
        self.text = text;
        self.layout = None;
        self.document = None;
        if !links.is_empty() {
            self.text.push_str("\n\nEnlaces:\n");
            for link in links.iter().take(100) {
                self.text
                    .push_str(&format!("{} — {}\n", link.label, link.url));
            }
        }
        self.status = if had_decoding_errors {
            format!("Vista básica · {url} · errores de codificación")
        } else {
            format!("Vista básica · {url}")
        };
        true
    }

    pub fn commit_static(
        &mut self,
        id: NavigationId,
        action: HistoryAction,
        page: StaticPage,
    ) -> bool {
        let StaticPage {
            basic,
            layout,
            document,
            ..
        } = page;
        if !self.commit(id, action, basic) {
            return false;
        }
        self.layout = Some(layout);
        self.document = Some(document);
        true
    }

    pub fn fail(&mut self, id: NavigationId, error: String) -> bool {
        if !self.navigation.finish(id) {
            return false;
        }
        self.loading = false;
        self.status = error;
        true
    }
}

pub struct Tabs {
    tabs: Vec<Tab>,
    active: TabId,
    next_id: u64,
    max_tabs: usize,
}

impl Tabs {
    pub fn new(max_tabs: usize) -> Self {
        assert!(max_tabs > 0);
        let first = TabId(1);
        Self {
            tabs: vec![Tab::new(first)],
            active: first,
            next_id: 2,
            max_tabs,
        }
    }

    pub fn all(&self) -> &[Tab] {
        &self.tabs
    }
    pub fn active_id(&self) -> TabId {
        self.active
    }
    pub fn active(&self) -> &Tab {
        self.get(self.active).expect("active tab")
    }
    pub fn active_mut(&mut self) -> &mut Tab {
        self.get_mut(self.active).expect("active tab")
    }
    pub fn get(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }
    pub fn get_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    pub fn open(&mut self) -> Result<TabId, TabError> {
        if self.tabs.len() >= self.max_tabs {
            return Err(TabError::TooManyTabs);
        }
        let id = TabId(self.next_id);
        self.next_id = self.next_id.checked_add(1).expect("tab ID overflow");
        self.tabs.push(Tab::new(id));
        self.active = id;
        Ok(id)
    }

    pub fn select(&mut self, id: TabId) -> Result<(), TabError> {
        if self.get(id).is_none() {
            return Err(TabError::UnknownTab);
        }
        self.active = id;
        Ok(())
    }

    pub fn close(&mut self, id: TabId) -> Result<(), TabError> {
        let index = self
            .tabs
            .iter()
            .position(|tab| tab.id == id)
            .ok_or(TabError::UnknownTab)?;
        self.tabs[index].cancel();
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            let fresh = TabId(self.next_id);
            self.next_id = self.next_id.checked_add(1).expect("tab ID overflow");
            self.tabs.push(Tab::new(fresh));
        }
        if self.active == id {
            self.active = self.tabs[index.min(self.tabs.len() - 1)].id;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{HistoryAction, TabError, Tabs};
    use crate::{
        basic_page::{BasicPage, StaticPage},
        dom::{DomLimits, parse_html},
        layout::Layout,
    };
    use url::Url;

    fn page(url: &str) -> BasicPage {
        BasicPage {
            url: Url::parse(url).unwrap(),
            title: url.into(),
            text: "texto".into(),
            links: vec![],
            had_decoding_errors: false,
        }
    }

    #[test]
    fn historia_aislada_y_respuesta_vieja_descartada() {
        let mut tabs = Tabs::new(2);
        let first = tabs.active_id();
        let (old, token) = tabs.active_mut().begin();
        let (current, _) = tabs.active_mut().begin();
        assert!(token.is_cancelled());
        assert!(
            !tabs
                .active_mut()
                .commit(old, HistoryAction::New, page("https://old.example/"))
        );
        assert!(tabs.active_mut().commit(
            current,
            HistoryAction::New,
            page("https://one.example/")
        ));
        let second = tabs.open().unwrap();
        let (nav, _) = tabs.active_mut().begin();
        assert!(
            tabs.active_mut()
                .commit(nav, HistoryAction::New, page("https://two.example/"))
        );
        assert_eq!(
            tabs.get(first).unwrap().current_url().unwrap().host_str(),
            Some("one.example")
        );
        assert_eq!(
            tabs.get(second).unwrap().current_url().unwrap().host_str(),
            Some("two.example")
        );
    }

    #[test]
    fn limite_y_cierre_siempre_dejan_una_pestana() {
        let mut tabs = Tabs::new(2);
        let first = tabs.active_id();
        let second = tabs.open().unwrap();
        assert_eq!(tabs.open(), Err(TabError::TooManyTabs));
        tabs.close(second).unwrap();
        assert_eq!(tabs.active_id(), first);
        tabs.close(first).unwrap();
        assert_eq!(tabs.all().len(), 1);
        assert_ne!(tabs.active_id(), first);
    }

    #[test]
    fn volver_y_navegar_trunca_el_futuro() {
        let mut tabs = Tabs::new(1);
        for url in ["https://one.example/", "https://two.example/"] {
            let (nav, _) = tabs.active_mut().begin();
            assert!(tabs.active_mut().commit(nav, HistoryAction::New, page(url)));
        }
        let (index, url) = tabs.active().history_target(-1).unwrap();
        assert_eq!(url.host_str(), Some("one.example"));
        let (nav, _) = tabs.active_mut().begin();
        assert!(tabs.active_mut().commit(
            nav,
            HistoryAction::History(index),
            page("https://one.example/")
        ));
        let (nav, _) = tabs.active_mut().begin();
        assert!(
            tabs.active_mut()
                .commit(nav, HistoryAction::New, page("https://three.example/"))
        );
        assert!(tabs.active().history_target(1).is_none());
        assert_eq!(
            tabs.active().current_url().unwrap().host_str(),
            Some("three.example")
        );
    }

    #[test]
    fn vista_estatica_obsoleta_no_reemplaza_la_actual() {
        let mut tabs = Tabs::new(1);
        let (old, _) = tabs.active_mut().begin();
        let (current, _) = tabs.active_mut().begin();
        let static_page = |url| StaticPage {
            styles: vec![],
            basic: page(url),
            layout: Layout {
                boxes: Vec::new(),
                height: 42.0,
            },
            document: parse_html(
                b"<p>fixture</p>",
                None,
                Url::parse(url).unwrap(),
                &DomLimits::default(),
            )
            .unwrap(),
        };
        assert!(tabs.active_mut().commit_static(
            current,
            HistoryAction::New,
            static_page("https://current.example/")
        ));
        assert!(!tabs.active_mut().commit_static(
            old,
            HistoryAction::New,
            static_page("https://old.example/")
        ));
        assert_eq!(tabs.active().layout().unwrap().height, 42.0);
        assert_eq!(
            tabs.active().current_url().unwrap().host_str(),
            Some("current.example")
        );
    }
}
