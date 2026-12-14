//! 2451 EmergencyCommand: generated from compose; renders and answers its checks.

use ely_nsh_gov::{emergency_command};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emergency_command().incident("Riverside flood").level(2).figures(vec!["46".into()]).tasks(vec!["Open shelter 3".into()]).lanes(vec![0]))))
}

#[test]
fn emergency_command_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Riverside flood$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Riverside flood$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Open shelter 3$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Open shelter 3$/i", app.screen().texts());
    assert!(app.screen().matches("text:Level II").unwrap(), "missing {}; on screen: {:?}", "text:Level II", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EM_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("EM_EMPTY".into(), "QV1S0".into()), ("EM_FIGURES".into(), "QV2S0".into()), ("EM_LEVELS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("EM_SHIFT".into(), "QV4S0 {card} {column}".into()), ("EM_TASKS".into(), "QV5S0".into()), ("EM_TERMS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emergency_command().incident("Riverside flood").level(2).figures(vec!["46".into()]).tasks(vec!["Open shelter 3".into()]).lanes(vec![0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emergency_command().incident("Riverside flood").level(2).figures(vec!["46".into()]).tasks(vec!["Open shelter 3".into()]).lanes(vec![0]))))
}

#[test]
fn emergency_command_overrides_copy() {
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
