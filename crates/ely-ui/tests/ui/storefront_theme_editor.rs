//! 0698 StorefrontThemeEditor: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{storefront_theme_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(storefront_theme_editor().color("#ff5a1f").fonts(vec!["GROTESK".into()]).on_publish(move |v: &Vec<String>| said.set(format!("theme {}", v[0]).into()))))
}

#[test]
fn storefront_theme_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISH THEME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:theme #ff5a1f").unwrap(), "missing {}; on screen: {:?}", "text:said:theme #ff5a1f", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TE_CHECKED".into(), "QV0S0 {item}".into()), ("TE_COLOR".into(), "QV1S0".into()), ("TE_COLOR_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 {n} | QV2S7 | QV2S8".into()), ("TE_FONT".into(), "QV3S0".into()), ("TE_FONT_TRIGGER".into(), "QV4S0".into()), ("TE_LAYOUT".into(), "QV5S0".into()), ("TE_LAYOUTS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("TE_PREVIEW".into(), "QV7S0".into()), ("TE_PUBLISH".into(), "QV8S0".into()), ("TE_SAMPLE".into(), "QV9S0 {color} {font} {layout}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(storefront_theme_editor().color("#ff5a1f").fonts(vec!["GROTESK".into()]).on_publish(move |v: &Vec<String>| said.set(format!("theme {}", v[0]).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(storefront_theme_editor().color("#ff5a1f").fonts(vec!["GROTESK".into()]).on_publish(move |v: &Vec<String>| said.set(format!("theme {}", v[0]).into()))))
}

#[test]
fn storefront_theme_editor_overrides_copy() {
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
