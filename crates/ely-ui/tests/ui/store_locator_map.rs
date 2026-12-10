//! 0622 StoreLocatorMap: generated from compose; renders and answers its checks.

use ely_commerce::{store_locator_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_locator_map().names(vec!["PIER 4".into()]).points(vec![vec![3.0, 4.0]]).hours(vec!["9-21".into()]).addresses(vec!["4 PIER RD".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[test]
fn store_locator_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:9-21").unwrap(), "missing {}; on screen: {:?}", "text:9-21", app.screen().texts());
    app.press("text:PIER 4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 0", app.screen().texts());
    assert!(app.screen().matches("text:4 PIER RD").unwrap(), "missing {}; on screen: {:?}", "text:4 PIER RD", app.screen().texts());
}
