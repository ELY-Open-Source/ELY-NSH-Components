//! 1161 CodeViewer: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{code_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(code_viewer().path("src/lib.rs").code("fn main() {}\nlet x = 1;").language("Rust").marked(vec![2])))
}

#[test]
fn code_viewer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SRC/LIB.RS").unwrap(), "missing {}; on screen: {:?}", "text:SRC/LIB.RS", app.screen().texts());
    assert!(app.screen().matches("text:Rust").unwrap(), "missing {}; on screen: {:?}", "text:Rust", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CV_COPY".into(), "QV0S0".into()), ("CV_ITEMS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("CV_LINES".into(), "QV2S0 {n}".into()), ("CV_STATUS".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(code_viewer().path("src/lib.rs").code("fn main() {}\nlet x = 1;").language("Rust").marked(vec![2])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(code_viewer().path("src/lib.rs").code("fn main() {}\nlet x = 1;").language("Rust").marked(vec![2])))
}

#[test]
fn code_viewer_overrides_copy() {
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
