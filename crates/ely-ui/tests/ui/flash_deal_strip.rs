//! 0682 FlashDealStrip: generated from compose; renders and answers its checks.

use ely_commerce::{flash_deal_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flash_deal_strip().deals(vec!["LAMPS -30%".into()]).on_open(move |i: &u32| said.set(format!("deal {i}").into()))))
}

#[test]
fn flash_deal_strip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHOP DEALS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deal 0").unwrap(), "missing {}; on screen: {:?}", "text:said:deal 0", app.screen().texts());
}
