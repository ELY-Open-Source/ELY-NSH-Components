//! Aliases: a listed name exported as one Variant of the component it merged into.

/// `alias!(Target, TargetVariant::Name, Name)`: the component `Name`, `Target` with its look fixed to that Variant.
#[macro_export]
macro_rules! alias {
    ($target:ty, $variant:expr, $(#[doc = $doc:literal])* $name:ident) => {
        $(#[doc = $doc])*
        pub struct $name;

        impl ::nsh_core::element::Component for $name {
            type Props = <$target as ::nsh_core::element::Component>::Props;
            type Event = <$target as ::nsh_core::element::Component>::Event;
            const METHODS: ::nsh_core::element::Methods =
                <$target as ::nsh_core::element::Component>::METHODS;
            const DOC: &'static str = concat!($($doc),*);

            fn view(
                mut props: Self::Props,
                cx: ::nsh_core::element::Scope<Self::Event>,
            ) -> impl ::nsh_core::element::IntoElement {
                props.variant = ($variant).into();
                <$target as ::nsh_core::element::Component>::view(props, cx)
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use nsh_core::prelude::*;

    use crate::{Knob, KnobVariant};

    alias!(
        Knob,
        KnobVariant::Default,
        #[doc = "A knob under another name."]
        Rotary
    );

    #[test]
    fn an_alias_registers_beside_its_target_under_its_own_name() {
        let mut registry = Registry::new();
        registry.register::<Knob>().register::<Rotary>();
        assert_eq!(format!("{registry:?}").matches("Rotary").count(), 1);
        assert_eq!(<Rotary as Component>::DOC, "A knob under another name.");
    }
}
