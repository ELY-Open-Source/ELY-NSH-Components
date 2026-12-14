//! 2404 PigTracking: generated from compose; renders and answers its checks.

use ely_nsh_energy::{pig_tracking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pig_tracking().position(42.0).length(120.0).marks(vec![0.0, 60.0]).names(vec!["Launcher".into(), "MLV-3".into()]))))
}

#[test]
fn pig_tracking_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Pipeline run distance/i").unwrap(), "missing {}; on screen: {:?}", "label:/Pipeline run distance/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PT_ARRIVAL".into(), "QV0S0".into()), ("PT_ARRIVED".into(), "QV1S0".into()), ("PT_RUN".into(), "QV2S0".into()), ("PT_TITLE".into(), "QV3S0".into()), ("PT_TRAVELLED".into(), "QV4S0".into()), ("PT_UNITS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pig_tracking().position(42.0).length(120.0).marks(vec![0.0, 60.0]).names(vec!["Launcher".into(), "MLV-3".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pig_tracking().position(42.0).length(120.0).marks(vec![0.0, 60.0]).names(vec!["Launcher".into(), "MLV-3".into()]))))
}

#[test]
fn pig_tracking_overrides_copy() {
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
