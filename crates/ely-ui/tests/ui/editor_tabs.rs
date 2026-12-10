//! 1254 EditorTabs: generated from compose; renders and answers its checks.

use ely_devtools::{editor_tabs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(editor_tabs().names(vec!["main.rs".into(), "lib.rs".into()]).bodies(vec!["fn main() {}".into(), "pub fn lib() {}".into()]).edited(vec![1]).on_select(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn editor_tabs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/fn main/").unwrap(), "missing {}; on screen: {:?}", "text:/fn main/", app.screen().texts());
    app.press("text:/^lib.rs$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 1", app.screen().texts());
}
