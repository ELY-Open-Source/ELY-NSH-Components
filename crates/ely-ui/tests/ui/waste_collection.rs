//! 2509 WasteCollection: generated from compose; renders and answers its checks.

use ely_nsh_gov::{waste_collection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waste_collection().next(0.0).bins(vec!["Kitchen waste".into()]).dates(vec!["Daily 07:00".into()]).on_remind(move |b: &bool| said.set(format!("remind {b}").into())))))
}

#[test]
fn waste_collection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Kitchen waste$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Kitchen waste$/i", app.screen().texts());
    app.press("label:/Pickup reminders/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remind true").unwrap(), "missing {}; on screen: {:?}", "text:said:remind true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WC_BINS".into(), "QV0S0".into()), ("WC_META".into(), "QV1S0".into()), ("WC_NEXT".into(), "QV2S0".into()), ("WC_NONE".into(), "QV3S0".into()), ("WC_OFF".into(), "QV4S0".into()), ("WC_ON".into(), "QV5S0".into()), ("WC_REMIND".into(), "QV6S0".into()), ("WC_REMIND_HINT".into(), "QV7S0".into()), ("WC_TITLE".into(), "QV8S0".into()), ("WC_TODAY".into(), "QV9S0".into()), ("WC_UNITS".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waste_collection().next(0.0).bins(vec!["Kitchen waste".into()]).dates(vec!["Daily 07:00".into()]).on_remind(move |b: &bool| said.set(format!("remind {b}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waste_collection().next(0.0).bins(vec!["Kitchen waste".into()]).dates(vec!["Daily 07:00".into()]).on_remind(move |b: &bool| said.set(format!("remind {b}").into())))))
}

#[test]
fn waste_collection_overrides_copy() {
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
