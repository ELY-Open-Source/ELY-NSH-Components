//! 2172 PrefabBrowser: generated from compose; renders and answers its checks.

use ely_game::{prefab_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(prefab_browser().path(vec!["Assets".into()]).folders(vec!["Props".into()]).on_enter(move |i: &u32| said.set(format!("enter {i}").into())))))
}

#[test]
fn prefab_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Props/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:enter 0").unwrap(), "missing {}; on screen: {:?}", "text:said:enter 0", app.screen().texts());
}
