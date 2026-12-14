//! 1833 TimeZoneClock: generated from compose; renders and answers its checks.

use ely_nsh_travel::{time_zone_clock};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(time_zone_clock().times(vec![36000, 68400]))))
}

#[test]
fn time_zone_clock_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+9/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+9/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TZ_CLEAR".into(), "QV0S0".into()), ("TZ_GAP".into(), "QV1S0 {hours}".into()), ("TZ_HOME".into(), "QV2S0".into()), ("TZ_MODES".into(), "QV3S0 | QV3S1".into()), ("TZ_PICK".into(), "QV4S0".into()), ("TZ_THERE".into(), "QV5S0".into()), ("TZ_WORDS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("TZ_ZONE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(time_zone_clock().times(vec![36000, 68400]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(time_zone_clock().times(vec![36000, 68400]))))
}

#[test]
fn time_zone_clock_overrides_copy() {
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
