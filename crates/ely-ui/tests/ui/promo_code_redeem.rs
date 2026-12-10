//! 1115 PromoCodeRedeem: generated from compose; renders and answers its checks.

use ely_saas::{promo_code_redeem};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(promo_code_redeem().applied("WINTER20").error("Expired 1 Dec").on_remove(move || said.set("remove".into()))))
}

#[test]
fn promo_code_redeem_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Expired 1 Dec").unwrap(), "missing {}; on screen: {:?}", "text:Expired 1 Dec", app.screen().texts());
    app.press("label:/WINTER20$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove").unwrap(), "missing {}; on screen: {:?}", "text:said:remove", app.screen().texts());
}
