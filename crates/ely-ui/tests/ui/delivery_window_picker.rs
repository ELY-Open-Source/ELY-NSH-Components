//! 0790 DeliveryWindowPicker: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{DeliveryWindowPickerEvent, delivery_window_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_window_picker().days(vec!["MON".into()]).windows(vec!["08-12".into(), "17-21".into()]).fees(vec![0.0, 49.0]).currency("NOK").on_choose(move |e: &DeliveryWindowPickerEvent| { let DeliveryWindowPickerEvent::Choose(d, w) = e; said.set(format!("choose {d} {w}").into()) })))
}

#[test]
fn delivery_window_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Window fee 0.00 NOK").unwrap(), "missing {}; on screen: {:?}", "label:Window fee 0.00 NOK", app.screen().texts());
    app.press("text:CONFIRM WINDOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:choose 0 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DW_CHOOSE".into(), "QV0S0".into()), ("DW_FEE".into(), "QV1S0".into()), ("DW_LABEL".into(), "QV2S0".into()), ("DW_NAMES".into(), "QV3S0 | QV3S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_window_picker().days(vec!["MON".into()]).windows(vec!["08-12".into(), "17-21".into()]).fees(vec![0.0, 49.0]).currency("NOK").on_choose(move |e: &DeliveryWindowPickerEvent| { let DeliveryWindowPickerEvent::Choose(d, w) = e; said.set(format!("choose {d} {w}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_window_picker().days(vec!["MON".into()]).windows(vec!["08-12".into(), "17-21".into()]).fees(vec![0.0, 49.0]).currency("NOK").on_choose(move |e: &DeliveryWindowPickerEvent| { let DeliveryWindowPickerEvent::Choose(d, w) = e; said.set(format!("choose {d} {w}").into()) })))
}

#[test]
fn delivery_window_picker_overrides_copy() {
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
