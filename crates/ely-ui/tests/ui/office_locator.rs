//! 2429 OfficeLocator: generated from compose; renders and answers its checks.

use ely_gov::{office_locator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(office_locator().offices(vec!["North Hall".into(), "Harbor Hall".into()]).points(vec![vec![1.0, 2.0], vec![3.0, 1.0]]).addresses(vec!["1 Elm Rd".into(), "8 Quay St".into()]).hours(vec!["09-17".into(), "08-20".into()]).on_directions(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn office_locator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Harbor Hall$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^08-20$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^08-20$/i", app.screen().texts());
    app.press("text:GET DIRECTIONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go 1").unwrap(), "missing {}; on screen: {:?}", "text:said:go 1", app.screen().texts());
}
