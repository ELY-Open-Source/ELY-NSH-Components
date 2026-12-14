//! 2237 ChangeoverTimer: generated from compose; renders and answers its checks.

use ely_nsh_industry::{changeover_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(changeover_timer().elapsed(754).target(900).steps(vec!["Drain".into(), "Swap die".into()]).step(1).on_next(move || said.set("next".into())))))
}

#[test]
fn changeover_timer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/12:34/").unwrap(), "missing {}; on screen: {:?}", "label:/12:34/", app.screen().texts());
    app.press("text:NEXT STEP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:next").unwrap(), "missing {}; on screen: {:?}", "text:said:next", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CO_COMPLETE".into(), "QV0S0".into()), ("CO_CURRENT".into(), "QV1S0".into()), ("CO_GONE".into(), "QV2S0".into()), ("CO_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7".into()), ("CO_NEXT".into(), "QV4S0".into()), ("CO_STEP".into(), "QV5S0 {n} {total} {name} {state}".into()), ("CO_TARGET".into(), "QV6S0 {time}".into()), ("CO_UPCOMING".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(changeover_timer().elapsed(754).target(900).steps(vec!["Drain".into(), "Swap die".into()]).step(1).on_next(move || said.set("next".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(changeover_timer().elapsed(754).target(900).steps(vec!["Drain".into(), "Swap die".into()]).step(1).on_next(move || said.set("next".into())))))
}

#[test]
fn changeover_timer_overrides_copy() {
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
