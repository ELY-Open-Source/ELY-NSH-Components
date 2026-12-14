//! 0811 VolumeForecast: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{volume_forecast};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(volume_forecast().days(vec!["MON".into(), "TUE".into()]).base(vec![1000.0, 1400.0])))
}

#[test]
fn volume_forecast_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2400").unwrap(), "missing {}; on screen: {:?}", "text:2400", app.screen().texts());
    assert!(app.screen().matches("text:TUE").unwrap(), "missing {}; on screen: {:?}", "text:TUE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VF_CHART".into(), "QV0S0".into()), ("VF_GROWTH".into(), "QV1S0".into()), ("VF_NAMES".into(), "QV2S0 | QV2S1".into()), ("VF_READINGS".into(), "QV3S0".into()), ("VF_SERIES".into(), "QV4S0".into()), ("VF_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(volume_forecast().days(vec!["MON".into(), "TUE".into()]).base(vec![1000.0, 1400.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(volume_forecast().days(vec!["MON".into(), "TUE".into()]).base(vec![1000.0, 1400.0])))
}

#[test]
fn volume_forecast_overrides_copy() {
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
