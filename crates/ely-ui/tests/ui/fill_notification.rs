//! 0388 FillNotification: generated from compose; renders and answers its checks.

use ely_nsh_finance::{fill_notification};
use nsh_core::prelude::*;

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let open = signal(false); view().child(ely_nsh_base::button().label("raise").on_press(move || open.set(true))).child(fill_notification().open(open).fill(vec!["BOUGHT".into(), "100".into(), "AAPL".into(), "189.30".into()]).on_view(move || said.set("view".into()))) }))
}

#[test]
fn fill_notification_answers_its_checks() {
    let (mut app, _) = start_on::<Probe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("RAISE").unwrap();
    app.run_for(std::time::Duration::from_millis(100)).unwrap();
    assert!(app.screen().matches("text:ORDER FILLED").unwrap(), "missing {}; on screen: {:?}", "text:ORDER FILLED", app.screen().texts());
    app.press("text:VIEW FILL").unwrap();
    app.run_for(std::time::Duration::from_millis(200)).unwrap();
    assert!(app.screen().matches("text:said:view").unwrap(), "missing {}; on screen: {:?}", "text:said:view", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FN_BODY".into(), "QV0S0 {side} {qty} {symbol} {price}".into()), ("FN_DISMISS".into(), "QV1S0".into()), ("FN_TITLE".into(), "QV2S0".into()), ("FN_VIEW".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let open = signal(false); view().child(ely_nsh_base::button().label("raise").on_press(move || open.set(true))).child(fill_notification().open(open).fill(vec!["BOUGHT".into(), "100".into(), "AAPL".into(), "189.30".into()]).on_view(move || said.set("view".into()))) }))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let open = signal(false); view().child(ely_nsh_base::button().label("raise").on_press(move || open.set(true))).child(fill_notification().open(open).fill(vec!["BOUGHT".into(), "100".into(), "AAPL".into(), "189.30".into()]).on_view(move || said.set("view".into()))) }))
}

#[test]
fn fill_notification_overrides_copy() {
    let mut pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    pre_app.pause_clock().unwrap();
    pre_app.press("RAISE").unwrap();
    pre_app.run_for(std::time::Duration::from_millis(100)).unwrap();
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    live.pause_clock().unwrap();
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    live.press("RAISE").unwrap();
    live.run_for(std::time::Duration::from_millis(100)).unwrap();
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
