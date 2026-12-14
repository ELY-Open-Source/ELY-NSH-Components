//! 2352 WarrantyTracker: generated from compose; renders and answers its checks.

use ely_nsh_energy::{warranty_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(warranty_tracker().terms(vec!["2022-03-01".into()]).used(vec![28.0, 24.0, 31.0]))))
}

#[test]
fn warranty_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2022-03-01").unwrap(), "missing {}; on screen: {:?}", "text:2022-03-01", app.screen().texts());
    assert!(app.screen().matches("label:/Years/i").unwrap(), "missing {}; on screen: {:?}", "label:/Years/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WT_FORMAT".into(), "QV0S0 {value}".into()), ("WT_LIMITS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("WT_TERMS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("WT_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(warranty_tracker().terms(vec!["2022-03-01".into()]).used(vec![28.0, 24.0, 31.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(warranty_tracker().terms(vec!["2022-03-01".into()]).used(vec![28.0, 24.0, 31.0]))))
}

#[test]
fn warranty_tracker_overrides_copy() {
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
