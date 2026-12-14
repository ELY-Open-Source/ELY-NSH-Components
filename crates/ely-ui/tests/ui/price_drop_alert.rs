//! 0674 PriceDropAlert: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{PriceDropAlertEvent, price_drop_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let price = signal(100.0f64); view().child(ely_nsh_base::button().label("tick").on_press(move || price.update(|p| *p -= 10.0))).child(scroll().h(px(1600.0)).child(price_drop_alert().price(price).history(vec![120.0, 110.0, 100.0]).currency("USD").on_change(move |e: &PriceDropAlertEvent| { let PriceDropAlertEvent::Change(o, t) = e; said.set(format!("watch {o} {t}").into()) }))) }))
}

#[test]
fn price_drop_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TICK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:Enable price alert").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:watch true 81").unwrap(), "missing {}; on screen: {:?}", "text:said:watch true 81", app.screen().texts());
    app.press("text:TICK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:Enable price alert").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:watch false 81").unwrap(), "missing {}; on screen: {:?}", "text:said:watch false 81", app.screen().texts());
    app.press("label:Enable price alert").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:watch true 81").unwrap(), "missing {}; on screen: {:?}", "text:said:watch true 81", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PA_HISTORY".into(), "QV0S0".into()), ("PA_NOW".into(), "QV1S0".into()), ("PA_OFF".into(), "QV2S0".into()), ("PA_ON".into(), "QV3S0".into()), ("PA_TARGET".into(), "QV4S0".into()), ("PA_TITLE".into(), "QV5S0".into()), ("PA_WATCH".into(), "QV6S0".into()), ("PA_WATCH_HINT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let price = signal(100.0f64); view().child(ely_nsh_base::button().label("tick").on_press(move || price.update(|p| *p -= 10.0))).child(scroll().h(px(1600.0)).child(price_drop_alert().price(price).history(vec![120.0, 110.0, 100.0]).currency("USD").on_change(move |e: &PriceDropAlertEvent| { let PriceDropAlertEvent::Change(o, t) = e; said.set(format!("watch {o} {t}").into()) }))) }))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let price = signal(100.0f64); view().child(ely_nsh_base::button().label("tick").on_press(move || price.update(|p| *p -= 10.0))).child(scroll().h(px(1600.0)).child(price_drop_alert().price(price).history(vec![120.0, 110.0, 100.0]).currency("USD").on_change(move |e: &PriceDropAlertEvent| { let PriceDropAlertEvent::Change(o, t) = e; said.set(format!("watch {o} {t}").into()) }))) }))
}

#[test]
fn price_drop_alert_overrides_copy() {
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
