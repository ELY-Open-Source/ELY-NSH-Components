//! 2442 WeatherRadar: generated from compose; renders and answers its checks.

use ely_nsh_gov::{weather_radar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(weather_radar().frames(vec!["asset:/gallery/assets/take1.png".into()]).times(vec!["14:20".into()]))))
}

#[test]
fn weather_radar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^14:20$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^14:20$/i", app.screen().texts());
    assert!(app.screen().matches("text:LIGHT").unwrap(), "missing {}; on screen: {:?}", "text:LIGHT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WR_HIDDEN".into(), "QV0S0".into()), ("WR_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 {index} {count}".into()), ("WR_LEVELS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("WR_LOOP".into(), "QV3S0".into()), ("WR_SCALE".into(), "QV4S0".into()), ("WR_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(weather_radar().frames(vec!["asset:/gallery/assets/take1.png".into()]).times(vec!["14:20".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(weather_radar().frames(vec!["asset:/gallery/assets/take1.png".into()]).times(vec!["14:20".into()]))))
}

#[test]
fn weather_radar_overrides_copy() {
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
