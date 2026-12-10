//! 0814 KpiWallboard: generated from compose; renders and answers its checks.

use ely_logistics::{kpi_wallboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kpi_wallboard().names(vec!["ORDERS SHIPPED".into()]).values(vec!["4 812".into()]).deltas(vec!["+6%".into()]).time(36000)))
}

#[test]
fn kpi_wallboard_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:4 812").unwrap(), "missing {}; on screen: {:?}", "text:4 812", app.screen().texts());
}
