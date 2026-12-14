//! 1739 TripShare: generated from compose; renders and answers its checks.

use ely_nsh_travel::{trip_share};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_share().on_change(move |v: &bool| said.set(format!("share {v}").into())))))
}

#[test]
fn trip_share_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Share live trip/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share true").unwrap(), "missing {}; on screen: {:?}", "text:said:share true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TS_ALL".into(), "QV0S0 {n}".into()), ("TS_HINT".into(), "QV1S0".into()), ("TS_LABEL".into(), "QV2S0".into()), ("TS_MORE".into(), "QV3S0 {n}".into()), ("TS_OFF".into(), "QV4S0".into()), ("TS_ON".into(), "QV5S0".into()), ("TS_SEES".into(), "QV6S0".into()), ("TS_TARGETS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5".into()), ("TS_TITLE".into(), "QV8S0".into()), ("TS_WORDS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_share().on_change(move |v: &bool| said.set(format!("share {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_share().on_change(move |v: &bool| said.set(format!("share {v}").into())))))
}

#[test]
fn trip_share_overrides_copy() {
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
