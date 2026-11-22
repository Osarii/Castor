use tokio_util::sync::CancellationToken;

/// Identifies one attempt to load a document in a tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavigationId(u64);

impl NavigationId {
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Keeps an older response from replacing the document of a newer navigation.
#[derive(Default)]
pub struct NavigationState {
    generation: u64,
    cancellation: Option<CancellationToken>,
}

impl NavigationState {
    pub fn begin(&mut self) -> (NavigationId, CancellationToken) {
        if let Some(token) = self.cancellation.take() {
            token.cancel();
        }
        self.generation = self
            .generation
            .checked_add(1)
            .expect("navigation ID overflow");
        let token = CancellationToken::new();
        self.cancellation = Some(token.clone());
        (NavigationId(self.generation), token)
    }

    pub fn is_current(&self, id: NavigationId) -> bool {
        self.cancellation.is_some() && id.0 == self.generation
    }

    /// Returns true only when this navigation may update the visible tab.
    pub fn finish(&mut self, id: NavigationId) -> bool {
        if !self.is_current(id) {
            return false;
        }
        self.cancellation = None;
        true
    }

    pub fn cancel(&mut self) {
        if let Some(token) = self.cancellation.take() {
            token.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NavigationState;

    #[test]
    fn newer_navigation_cancels_and_rejects_older_result() {
        let mut state = NavigationState::default();
        let (old_id, old_token) = state.begin();
        let (new_id, new_token) = state.begin();
        assert!(old_token.is_cancelled());
        assert!(!new_token.is_cancelled());
        assert!(!state.finish(old_id));
        assert!(state.finish(new_id));
        assert!(!state.finish(new_id));
    }

    #[test]
    fn cancellation_rejects_late_result() {
        let mut state = NavigationState::default();
        let (id, token) = state.begin();
        state.cancel();
        assert!(token.is_cancelled());
        assert!(!state.finish(id));
    }
}
