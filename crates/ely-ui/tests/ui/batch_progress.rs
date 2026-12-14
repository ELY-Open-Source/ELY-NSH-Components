//! 2202 BatchProgress: generated from compose; renders and answers its checks.

use ely_nsh_industry::{batch_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(batch_progress().batch("B-24-118").phases(vec!["Charge".into(), "Heat".into(), "Hold".into()]).phase(1).progress(42.0).minutes(37))))
}

#[test]
fn batch_progress_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/B-24-118/").unwrap(), "missing {}; on screen: {:?}", "label:/B-24-118/", app.screen().texts());
    assert!(app.screen().matches("text:/37/").unwrap(), "missing {}; on screen: {:?}", "text:/37/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BP_BATCH".into(), "QV0S0".into()), ("BP_COMPLETE".into(), "QV1S0".into()), ("BP_CURRENT".into(), "QV2S0".into()), ("BP_DONE".into(), "QV3S0".into()), ("BP_LEFT".into(), "QV4S0 {n}".into()), ("BP_PERCENT".into(), "QV5S0 {value}".into()), ("BP_STEP".into(), "QV6S0 {n} {total} {name} {state}".into()), ("BP_UPCOMING".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(batch_progress().batch("B-24-118").phases(vec!["Charge".into(), "Heat".into(), "Hold".into()]).phase(1).progress(42.0).minutes(37))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(batch_progress().batch("B-24-118").phases(vec!["Charge".into(), "Heat".into(), "Hold".into()]).phase(1).progress(42.0).minutes(37))))
}

#[test]
fn batch_progress_overrides_copy() {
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
