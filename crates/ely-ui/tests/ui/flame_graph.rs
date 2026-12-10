//! 1213 FlameGraph: generated from compose; renders and answers its checks.

use ely_devtools::{flame_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(flame_graph().frames(vec!["main".into(), "render".into(), "layout".into()]).depths(vec![0, 1, 2]).millis(vec![100.0, 80.0, 30.0]).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[test]
fn flame_graph_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MAIN >> nth=2").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RENDER >> nth=2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 1").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 1", app.screen().texts());
    assert!(app.screen().matches("text:LAYOUT").unwrap(), "missing {}; on screen: {:?}", "text:LAYOUT", app.screen().texts());
}
