//! 1420 EffectsBrowser: generated from compose; renders and answers its checks.

use ely_nsh_video::{effects_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(effects_browser().groups(vec!["Blur".into(), "Color".into()]).counts(vec!["4".into(), "9".into()]).effects(vec!["Lens blur".into()]).details(vec!["Bokeh".into()]).on_add(move |i: &u32| said.set(format!("add {i}").into())))))
}

#[test]
fn effects_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/lens blur/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 0").unwrap(), "missing {}; on screen: {:?}", "text:said:add 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EB_CLEAR".into(), "QV0S0".into()), ("EB_EMPTY".into(), "QV1S0".into()), ("EB_GROUPS".into(), "QV2S0".into()), ("EB_LIST".into(), "QV3S0".into()), ("EB_PLACEHOLDER".into(), "QV4S0".into()), ("EB_SEARCH".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(effects_browser().groups(vec!["Blur".into(), "Color".into()]).counts(vec!["4".into(), "9".into()]).effects(vec!["Lens blur".into()]).details(vec!["Bokeh".into()]).on_add(move |i: &u32| said.set(format!("add {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(effects_browser().groups(vec!["Blur".into(), "Color".into()]).counts(vec!["4".into(), "9".into()]).effects(vec!["Lens blur".into()]).details(vec!["Bokeh".into()]).on_add(move |i: &u32| said.set(format!("add {i}").into())))))
}

#[test]
fn effects_browser_overrides_copy() {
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
