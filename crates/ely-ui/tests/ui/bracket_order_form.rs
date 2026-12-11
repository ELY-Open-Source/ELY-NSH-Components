//! 0383 BracketOrderForm: generated from compose; renders and answers its checks.

use ely_finance::{bracket_order_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let price = signal(100.0f64); view().child(ely_base::button().label("tick").on_press(move || price.update(|p| *p += 1.0))).child(scroll().h(px(1600.0)).child(bracket_order_form().price(price).qty(10.0).on_submit(move |e: &ely_finance::BracketOrderFormEvent| { let ely_finance::BracketOrderFormEvent::Submit(s, _, t) = e; said.set(format!("bracket {s:.0} {t:.0}").into()) }))) }))
}

#[test]
fn bracket_order_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    assert!(app.screen().matches("text:2.00").unwrap(), "missing {}; on screen: {:?}", "text:2.00", app.screen().texts());
    app.press("text:PLACE BRACKET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bracket 97 106").unwrap(), "missing {}; on screen: {:?}", "text:said:bracket 97 106", app.screen().texts());
    app.press("text:TICK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PLACE BRACKET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bracket 98 107").unwrap(), "missing {}; on screen: {:?}", "text:said:bracket 98 107", app.screen().texts());
    app.press("text:TICK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("home").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:TICK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PLACE BRACKET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bracket 82 108").unwrap(), "missing {}; on screen: {:?}", "text:said:bracket 82 108", app.screen().texts());
}
