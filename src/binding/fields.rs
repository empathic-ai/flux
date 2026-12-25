//! Rows of a list that say what they show by field name (`#[derive(Fields)]`, `rows`).
use super::*;
use crate::prelude::*;
use bevy::prelude::*;

/// An item of a list whose rows bind to its fields. Derive it, and mark what
/// tells one item from another with `#[key]`.
pub trait Fields: Sized {
    type Key: std::hash::Hash;
    /// The item as its row sees it: keys as they are, other fields as [`Field`].
    type Live;
    fn key(&self) -> Self::Key;
    fn live(&self, row: Entity) -> BindingResult<Self::Live>;
}

/// A field of a row's item: what it is now, and where it can be followed.
/// As the source of a binding it stays up to date.
#[derive(Clone)]
pub struct Field<T> {
    pub now: T,
    path: TypedBindingPath<T>,
}

impl<T: Clone> Field<T> {
    /// For `#[derive(Fields)]`: `name` must be the field that `get` reads.
    #[doc(hidden)]
    pub fn of_row<Item>(row: Entity, name: &str, item: &Item, get: impl Fn(&Item) -> &T) -> BindingResult<Self> {
        let path = BindingPath::new(row, __macro_support::component_name::<ReactiveView>(), Some(&format!("value.{name}")))?;
        Ok(Self { now: get(item).clone(), path: TypedBindingPath::from_projection(path, get) })
    }
}

impl<T> IntoBindingPath for Field<T> {
    type Value = T;
    fn into_binding_path(self) -> anyhow::Result<BindingPath> { self.path.into_binding_path() }
}

/// Words for a label: as they are, or bound.
pub trait IntoWords {
    fn show(self, label: &mut EntityBuilder);
}
impl IntoWords for &str {
    fn show(self, label: &mut EntityBuilder) { self.to_string().show(label) }
}
impl IntoWords for String {
    fn show(self, label: &mut EntityBuilder) { label.upsert(move |label: &mut TextLabel| label.text = self); }
}
/// The words are there at once, so the row has its height from the start.
impl IntoWords for Field<String> {
    fn show(self, label: &mut EntityBuilder) { self.now.clone().show(label); self.path.show(label); }
}
impl IntoWords for TypedBindingPath<String> {
    fn show(self, label: &mut EntityBuilder) { label.bind_from(self, component_path!(TextLabel.text)); }
}
impl IntoWords for BindingResult<TypedBindingPath<String>> {
    fn show(self, label: &mut EntityBuilder) { label.bind_from(self, component_path!(TextLabel.text)); }
}
impl IntoWords for BindingExpr<String> {
    fn show(self, label: &mut EntityBuilder) { label.bind_from(self, component_path!(TextLabel.text)); }
}
