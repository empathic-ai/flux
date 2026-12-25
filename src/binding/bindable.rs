use crate::prelude::*;
use bevy::{
    prelude::*,
    reflect::{list::DynamicList, map::DynamicMap, list::List, map::Map},
};
use derive_more::Debug;
use serde::{Deserialize, Serialize};
use smart_clone::SmartClone;

#[bevy_trait_query::queryable]
#[reflect_trait]
pub trait Bindable {
    fn get(&self) -> Box<dyn Reflect>;
    fn set(&mut self, value: Box<dyn Reflect>);
}

#[derive(Component)]
pub struct AutoBindable {
    pub value: Box<dyn Reflect>,
}

/// An owned presentation value of any reflected kind (including structs and collections).
#[derive(Component, Clone, Debug, Reflect, Reactive, Serialize, Deserialize)]
pub struct ReactiveView {
    pub value: Dynamic,
}

/// Tells which item of a list a row stands for, from the item itself.
pub type ListKey = std::sync::Arc<dyn Fn(&dyn PartialReflect) -> Option<u64> + Send + Sync>;

/// The [`ListKey`] of a row.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct ReactiveListKey(pub u64);

/// Renders a list as children, in its order. Rows carry `ReactiveView`.
/// Rows of unchanged items stay as they are, wherever they move. A changed item
/// gets a new row, or, with a `key`, its row stays and gets the new value.
// TODO: Implement FromReflect for DynamicLists, similar to DynamicStructs
#[derive(Component, SmartClone, Debug, Reflect, Reactive, Serialize, Deserialize)]
pub struct ReactiveListView {
    #[clone(clone_with = "clone_dynamic_list")]
    #[serde(with = "dynamic_list_serde")]
    pub value: DynamicList,
    #[reflect(ignore)]
    #[serde(skip)]
    #[debug(skip)]
    pub create_entity_func: Option<EntityFunc>,
    #[reflect(ignore)]
    #[serde(skip)]
    #[debug(skip)]
    pub key: Option<ListKey>,
}

/// Renders a map snapshot as children. Rows carry `ReactiveMapKey` and `ReactiveView`.
/// Unchanged entries retain their children; changed entries rerun the renderer.
/// Iteration order is unspecified.
#[derive(Component, SmartClone, Debug, Reflect, Reactive, Serialize, Deserialize)]
pub struct ReactiveMapView {
    #[clone(clone_with = "clone_dynamic_map")]
    #[serde(with = "dynamic_map_serde")]
    pub value: DynamicMap,
    #[reflect(ignore)]
    #[serde(skip)]
    #[debug(skip)]
    pub create_entity_func: Option<EntityFunc>,
}

/// The map key for a row; its value lives in `ReactiveView.value`.
#[derive(Component, Clone, Debug, Reflect, Reactive, Serialize, Deserialize)]
pub struct ReactiveMapKey {
    pub value: Dynamic,
}
