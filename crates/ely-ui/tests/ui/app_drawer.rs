//! 1671 AppDrawer: generated from compose; renders and answers its checks.

use ely_car::{app_drawer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(app_drawer().open(true).apps(vec!["Weather".into(), "Music".into()])))
}

#[test]
fn app_drawer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/weather/i").unwrap(), "missing {}; on screen: {:?}", "text:/weather/i", app.screen().texts());
}
