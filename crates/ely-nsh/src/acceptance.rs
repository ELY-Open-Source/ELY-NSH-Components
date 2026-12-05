//! Acceptance #9 (A22, A39): props as NSH registers them, after the compiler resolved every type.

use nsh_core::{element::PropKind, prelude::*};

const MAX_PROPS: usize = 8;
/// State the user or the app changes, never a look: the only boolean props, by JS name. A naming rule, not a detector.
const STATE_FLAGS: [&str; 15] = [
    "open", "checked", "disabled", "selected", "expanded", "pressed", "required", "readOnly",
    "multiple", "playing", "muted", "active", "invalid", "busy", "current",
];

/// Every registered component over 8 props, and every boolean prop that is no state.
fn violations(registry: &Registry) -> Vec<String> {
    let mut out = Vec::new();
    for spec in registry.specs() {
        if spec.props.len() > MAX_PROPS {
            out.push(format!("{} has {} props", spec.export, spec.props.len()));
        }
        for prop in spec
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Value && p.ts.is_empty())
        {
            out.push(format!(
                "{}.{} has no TypeScript type: nsh-core's declarations are off",
                spec.export, prop.name
            ));
        }
        for prop in spec
            .props
            .iter()
            .filter(|p| p.ts.contains("boolean") && !STATE_FLAGS.contains(&p.name))
        {
            out.push(format!(
                "{}.{} is an appearance boolean ({})",
                spec.export, prop.name, prop.ts
            ));
        }
    }
    out
}

#[test]
fn acceptance_9_props_and_appearance_booleans() {
    let registry = crate::registry();
    let specs = registry.specs();
    assert!(
        specs.iter().any(|s| s.export == "Button"),
        "the registry lists the crate's components"
    );
    assert_eq!(violations(&registry), Vec::<String>::new());
    let knob = specs.iter().find(|s| s.export == "Knob").unwrap();
    let names: Vec<&str> = knob.props.iter().map(|p| p.name).collect();
    assert_eq!(names.len(), 7, "{names:?}");
}

#[derive(Debug, Clone, PartialEq, Props)]
struct WideProps {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: f32,
    g: f32,
    h: f32,
    i: f32,
}

#[component]
fn Wide(_props: WideProps) -> impl IntoElement {
    view()
}

type Flag = bool;

#[derive(Debug, Clone, PartialEq, Props)]
struct FramedProps {
    bordered: Flag,
    open: bool,
}

#[component]
fn Framed(_props: FramedProps) -> impl IntoElement {
    view()
}

#[test]
fn private_fields_and_aliased_booleans_are_counted() {
    let mut registry = Registry::new();
    registry.register::<Wide>().register::<Framed>();
    assert_eq!(
        violations(&registry),
        [
            "Framed.bordered is an appearance boolean (boolean)",
            "Wide has 9 props"
        ]
    );
}
