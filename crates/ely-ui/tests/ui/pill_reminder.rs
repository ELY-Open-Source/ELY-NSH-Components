//! 0896 PillReminder: generated from compose; renders and answers its checks.

use ely_nsh_medical::{pill_reminder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pill_reminder().medicine("METFORMIN 500 MG").time("08:00").lit(true).on_snooze(move |m: &u32| said.set(format!("snooze {m}").into()))))
}

#[test]
fn pill_reminder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:30 MIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:snooze 30").unwrap(), "missing {}; on screen: {:?}", "text:said:snooze 30", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PR_DUE".into(), "QV0S0".into()), ("PR_LATER".into(), "QV1S0".into()), ("PR_NOW".into(), "QV2S0".into()), ("PR_SNOOZE".into(), "QV3S0".into()), ("PR_SNOOZES".into(), "QV4S0 | QV4S1".into()), ("PR_TAKEN".into(), "QV5S0".into()), ("PR_TIME".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pill_reminder().medicine("METFORMIN 500 MG").time("08:00").lit(true).on_snooze(move |m: &u32| said.set(format!("snooze {m}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pill_reminder().medicine("METFORMIN 500 MG").time("08:00").lit(true).on_snooze(move |m: &u32| said.set(format!("snooze {m}").into()))))
}

#[test]
fn pill_reminder_overrides_copy() {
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
