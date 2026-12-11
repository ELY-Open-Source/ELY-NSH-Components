//! 2502 BodycamFootage: generated from compose; renders and answers its checks.

use ely_gov::{bodycam_footage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bodycam_footage().clips(vec!["Stop on Elm Rd".into(), "Market call".into()]).lines(vec!["PC Zhao 09:14".into(), "PC Lin 11:02".into()]).on_mark(move |i: &u32| said.set(format!("mark {i}").into())))))
}

#[test]
fn bodycam_footage_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Market call$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:BOOKMARK CLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mark 1").unwrap(), "missing {}; on screen: {:?}", "text:said:mark 1", app.screen().texts());
}
