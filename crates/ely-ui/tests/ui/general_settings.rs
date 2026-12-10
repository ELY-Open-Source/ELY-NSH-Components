//! 1122 GeneralSettings: generated from compose; renders and answers its checks.

use ely_saas::{general_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(general_settings().name("Acme").slug("acme").domain("app.example.com").languages(vec!["English".into(), "Norsk".into()]).zone("Europe/Oslo").on_save(move |e: &ely_saas::GeneralSettingsEvent| { let ely_saas::GeneralSettingsEvent::Save(n, s, _, l) = e; said.set(format!("save {n} {s} {l}").into()) }))))
}

#[test]
fn general_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NORSK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE CHANGES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Acme acme 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save Acme acme 1", app.screen().texts());
}
