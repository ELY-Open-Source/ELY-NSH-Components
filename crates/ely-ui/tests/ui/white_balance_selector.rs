//! 1450 WhiteBalanceSelector: generated from compose; renders and answers its checks.

use ely_video::{white_balance_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(white_balance_selector().presets(vec!["Daylight".into(), "Tungsten".into()]).kelvin(5600.0))))
}

#[test]
fn white_balance_selector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/5600/").unwrap(), "missing {}; on screen: {:?}", "text:/5600/", app.screen().texts());
}
