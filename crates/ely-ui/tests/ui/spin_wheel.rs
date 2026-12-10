//! 0672 SpinWheel: generated from compose; renders and answers its checks.

use ely_commerce::{spin_wheel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(spin_wheel().prizes(vec!["5 PTS".into(), "FREE SHIP".into()]).result(1).spins(1).on_spin(move || said.set("spin".into()))))
}

#[test]
fn spin_wheel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SPIN WHEEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:spin").unwrap(), "missing {}; on screen: {:?}", "text:said:spin", app.screen().texts());
    assert!(app.screen().matches("text:PRIZE UNLOCKED").unwrap(), "missing {}; on screen: {:?}", "text:PRIZE UNLOCKED", app.screen().texts());
}
