//! 2148 FeaturedBundle: generated from compose; renders and answers its checks.

use ely_game::{featured_bundle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(featured_bundle().name("Ember set").price(1200.0).alone(2000.0).on_buy(move || said.set("buy".into())))))
}

#[test]
fn featured_bundle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/40/").unwrap(), "missing {}; on screen: {:?}", "text:/40/", app.screen().texts());
    app.press("text:BUY BUNDLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy").unwrap(), "missing {}; on screen: {:?}", "text:said:buy", app.screen().texts());
}
