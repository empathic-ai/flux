//! Implementation support for flux-derive's checked paths.
use crate::prelude::Id;
pub use bevy::prelude::Entity;
use bevy::{prelude::Component, reflect::TypePath};

/// Bindings only see components that are `Reactive`. They must also be added,
/// with `add_reactive`: debug builds remember the type, to tell if one isn't.
pub fn component_name<T: Component + TypePath + crate::prelude::Reactive>() -> &'static str {
    let name = T::short_type_path();
    #[cfg(debug_assertions)]
    NAMED.lock().unwrap_or_else(|named| named.into_inner()).insert(name, std::any::TypeId::of::<T>());
    name
}

#[cfg(debug_assertions)]
static NAMED: std::sync::Mutex<std::collections::BTreeMap<&'static str, std::any::TypeId>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// The type of a component that a path was made for. Unknown in release builds.
pub(crate) fn named(component: &str) -> Option<std::any::TypeId> {
    #[cfg(debug_assertions)]
    return NAMED.lock().unwrap_or_else(|named| named.into_inner()).get(component).copied();
    #[cfg(not(debug_assertions))]
    { let _ = component; None }
}
mod sealed {
    use super::Id;
    pub trait IdReference {}
    impl IdReference for Id {}
    impl IdReference for Option<Id> {}
}
pub fn assert_id<T: sealed::IdReference>(_: &T) {}
