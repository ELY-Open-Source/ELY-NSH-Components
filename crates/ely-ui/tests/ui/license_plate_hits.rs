//! 2495 LicensePlateHits: generated from compose; renders and answers its checks.

use ely_gov::{license_plate_hits};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(license_plate_hits().plates(vec!["B·82K19".into(), "A·11F02".into()]).lines(vec!["Cam 4 09:12 Stolen".into(), "Cam 9 09:20 Wanted".into()]).on_dispatch(move |i: &u32| said.set(format!("dispatch {i}").into())))))
}

#[test]
fn license_plate_hits_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^A·11F02$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DISPATCH UNIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dispatch 1").unwrap(), "missing {}; on screen: {:?}", "text:said:dispatch 1", app.screen().texts());
}
