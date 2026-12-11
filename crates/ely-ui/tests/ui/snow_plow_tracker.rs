//! 2484 SnowPlowTracker: generated from compose; renders and answers its checks.

use ely_gov::{snow_plow_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(snow_plow_tracker().points(vec![vec![0.0, 1.0, 2.0]]).rows(vec![vec!["Plough 3".into(), "Hill loop".into()]]).updated(0.0).on_select(move |i: &u32| said.set(format!("plough {i}").into())))))
}

#[test]
fn snow_plow_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Plough 3$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:plough 0").unwrap(), "missing {}; on screen: {:?}", "text:said:plough 0", app.screen().texts());
}
