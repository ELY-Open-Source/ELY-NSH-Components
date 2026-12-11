//! 2454 ShelterLocations: generated from compose; renders and answers its checks.

use ely_gov::{shelter_locations};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shelter_locations().shelters(vec!["North School".into()]).addresses(vec!["1 Elm Rd".into()]).capacity(vec![400]).taken(vec![150]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn shelter_locations_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^North School$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
