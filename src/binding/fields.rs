//! Screens and rows of a list that say what they show by field name
//! (`#[derive(Fields)]`, `shows`, `rows`).
use super::*;
use crate::prelude::*;
use bevy::prelude::*;

/// Something whose fields can be bound by name: a component (`shows`) or an
/// item of a list (`rows`). Derive it. For an item, mark what tells it from
/// the others with `#[key]`.
pub trait Fields: Sized {
    /// What it is drawn from: keys as they are, other fields as [`Field`].
    type Live;
    fn live(&self, at: &FieldsAt) -> BindingResult<Self::Live>;
}

/// An item of a list, told from the others by its `#[key]` fields.
pub trait Keyed: Fields {
    type Key: std::hash::Hash;
    fn key(&self) -> Self::Key;
}

/// Where fields are kept: in a component, or in the item of a row.
pub struct FieldsAt { entity: Entity, component: &'static str, within: &'static str }

impl FieldsAt {
    pub(crate) fn component<T: Component + bevy::reflect::TypePath + crate::prelude::Reactive>(entity: Entity) -> Self {
        Self { entity, component: __macro_support::component_name::<T>(), within: "" }
    }
    pub(crate) fn row(row: Entity) -> Self { Self { within: "value.", ..Self::component::<ReactiveView>(row) } }
}

/// A field of a screen or of a row's item: what it is now, and where it can be followed.
/// As the source of a binding it stays up to date.
#[derive(Clone)]
pub struct Field<T> {
    pub now: T,
    path: TypedBindingPath<T>,
}

impl<T: Clone> Field<T> {
    /// For `#[derive(Fields)]`: `name` must be the field that `get` reads.
    #[doc(hidden)]
    pub fn at<Item>(at: &FieldsAt, name: &str, item: &Item, get: impl Fn(&Item) -> &T) -> BindingResult<Self> {
        let path = BindingPath::new(at.entity, at.component, Some(&format!("{}{name}", at.within)))?;
        Ok(Self { now: get(item).clone(), path: TypedBindingPath::from_projection(path, get) })
    }
}

impl<T> IntoBindingPath for Field<T> {
    type Value = T;
    fn into_binding_path(self) -> anyhow::Result<BindingPath> { self.path.into_binding_path() }
}

impl<T> IntoBindingPath for &Field<T> {
    type Value = T;
    fn into_binding_path(self) -> anyhow::Result<BindingPath> { self.path.clone().into_binding_path() }
}

impl Field<bool> {
    /// Other words while it is so and while it isn't.
    pub fn says(&self, so: &'static str, not_so: &'static str) -> BindingExpr<String> {
        process((self,), move |is_so: bool| Ok(if is_so { so } else { not_so }.to_string()))
    }
}

/// `!&screen.is_leaving`
/// True while it is false.
impl std::ops::Not for BindingExpr<bool> {
    type Output = BindingExpr<bool>;
    fn not(self) -> Self::Output { process((self,), |is_so: bool| Ok(!is_so)) }
}
impl std::ops::Not for &Field<bool> {
    type Output = BindingExpr<bool>;
    fn not(self) -> BindingExpr<bool> { process((self,), |is_so: bool| Ok(!is_so)) }
}

/// What can have something in it (`while_any`, `while_none`).
pub trait HasAny { fn has_any(&self) -> bool; }
impl<T> HasAny for Vec<T> { fn has_any(&self) -> bool { !self.is_empty() } }
impl HasAny for String { fn has_any(&self) -> bool { !self.is_empty() } }

/// Words for a label: as they are, or bound.
pub trait IntoWords {
    fn show(self, label: &mut EntityBuilder);
}
impl IntoWords for &str {
    fn show(self, label: &mut EntityBuilder) { self.to_string().show(label) }
}
impl IntoWords for &String {
    fn show(self, label: &mut EntityBuilder) { self.clone().show(label) }
}
impl IntoWords for String {
    fn show(self, label: &mut EntityBuilder) { label.upsert(move |label: &mut TextLabel| label.text = self); }
}
/// The words are there at once, so the row has its height from the start.
impl IntoWords for Field<String> {
    fn show(self, label: &mut EntityBuilder) { self.now.clone().show(label); self.path.show(label); }
}
impl IntoWords for &Field<String> {
    fn show(self, label: &mut EntityBuilder) { self.clone().show(label) }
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
