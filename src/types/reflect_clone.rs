use bevy_reflect::PartialReflect;

/// The message used when a reflected value cannot be turned into a dynamic copy.
///
/// Since Bevy 0.20 that conversion returns a `Result`. It only fails when an
/// opaque value inside can't be cloned through reflection, which is a
/// programming error for the types Flux binds.
pub const REFLECT_CLONE_FAILED: &str = "reflected value could not be cloned (an opaque value inside does not support reflect_clone)";

/// `clone_value` for any reflected value.
///
/// Bevy removed `PartialReflect::clone_value` in favour of `to_dynamic`, which
/// now returns a `Result`. This keeps the old behaviour: a dynamic copy of the
/// value, panicking only in the same cases the old method did.
pub trait CloneValue {
    /// Returns a dynamic copy of this value.
    fn clone_value(&self) -> Box<dyn PartialReflect>;
}

impl<T: PartialReflect + ?Sized> CloneValue for T {
    fn clone_value(&self) -> Box<dyn PartialReflect> {
        self.to_dynamic().expect(REFLECT_CLONE_FAILED)
    }
}

/// Clones a [`DynamicList`](bevy_reflect::list::DynamicList), for `#[clone(clone_with = ...)]`.
pub fn clone_dynamic_list(list: &bevy_reflect::list::DynamicList) -> bevy_reflect::list::DynamicList {
    use bevy_reflect::list::List;
    list.to_dynamic_list().expect(REFLECT_CLONE_FAILED)
}

/// Clones a [`DynamicMap`](bevy_reflect::map::DynamicMap), for `#[clone(clone_with = ...)]`.
pub fn clone_dynamic_map(map: &bevy_reflect::map::DynamicMap) -> bevy_reflect::map::DynamicMap {
    use bevy_reflect::map::Map;
    map.to_dynamic_map().expect(REFLECT_CLONE_FAILED)
}

/// Clones a [`DynamicStruct`](bevy_reflect::structs::DynamicStruct), for `#[clone(clone_with = ...)]`.
pub fn clone_dynamic_struct(
    value: &bevy_reflect::structs::DynamicStruct,
) -> bevy_reflect::structs::DynamicStruct {
    use bevy_reflect::structs::Struct;
    value.to_dynamic_struct().expect(REFLECT_CLONE_FAILED)
}
