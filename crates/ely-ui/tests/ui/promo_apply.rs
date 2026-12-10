//! 1746 PromoApply: generated from compose; renders and answers its checks.

use ely_travel::{promo_apply};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(promo_apply().code("SAVE10").on_apply(move |v: &String| said.set(format!("apply {v}").into())))))
}

#[test]
fn promo_apply_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply SAVE10").unwrap(), "missing {}; on screen: {:?}", "text:said:apply SAVE10", app.screen().texts());
}
