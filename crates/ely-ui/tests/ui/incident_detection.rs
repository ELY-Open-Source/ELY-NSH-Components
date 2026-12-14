//! 2474 IncidentDetection: generated from compose; renders and answers its checks.

use ely_nsh_gov::{incident_detection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_detection().kinds(vec!["Stalled car".into()]).places(vec!["Ring Rd km 4".into()]).times(vec!["08:12".into()]).confidence(vec![91.0]).on_confirm(move |i: &u32| said.set(format!("confirm {i}").into())))))
}

#[test]
fn incident_detection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Stalled car$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Stalled car$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^91%$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^91%$/i", app.screen().texts());
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:confirm 0").unwrap(), "missing {}; on screen: {:?}", "text:said:confirm 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ID_ACTIONS".into(), "QV0S0".into()), ("ID_COUNT".into(), "QV1S0 {n} {total}".into()), ("ID_KEYS".into(), "QV2S0 | QV2S1".into()), ("ID_NO_STILL".into(), "QV3S0".into()), ("ID_STILL".into(), "QV4S0".into()), ("ID_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_detection().kinds(vec!["Stalled car".into()]).places(vec!["Ring Rd km 4".into()]).times(vec!["08:12".into()]).confidence(vec![91.0]).on_confirm(move |i: &u32| said.set(format!("confirm {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_detection().kinds(vec!["Stalled car".into()]).places(vec!["Ring Rd km 4".into()]).times(vec!["08:12".into()]).confidence(vec![91.0]).on_confirm(move |i: &u32| said.set(format!("confirm {i}").into())))))
}

#[test]
fn incident_detection_overrides_copy() {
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
