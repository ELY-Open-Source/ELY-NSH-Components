//! 0796 RouteProgressBar: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{route_progress_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(route_progress_bar().done(18).total(42).back("16:40")))
}

#[test]
fn route_progress_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:24").unwrap(), "missing {}; on screen: {:?}", "text:24", app.screen().texts());
    assert!(app.screen().matches("text:16:40").unwrap(), "missing {}; on screen: {:?}", "text:16:40", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RB_LABEL".into(), "QV0S0".into()), ("RB_NAMES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("RB_READINGS".into(), "QV2S0".into()), ("RB_READOUT".into(), "QV3S0 {done} {total} {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(route_progress_bar().done(18).total(42).back("16:40")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(route_progress_bar().done(18).total(42).back("16:40")))
}

#[test]
fn route_progress_bar_overrides_copy() {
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
