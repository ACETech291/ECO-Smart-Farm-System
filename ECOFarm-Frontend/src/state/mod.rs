use ecofarm_shared::Role;
use leptos::prelude::*;

#[derive(Debug, Clone)]
pub struct SessionUser {
    pub username: String,
    pub role: Role,
}

#[derive(Clone, Copy)]
pub struct GlobalState {
    pub user: RwSignal<Option<SessionUser>>,
    pub toast: RwSignal<Option<String>>,
    pub last_event: RwSignal<Option<String>>,
}

pub fn provide_app_state() {
    let state = GlobalState {
        user: RwSignal::new(None),
        toast: RwSignal::new(None),
        last_event: RwSignal::new(None),
    };
    provide_context(state);
}

pub fn use_app_state() -> GlobalState {
    expect_context::<GlobalState>()
}
