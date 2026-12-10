//! 0683 ExitIntentOffer: generated from compose; renders and answers its checks.

use ely_commerce::{exit_intent_offer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exit_intent_offer().open(true).code("STAY10").percent(10).on_close(move || said.set("close".into()))))
}

#[test]
fn exit_intent_offer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STAY10").unwrap(), "missing {}; on screen: {:?}", "text:STAY10", app.screen().texts());
    app.press("text:NO THANKS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:close").unwrap(), "missing {}; on screen: {:?}", "text:said:close", app.screen().texts());
}
