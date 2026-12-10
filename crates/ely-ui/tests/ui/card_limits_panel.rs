//! 0516 CardLimitsPanel: generated from compose; renders and answers its checks.

use ely_banking::{card_limits_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(card_limits_panel().values(vec![500.0, 200.0, 300.0]).ceilings(vec![5000.0, 1000.0, 3000.0]).on_save(move |l: &Vec<f64>| said.set(format!("save {}", l.len()).into()))))
}

#[test]
fn card_limits_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:500").unwrap(), "missing {}; on screen: {:?}", "text:500", app.screen().texts());
    app.press("text:SAVE LIMITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 3").unwrap(), "missing {}; on screen: {:?}", "text:said:save 3", app.screen().texts());
}
