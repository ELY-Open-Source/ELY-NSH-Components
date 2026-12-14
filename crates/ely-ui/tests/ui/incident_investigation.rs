//! 2271 IncidentInvestigation: generated from compose; renders and answers its checks.

use ely_nsh_industry::{incident_investigation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_investigation().title("Hand cut at press 4").facts(vec!["Apr 2, 09:14".into(), "Press 4".into(), "R. Ortiz".into()]).whys(vec!["Guard removed".into()]))))
}

#[test]
fn incident_investigation_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Press 4$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Press 4$/i", app.screen().texts());
    assert!(app.screen().matches("text:WHERE").unwrap(), "missing {}; on screen: {:?}", "text:WHERE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("II_ACTIONS".into(), "QV0S0 {name} | QV0S1 {name} | QV0S2 {name}".into()), ("II_ADD".into(), "QV1S0".into()), ("II_CAUSE".into(), "QV2S0".into()), ("II_CAUSE_HINT".into(), "QV3S0".into()), ("II_LIMIT".into(), "QV4S0".into()), ("II_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("II_WHY".into(), "QV6S0 {n}".into()), ("II_WHYS".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_investigation().title("Hand cut at press 4").facts(vec!["Apr 2, 09:14".into(), "Press 4".into(), "R. Ortiz".into()]).whys(vec!["Guard removed".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_investigation().title("Hand cut at press 4").facts(vec!["Apr 2, 09:14".into(), "Press 4".into(), "R. Ortiz".into()]).whys(vec!["Guard removed".into()]))))
}

#[test]
fn incident_investigation_overrides_copy() {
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
