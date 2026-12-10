//! 1621 TelltaleBar: generated from compose; renders and answers its checks.

use ely_car::{telltale_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(telltale_bar().lit(vec![0, 3]))))
}

#[test]
fn telltale_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Engine/i").unwrap(), "missing {}; on screen: {:?}", "label:/Engine/i", app.screen().texts());
}
