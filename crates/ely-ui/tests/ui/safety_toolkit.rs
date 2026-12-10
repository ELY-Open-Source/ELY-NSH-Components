//! 1740 SafetyToolkit: generated from compose; renders and answers its checks.

use ely_travel::{safety_toolkit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_toolkit().tools(vec!["Record audio".into()]).on_tool(move |i: &u32| said.set(format!("tool {i}").into())))))
}

#[test]
fn safety_toolkit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/record audio/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tool 0").unwrap(), "missing {}; on screen: {:?}", "text:said:tool 0", app.screen().texts());
}
