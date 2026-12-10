//! 2079 DamageNumbers: generated from compose; renders and answers its checks.

use ely_game::{damage_numbers};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(damage_numbers().hits(vec![12.0, 30.0]).crits(vec![1]))))
}

#[test]
fn damage_numbers_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:30").unwrap(), "missing {}; on screen: {:?}", "text:30", app.screen().texts());
    assert!(app.screen().matches("label:/Combo damage/").unwrap(), "missing {}; on screen: {:?}", "label:/Combo damage/", app.screen().texts());
}
