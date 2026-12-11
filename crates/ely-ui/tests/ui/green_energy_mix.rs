//! 2392 GreenEnergyMix: generated from compose; renders and answers its checks.

use ely_energy::{green_energy_mix};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(green_energy_mix().renewable(0.58).sources(vec!["Wind".into()]).shares(vec![34.0]))))
}

#[test]
fn green_energy_mix_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Renewable share/i").unwrap(), "missing {}; on screen: {:?}", "label:/Renewable share/i", app.screen().texts());
}
