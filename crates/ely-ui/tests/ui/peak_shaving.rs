//! 2288 PeakShaving: generated from compose; renders and answers its checks.

use ely_industry::{peak_shaving};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(peak_shaving().ticks(vec!["10".into(), "11".into()]).demand(vec![900.0, 1400.0]).target(1200.0).charge("64"))))
}

#[test]
fn peak_shaving_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Peak shaving Active/").unwrap(), "missing {}; on screen: {:?}", "label:/Peak shaving Active/", app.screen().texts());
    assert!(app.screen().matches("label:/Battery charge 64/").unwrap(), "missing {}; on screen: {:?}", "label:/Battery charge 64/", app.screen().texts());
}
