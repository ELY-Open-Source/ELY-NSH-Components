//! 2405 TankFarm: generated from compose; renders and answers its checks.

use ely_energy::{tank_farm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tank_farm().tanks(vec!["TK-101".into()]).products(vec!["Diesel".into()]).fill(vec![72.0]))))
}

#[test]
fn tank_farm_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Diesel").unwrap(), "missing {}; on screen: {:?}", "text:Diesel", app.screen().texts());
}
