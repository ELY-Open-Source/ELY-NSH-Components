//! 1756 TransitPass: generated from compose; renders and answers its checks.

use ely_nsh_travel::{transit_pass};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_pass().code("PASS-2041").holder("A. Rahman"))))
}

#[test]
fn transit_pass_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/a\\. rahman/i").unwrap(), "missing {}; on screen: {:?}", "text:/a\\. rahman/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TP_BRIGHT".into(), "QV0S0".into()), ("TP_EXPIRED".into(), "QV1S0".into()), ("TP_LABEL".into(), "QV2S0".into()), ("TP_TAG".into(), "QV3S0".into()), ("TP_UNITS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("TP_VALID".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_pass().code("PASS-2041").holder("A. Rahman"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_pass().code("PASS-2041").holder("A. Rahman"))))
}

#[test]
fn transit_pass_overrides_copy() {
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
