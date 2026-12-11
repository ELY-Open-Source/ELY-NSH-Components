//! 2318 SolarFarmLayout: generated from compose; renders and answers its checks.

use ely_energy::{solar_farm_layout};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(solar_farm_layout().blocks(vec!["Block A3".into()]).outputs(vec!["4.2 MW".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn solar_farm_layout_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:4.2 MW").unwrap(), "missing {}; on screen: {:?}", "text:4.2 MW", app.screen().texts());
    app.press("text:/^Block A3$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
