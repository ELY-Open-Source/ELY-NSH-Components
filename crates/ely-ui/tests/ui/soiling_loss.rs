//! 2323 SoilingLoss: generated from compose; renders and answers its checks.

use ely_energy::{soiling_loss};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(soiling_loss().lost("38.2 MWh").on_clean(move || said.set("clean".into())))))
}

#[test]
fn soiling_loss_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:38.2 MWh").unwrap(), "missing {}; on screen: {:?}", "text:38.2 MWh", app.screen().texts());
    app.press("text:SCHEDULE WASH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clean").unwrap(), "missing {}; on screen: {:?}", "text:said:clean", app.screen().texts());
}
