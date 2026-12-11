//! 2625 RateLimitConfig: generated from compose; renders and answers its checks.

use ely_ai::{RateLimitConfigEvent, rate_limit_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rate_limit_config().requests(600.0).tokens(200000.0).concurrent(8.0).on_save(move |e: &RateLimitConfigEvent| { let RateLimitConfigEvent::Save(r, _, c) = e; said.set(format!("save {r} {c}").into()) }))))
}

#[test]
fn rate_limit_config_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE LIMITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 600 8").unwrap(), "missing {}; on screen: {:?}", "text:said:save 600 8", app.screen().texts());
}
