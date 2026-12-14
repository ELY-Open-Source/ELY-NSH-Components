//! 1177 ReadmeRenderer: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{readme_renderer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(readme_renderer().source("# Ely\nA kit.\n## Install\n- cargo add ely\n```\nnsh run\n```").on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn readme_renderer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A kit.").unwrap(), "missing {}; on screen: {:?}", "text:A kit.", app.screen().texts());
    app.press("text:/^install$/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:jump 1").unwrap(), "missing {}; on screen: {:?}", "text:said:jump 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RR_CONTENTS".into(), "QV0S0".into()), ("RR_COPY".into(), "QV1S0".into()), ("RR_HERE".into(), "QV2S0 {heading}".into()), ("RR_LIST".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(readme_renderer().source("# Ely\nA kit.\n## Install\n- cargo add ely\n```\nnsh run\n```").on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(readme_renderer().source("# Ely\nA kit.\n## Install\n- cargo add ely\n```\nnsh run\n```").on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn readme_renderer_overrides_copy() {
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
