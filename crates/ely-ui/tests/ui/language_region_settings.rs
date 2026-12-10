//! 0473 LanguageRegionSettings: generated from compose; renders and answers its checks.

use ely_finance::{language_region_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(language_region_settings().languages(vec!["ENGLISH".into()]).regions(vec!["UNITED STATES".into()])))
}

#[test]
fn language_region_settings_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Language").unwrap(), "missing {}; on screen: {:?}", "label:Language", app.screen().texts());
}
