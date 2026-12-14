//! 2501 ShiftRoster: generated from compose; renders and answers its checks.

use ely_nsh_gov::{shift_roster};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shift_roster().start("2026-12-07").shifts(vec![vec!["1".into(), "08:00".into(), "16:00".into(), "Sgt Wu".into(), "Beat 4".into()]]).on_duty(vec!["Sgt Wu".into()]).on_select(move |i: &u32| said.set(format!("shift {i}").into())))))
}

#[test]
fn shift_roster_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Sgt Wu$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shift 0").unwrap(), "missing {}; on screen: {:?}", "text:said:shift 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SH_MORE".into(), "QV0S0 {n}".into()), ("SH_NOW".into(), "QV1S0".into()), ("SH_NOW_LINE".into(), "QV2S0".into()), ("SH_OVERFLOW".into(), "QV3S0 {n}".into()), ("SH_WEEK".into(), "QV4S0".into()), ("SH_WEEKDAYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shift_roster().start("2026-12-07").shifts(vec![vec!["1".into(), "08:00".into(), "16:00".into(), "Sgt Wu".into(), "Beat 4".into()]]).on_duty(vec!["Sgt Wu".into()]).on_select(move |i: &u32| said.set(format!("shift {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shift_roster().start("2026-12-07").shifts(vec![vec!["1".into(), "08:00".into(), "16:00".into(), "Sgt Wu".into(), "Beat 4".into()]]).on_duty(vec!["Sgt Wu".into()]).on_select(move |i: &u32| said.set(format!("shift {i}").into())))))
}

#[test]
fn shift_roster_overrides_copy() {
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
