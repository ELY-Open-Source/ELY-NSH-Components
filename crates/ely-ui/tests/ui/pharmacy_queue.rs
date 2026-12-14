//! 0903 PharmacyQueue: generated from compose; renders and answers its checks.

use ely_nsh_medical::{pharmacy_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pharmacy_queue().orders(vec!["RX-4812 Lie".into()]).lanes(vec![1]).wait("12 MIN")))
}

#[test]
fn pharmacy_queue_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RX-4812 LIE").unwrap(), "missing {}; on screen: {:?}", "text:RX-4812 LIE", app.screen().texts());
    assert!(app.screen().matches("text:12 MIN").unwrap(), "missing {}; on screen: {:?}", "text:12 MIN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QU_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("QU_EMPTY".into(), "QV1S0".into()), ("QU_LABEL".into(), "QV2S0".into()), ("QU_SHIFT".into(), "QV3S0 {card} {column}".into()), ("QU_STATS".into(), "QV4S0".into()), ("QU_STAT_NAMES".into(), "QV5S0 | QV5S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pharmacy_queue().orders(vec!["RX-4812 Lie".into()]).lanes(vec![1]).wait("12 MIN")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pharmacy_queue().orders(vec!["RX-4812 Lie".into()]).lanes(vec![1]).wait("12 MIN")))
}

#[test]
fn pharmacy_queue_overrides_copy() {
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
