//! 2523 OpenDataPortal: generated from compose; renders and answers its checks.

use ely_gov::{open_data_portal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(open_data_portal().figures(vec!["1 284".into()]).categories(vec!["Transport".into()]).datasets(vec![vec!["Bus stops".into()]]).details(vec![vec!["CSV, daily".into()]]))))
}

#[test]
fn open_data_portal_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^1 284$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^1 284$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Bus stops$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Bus stops$/i", app.screen().texts());
}
