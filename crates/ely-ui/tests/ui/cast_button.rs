//! 1994 CastButton: generated from compose; renders and answers its checks.

use ely_media::{cast_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cast_button().devices(vec!["Hall TV".into(), "Den".into()]).on_cast(move |i: &u32| said.set(format!("cast {i}").into())))))
}

#[test]
fn cast_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CAST").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cast 1").unwrap(), "missing {}; on screen: {:?}", "text:said:cast 1", app.screen().texts());
}
