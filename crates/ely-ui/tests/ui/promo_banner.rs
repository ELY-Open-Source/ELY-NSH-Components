//! 0668 PromoBanner: generated from compose; renders and answers its checks.

use ely_commerce::{promo_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(promo_banner().message("20% OFF LAMPS").action("SHOP").on_dismiss(move || said.set("gone".into()))))
}

#[test]
fn promo_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Dismiss banner").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gone").unwrap(), "missing {}; on screen: {:?}", "text:said:gone", app.screen().texts());
}
