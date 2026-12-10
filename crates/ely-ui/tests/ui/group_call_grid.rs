//! 1927 GroupCallGrid: generated from compose; renders and answers its checks.

use ely_social::{group_call_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_call_grid().names(vec!["Mara".into(), "Theo".into()]).on_end(move || said.set("end".into())))))
}

#[test]
fn group_call_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:End").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}
