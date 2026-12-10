//! 1719 OtaUpdate: generated from compose; renders and answers its checks.

use ely_car::{ota_update};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ota_update().details(vec!["2026.18".into()]).notes("Faster maps").downloaded(100.0))))
}

#[test]
fn ota_update_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/2026.18/").unwrap(), "missing {}; on screen: {:?}", "text:/2026.18/", app.screen().texts());
}
