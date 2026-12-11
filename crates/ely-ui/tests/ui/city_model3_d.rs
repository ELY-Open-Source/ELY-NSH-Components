//! 2447 CityModel3D: generated from compose; renders and answers its checks.

use ely_gov::{city_model3_d};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(city_model3_d().layers(vec!["Buildings".into(), "Roads".into()]).heading(90.0).on_layers(move |v: &Vec<String>| said.set(format!("layers {}", v.len()).into())))))
}

#[test]
fn city_model3_d_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Camera heading").unwrap(), "missing {}; on screen: {:?}", "label:Camera heading", app.screen().texts());
    app.press("text:/^Roads$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:layers 1").unwrap(), "missing {}; on screen: {:?}", "text:said:layers 1", app.screen().texts());
}
