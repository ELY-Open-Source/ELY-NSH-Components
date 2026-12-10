//! 2183 ModBrowser: generated from compose; renders and answers its checks.

use ely_game::{mod_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mod_browser().mods(vec!["Hi-res".into(), "Maps+".into()]).on_subscribe(move |i: &u32| said.set(format!("sub {i}").into())))))
}

#[test]
fn mod_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Maps\\+/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/Maps\\+/i >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sub 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sub 1", app.screen().texts());
}
