//! 0696 DiscountManager: generated from compose; renders and answers its checks.

use ely_commerce::{DiscountManagerEvent, discount_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discount_manager().codes(vec!["SPRING10".into()]).uses(vec![12]).limits(vec![100]).active(vec![0]).on_toggle(move |e: &DiscountManagerEvent| if let DiscountManagerEvent::Toggle(i, v) = e { said.set(format!("code {i} {v}").into()) })))
}

#[test]
fn discount_manager_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SPRING10").unwrap(), "missing {}; on screen: {:?}", "text:SPRING10", app.screen().texts());
}
