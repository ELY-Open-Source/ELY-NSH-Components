//! 2446 LandUseLayer: generated from compose; renders and answers its checks.

use ely_gov::{land_use_layer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(land_use_layer().uses(vec!["Housing".into(), "Parks".into()]).areas(vec![1200.0, 300.0]).on_show(move |v: &Vec<String>| said.set(format!("show {}", v.len()).into())))))
}

#[test]
fn land_use_layer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/1500/").unwrap(), "missing {}; on screen: {:?}", "label:/1500/", app.screen().texts());
    app.press("text:/^Parks$/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show 1").unwrap(), "missing {}; on screen: {:?}", "text:said:show 1", app.screen().texts());
}
