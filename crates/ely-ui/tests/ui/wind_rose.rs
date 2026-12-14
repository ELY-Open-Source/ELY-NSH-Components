//! 2326 WindRose: generated from compose; renders and answers its checks.

use ely_nsh_energy::{wind_rose};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wind_rose().bands(vec!["0–5".into()]).values(vec![vec![4.0, 6.0, 9.0, 3.0, 2.0, 5.0, 12.0, 7.0]]).prevailing("WSW"))))
}

#[test]
fn wind_rose_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WSW").unwrap(), "missing {}; on screen: {:?}", "text:WSW", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WR_DIRECTIONS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5 | QV0S6 | QV0S7".into()), ("WR_PREVAILING".into(), "QV1S0".into()), ("WR_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wind_rose().bands(vec!["0–5".into()]).values(vec![vec![4.0, 6.0, 9.0, 3.0, 2.0, 5.0, 12.0, 7.0]]).prevailing("WSW"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wind_rose().bands(vec!["0–5".into()]).values(vec![vec![4.0, 6.0, 9.0, 3.0, 2.0, 5.0, 12.0, 7.0]]).prevailing("WSW"))))
}

#[test]
fn wind_rose_overrides_copy() {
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
