//! 1610 DeviceSharing: generated from compose; renders and answers its checks.

use ely_nsh_home::{DeviceSharingVariant, device_sharing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_sharing().names(vec!["Ana Ruiz".into()]).link("https://home.example/s/42").variant(DeviceSharingVariant::Inline))))
}

#[test]
fn device_sharing_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SHARE ACCESS").unwrap(), "missing {}; on screen: {:?}", "text:SHARE ACCESS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DH_MORE".into(), "QV0S0 {n}".into()), ("DH_OVERFLOW".into(), "QV1S0 {n}".into()), ("DH_PEOPLE".into(), "QV2S0".into()), ("DH_TARGETS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5".into()), ("DH_TITLE".into(), "QV4S0".into()), ("DH_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_sharing().names(vec!["Ana Ruiz".into()]).link("https://home.example/s/42").variant(DeviceSharingVariant::Inline))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_sharing().names(vec!["Ana Ruiz".into()]).link("https://home.example/s/42").variant(DeviceSharingVariant::Inline))))
}

#[test]
fn device_sharing_overrides_copy() {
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
