//! 1744 ScheduledRide: generated from compose; renders and answers its checks.

use ely_nsh_travel::{scheduled_ride};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scheduled_ride().date("2026-12-12").time("07:45").on_schedule(move |v: &String| said.set(format!("at {v}").into())))))
}

#[test]
fn scheduled_ride_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCHEDULE RIDE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:at 2026-12-12 07:45").unwrap(), "missing {}; on screen: {:?}", "text:said:at 2026-12-12 07:45", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_DAY".into(), "QV0S0".into()), ("SR_KEYS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("SR_MONTHS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8 | QV2S9 | QV2S10 | QV2S11".into()), ("SR_NOTE".into(), "QV3S0".into()), ("SR_SCHEDULE".into(), "QV4S0".into()), ("SR_TIME".into(), "QV5S0".into()), ("SR_TITLE".into(), "QV6S0".into()), ("SR_WEEKDAYS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scheduled_ride().date("2026-12-12").time("07:45").on_schedule(move |v: &String| said.set(format!("at {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scheduled_ride().date("2026-12-12").time("07:45").on_schedule(move |v: &String| said.set(format!("at {v}").into())))))
}

#[test]
fn scheduled_ride_overrides_copy() {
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
