//! 2182 LocalizationTable: generated from compose; renders and answers its checks.

use ely_game::{localization_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(localization_table().languages(vec!["EN".into(), "DE".into()]).rows(vec![vec!["start".into(), "Start".into(), "".into()]]))))
}

#[test]
fn localization_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:START").unwrap(), "missing {}; on screen: {:?}", "text:START", app.screen().texts());
    assert!(app.screen().matches("label:/Missing translations/").unwrap(), "missing {}; on screen: {:?}", "label:/Missing translations/", app.screen().texts());
}
