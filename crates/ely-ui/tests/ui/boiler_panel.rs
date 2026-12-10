//! 2283 BoilerPanel: generated from compose; renders and answers its checks.

use ely_industry::{boiler_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(boiler_panel().level(0.55).pressure(41.2).firing(60.0).lit(true))))
}

#[test]
fn boiler_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Drum pressure 41\\.2/").unwrap(), "missing {}; on screen: {:?}", "label:/Drum pressure 41\\.2/", app.screen().texts());
    assert!(app.screen().matches("label:/Flame Proven/").unwrap(), "missing {}; on screen: {:?}", "label:/Flame Proven/", app.screen().texts());
}
