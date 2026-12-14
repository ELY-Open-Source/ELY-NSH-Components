//! 0383 BracketOrderForm: generated from compose; renders and answers its checks.

use ely_nsh_finance::{bracket_order_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let price = signal(100.0f64); view().child(ely_nsh_base::button().label("tick").on_press(move || price.update(|p| *p += 1.0))).child(scroll().h(px(1600.0)).child(bracket_order_form().price(price).qty(10.0).on_submit(move |e: &ely_nsh_finance::BracketOrderFormEvent| { let ely_nsh_finance::BracketOrderFormEvent::Submit(s, _, t) = e; said.set(format!("bracket {s:.0} {t:.0}").into()) }))) }))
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BO_FORMAT".into(), "QV0S0 {value}".into()), ("BO_LEVELS".into(), "QV1S0".into()), ("BO_ORDER".into(), "QV2S0".into()), ("BO_RISK".into(), "QV3S0".into()), ("BO_SUBMIT".into(), "QV4S0".into()), ("BO_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("BO_THUMBS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("BO_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let price = signal(100.0f64); view().child(ely_nsh_base::button().label("tick").on_press(move || price.update(|p| *p += 1.0))).child(scroll().h(px(1600.0)).child(bracket_order_form().price(price).qty(10.0).on_submit(move |e: &ely_nsh_finance::BracketOrderFormEvent| { let ely_nsh_finance::BracketOrderFormEvent::Submit(s, _, t) = e; said.set(format!("bracket {s:.0} {t:.0}").into()) }))) }))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let price = signal(100.0f64); view().child(ely_nsh_base::button().label("tick").on_press(move || price.update(|p| *p += 1.0))).child(scroll().h(px(1600.0)).child(bracket_order_form().price(price).qty(10.0).on_submit(move |e: &ely_nsh_finance::BracketOrderFormEvent| { let ely_nsh_finance::BracketOrderFormEvent::Submit(s, _, t) = e; said.set(format!("bracket {s:.0} {t:.0}").into()) }))) }))
}

#[test]
fn bracket_order_form_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
