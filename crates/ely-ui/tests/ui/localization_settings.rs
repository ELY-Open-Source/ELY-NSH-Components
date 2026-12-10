//! 1136 LocalizationSettings: generated from compose; renders and answers its checks.

use ely_saas::{localization_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(localization_settings().languages(vec!["English".into()]).dates(vec!["2026-12-10".into(), "10.12.2026".into()]).numbers(vec!["1,234.5".into()]).on_save(move |e: &ely_saas::LocalizationSettingsEvent| { let ely_saas::LocalizationSettingsEvent::Save(_, _, d, _, _) = e; said.set(format!("date {d}").into()) }))))
}

#[test]
fn localization_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:10.12.2026").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/10.12.2026 · 1,234.5$/").unwrap(), "missing {}; on screen: {:?}", "text:/10.12.2026 · 1,234.5$/", app.screen().texts());
    app.press("text:SAVE SETTINGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:date 1").unwrap(), "missing {}; on screen: {:?}", "text:said:date 1", app.screen().texts());
}
