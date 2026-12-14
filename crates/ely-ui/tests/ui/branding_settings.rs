//! 1123 BrandingSettings: generated from compose; renders and answers its checks.

use ely_nsh_saas::{branding_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(branding_settings().name("Acme").color("#ff5a1f").on_save(move |v: &String| said.set(format!("save {v}").into())))))
}

#[test]
fn branding_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:#ff5a1f").unwrap(), "missing {}; on screen: {:?}", "text:#ff5a1f", app.screen().texts());
    app.press("text:SAVE BRANDING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save #ff5a1f").unwrap(), "missing {}; on screen: {:?}", "text:said:save #ff5a1f", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BR_ACCENT".into(), "QV0S0".into()), ("BR_COLOR_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6 {n} | QV1S7 | QV1S8".into()), ("BR_LOGO".into(), "QV2S0".into()), ("BR_LOGO_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5".into()), ("BR_PREVIEW".into(), "QV4S0".into()), ("BR_SAVE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(branding_settings().name("Acme").color("#ff5a1f").on_save(move |v: &String| said.set(format!("save {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(branding_settings().name("Acme").color("#ff5a1f").on_save(move |v: &String| said.set(format!("save {v}").into())))))
}

#[test]
fn branding_settings_overrides_copy() {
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
