//! 2468 HospitalCapacity: generated from compose; renders and answers its checks.

use ely_gov::{hospital_capacity};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hospital_capacity().hospitals(vec!["General".into()]).beds(vec![88.0]).icu(vec![97.0]).waits(vec!["45 min".into()]).on_select(move |i: &u32| said.set(format!("hospital {i}").into())))))
}

#[test]
fn hospital_capacity_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^45 min$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^45 min$/i", app.screen().texts());
    app.press("text:/^45 min$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hospital 0").unwrap(), "missing {}; on screen: {:?}", "text:said:hospital 0", app.screen().texts());
}
