//! 0702 StoreSettingsPanel: generated from compose; renders and answers its checks.

use ely_commerce::{store_settings_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_settings_panel().name("NORD").currencies(vec!["USD".into(), "EUR".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {} {}", v[0], v[1]).into()))))
}

#[test]
fn store_settings_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EUR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE SETTINGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save NORD EUR").unwrap(), "missing {}; on screen: {:?}", "text:said:save NORD EUR", app.screen().texts());
}
