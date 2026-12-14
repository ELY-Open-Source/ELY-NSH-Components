//! 0575 AccountTypeChooser: generated from compose; renders and answers its checks.

use ely_nsh_banking::{account_type_chooser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_type_chooser().types(vec!["BASIC".into(), "PLUS".into()]).features(vec![vec!["0%".into()], vec!["2%".into()]])
    .on_choose(move |i: &u32| said.set(format!("choose {i}").into()))))
}

#[test]
fn account_type_chooser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0%").unwrap(), "missing {}; on screen: {:?}", "text:0%", app.screen().texts());
    app.press("text:PLUS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:2%").unwrap(), "missing {}; on screen: {:?}", "text:2%", app.screen().texts());
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose 1").unwrap(), "missing {}; on screen: {:?}", "text:said:choose 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AT_CONTINUE".into(), "QV0S0".into()), ("AT_FEATURES".into(), "QV1S0".into()), ("AT_FEATURE_NAMES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("AT_LABEL".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_type_chooser().types(vec!["BASIC".into(), "PLUS".into()]).features(vec![vec!["0%".into()], vec!["2%".into()]])
    .on_choose(move |i: &u32| said.set(format!("choose {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_type_chooser().types(vec!["BASIC".into(), "PLUS".into()]).features(vec![vec!["0%".into()], vec!["2%".into()]])
    .on_choose(move |i: &u32| said.set(format!("choose {i}").into()))))
}

#[test]
fn account_type_chooser_overrides_copy() {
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
