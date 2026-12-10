//! 1711 RemoteUnlock: generated from compose; renders and answers its checks.

use ely_car::{remote_unlock};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(remote_unlock().checked(true))))
}

#[test]
fn remote_unlock_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOLD TO UNLOCK").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO UNLOCK", app.screen().texts());
}
