mod interact_state;
mod ui_components;
pub use ui_components::*;
// Explicit so it wins over `bevy::prelude::*`, which still exports Bevy's deprecated button.
pub use ui_components::Button;

use crate::prelude::*;
use bevy::{ecs::system::SystemId, prelude::*};
pub use interact_state::*;
use serde::{Deserialize, Serialize};
use std::clone::Clone;
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Component)]
pub struct Slider {
    pub fill_entity: Option<Entity>,
    pub percent: f32,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, Copy, Reflect, PartialEq, Eq)]
pub enum Anchor {
    UpperLeft = 0,
    UpperCenter = 1,
    UpperRight = 2,
    MiddleLeft = 3,
    #[default]
    MiddleCenter = 4,
    MiddleRight = 5,
    LowerLeft = 6,
    LowerCenter = 7,
    LowerRight = 8,
}

#[derive(bevy::prelude::Component)]
pub struct GoogleLoginButton {}

#[derive(bevy::prelude::Component, Debug, Default)]
#[require(Control)]
pub struct BluetoothButton {
    pub is_initialized: bool,
}

#[derive(bevy::prelude::Component, Debug)]
pub struct StripePaymentElement {
    pub FormEntity: Entity,
    pub SubmitEntity: Entity,
}

#[derive(bevy::prelude::Component, Debug)]
pub struct NativeInteraction {}

#[derive(Debug, Clone, Serialize, Deserialize, Component, Reflect, Reactive)]
#[cfg_attr(feature = "bevy_ui", require(Node))]
#[cfg_attr(not(feature = "bevy_ui"), require(Transform, BackgroundColor))]
#[component(summary_tick)]
pub struct Control {
    pub name: String,
    pub Type: String,
    pub content: String,
    pub width: f32,
    pub height: f32,
    pub fixed_width: f32,
    pub fixed_height: f32,
    pub expand_width: bool,
    pub expand_height: bool,
    pub anchor_min: Vec2,
    pub anchor_max: Vec2,
    pub LocalPosition: Vec2,
    pub BorderRadius: Vec4,
    pub BorderWidth: i32,
    pub Pivot: Anchor,
    pub is_visible: bool,
    // Right, bottom, left, top
    pub Padding: Vec4,
    pub FitHeight: bool,
    pub FitWidth: bool,
    pub UseBackground: bool,
    pub ScrollTop: f32,
    pub is_overflow: bool,
    pub stretch: bool,
    pub ignore_layout: bool,
    pub use_blur: bool,
    pub z_index: Option<u32>,
}

#[derive(Component, Debug, Default)]
pub struct BWindow {}

#[derive(Component, Debug, Default)]
pub struct Router {}

#[derive(Component, Debug)]
pub struct Route {
    pub name: String,
}

/// A list whose [`ReorderItem`] children can be dragged into another order,
/// or moved with the arrow keys. The renderer moves the row and its place in
/// [`Children`], then triggers [`Reordered`] on the list; the app saves the
/// new order and doesn't need to rebuild the list. Drawn by the DOM renderer
/// so far. The items are stacked top to bottom, or stand side by side in a
/// horizontal list (an `HList`), which scrolls along near its ends.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct ReorderList;

/// A movable row of a [`ReorderList`].
#[derive(Component, Debug, Default, Clone)]
pub struct ReorderItem {
    /// The row's name for screen readers.
    pub label: String,
}

/// The part of a [`ReorderItem`] that drags it by touch. With a mouse the
/// whole row drags; on a touch screen the rest of the row still scrolls. An
/// item without a handle is dragged once a finger has rested on it.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct ReorderHandle;

/// Triggered on a [`ReorderList`] after a person moved one of its rows.
#[derive(EntityEvent, Debug, Clone)]
pub struct Reordered {
    /// The list.
    pub entity: Entity,
    pub item: Entity,
    /// Positions among the list's rows.
    pub from: usize,
    pub to: usize,
}

/// Triggered on a routed view when it is shown.
#[derive(EntityEvent)]
pub struct ShowView {
    /// The view being shown.
    pub entity: Entity,
    pub params: HashMap<String, String>,
}

#[derive(Component, Debug)]
pub struct ToggleImageButton {
    pub image_on: String,
    pub image_off: String,
    pub is_on: bool,
}

#[derive(Component, Debug)]
pub struct Toggle {
    pub is_on: bool,
}

impl Anchor {
    pub fn vector_from_anchor(self) -> Vec2 {
        match self {
            Anchor::UpperLeft => Vec2::new(0.0, 0.0),
            Anchor::UpperCenter => Vec2::new(0.5, 0.0),
            Anchor::UpperRight => Vec2::new(1.0, 0.0),
            Anchor::MiddleLeft => Vec2::new(0.0, 0.5),
            Anchor::MiddleCenter => Vec2::new(0.5, 0.5),
            Anchor::MiddleRight => Vec2::new(1.0, 0.5),
            Anchor::LowerLeft => Vec2::new(0.0, 1.0),
            Anchor::LowerCenter => Vec2::new(0.5, 1.0),
            Anchor::LowerRight => Vec2::new(1.0, 1.0),
        }
    }
}

impl Default for Control {
    fn default() -> Self {
        Control {
            name: "".to_string(),
            Type: "div".to_string(),
            content: "".to_string(),
            width: 0.0,
            height: 0.0,
            fixed_width: -1.0,
            fixed_height: -1.0,
            expand_width: false,
            expand_height: false,
            anchor_min: Vec2::new(0.5, 0.5),
            anchor_max: Vec2::new(0.5, 0.5),
            LocalPosition: Vec2::new(0.0, 0.0),
            BorderRadius: Vec4::splat(0.0),
            BorderWidth: 0,
            Pivot: Anchor::MiddleCenter,
            is_visible: true,
            Padding: Vec4::new(0.0, 0.0, 0.0, 0.0),
            FitWidth: false,
            FitHeight: false,
            UseBackground: false,
            ScrollTop: 0.0,
            is_overflow: true,
            stretch: false,
            ignore_layout: false,
            use_blur: false,
            z_index: None,
        }
    }
}

impl Control {
    pub fn stretch(&mut self) {
        self.anchor_max = Vec2::new(1.0, 1.0);
        self.anchor_min = Vec2::new(0.0, 0.0);
    }
}

#[derive(Component, Debug, Default)]
pub struct Container {}

#[derive(Component, Debug)]
#[component(summary_tick)]
pub struct VList {
    pub spacing: f32,
    /// Sets whether flex items are forced onto one line or can wrap onto multiple lines.
    pub wrapped: bool,
    pub anchor: Anchor,
    pub stretch_children: bool,
}

impl Default for VList {
    fn default() -> Self {
        VList {
            spacing: 0.0,
            wrapped: false,
            anchor: Anchor::MiddleCenter,
            stretch_children: false,
        }
    }
}

#[derive(Component, Debug, Default)]
#[component(summary_tick)]
pub struct GridList {
    pub spacing: u32,
}

#[derive(Component, Debug, Default)]
pub struct ImageButton {
    pub image: Option<Entity>,
}

#[derive(Component, Default)]
pub struct BButton {
    //pub image: String,
    pub on_click: Option<SystemId>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, Copy, Reflect, PartialEq, Eq)]
pub enum InputType {
    #[default]
    Default,
    Password,
    PhoneNumber,
}

#[derive(Debug, Clone, Serialize, Deserialize, Component, Reflect, Reactive)]
#[component(summary_tick)]
pub struct InputField {
    /// Prevent user input; programmatic source refreshes remain allowed.
    #[serde(default)]
    pub read_only: bool,
    pub text: String,
    pub placeholder: String,
    pub input_type: InputType,
    pub font_size: f32,
    #[reflect(ignore)]
    #[serde(skip)]
    pub on_submitted: Option<SystemId>,
    #[reflect(ignore)]
    #[serde(skip)]
    pub on_focused: Option<SystemId>,
    #[reflect(ignore)]
    #[serde(skip)]
    pub on_unfocused: Option<SystemId>,
    pub alignment: Anchor,
    /// Accept several lines (a text area on platforms that support one).
    #[serde(default)]
    pub multiline: bool,
}

impl Default for InputField {
    fn default() -> Self {
        InputField {
            read_only: false,
            text: "".to_string(),
            placeholder: "".to_string(),
            input_type: InputType::Default,
            font_size: 16.0,
            on_submitted: None,
            on_focused: None,
            on_unfocused: None,
            alignment: Anchor::MiddleLeft,
            multiline: false,
        }
    }
}

#[derive(Component, Debug)]
#[component(summary_tick)]
pub struct HList {
    pub spacing: f32,
    pub wrapped: bool,
    pub anchor: Anchor,
    pub stretch_children: bool,
}

impl Default for HList {
    fn default() -> Self {
        HList {
            spacing: 0.0,
            wrapped: false,
            anchor: Anchor::MiddleCenter,
            stretch_children: false,
        }
    }
}

#[derive(Component, Debug, Default)]
pub struct Shadow {}

/// Style class names for renderers that have them (the DOM renderer sets the
/// element's `class` attribute, so an app stylesheet can add hover states,
/// borders and transitions). Space-separated; other renderers ignore it.
/// Reactive, so a binding can switch it (`component_path!(StyleClass.names)`).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Component, Reflect, Reactive)]
#[component(summary_tick)]
pub struct StyleClass {
    pub names: String,
}

/// What a picture or an icon-only button is, in words, for people using a
/// screen reader (the DOM renderer sets `aria-label`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Component, Reflect, Reactive)]
#[reflect(Component)]
#[component(summary_tick)]
pub struct AltText(pub String);

/// Renders a transparent element with an opaque CSS box shadow surrounding it.
/// The DOM renderer uses this to create a single composited cutout window.
#[derive(Component, Debug, Default)]
pub struct CutoutOverlay {}

#[derive(Debug, Clone, Serialize, Deserialize, Component, Reflect, Reactive)]
#[cfg_attr(feature = "bevy_ui", require(Node))]
#[cfg_attr(not(feature = "bevy_ui"), require(Transform, BackgroundColor))]
#[component(summary_tick)]
pub struct ImageRect {
    pub image: String,
    pub data: Vec<u8>,
    pub brightness: f32,
    pub multiply: bool,
    pub cover_background: bool,
    pub aspect_ratio: Option<f32>,
    pub is_nine_slice: bool,
    pub border_image_slice: Vec4,
    pub border_image_width: Vec4,
    /// Draw the image as a one-colour mask in this colour (for icons), in
    /// place of its own colours and `brightness`.
    #[serde(default)]
    pub tint: Option<Color>,
}

impl ImageRect {
    /// The colour to draw a one-colour icon in: `tint`, or for an SVG from
    /// the icon set ([`crate::icons`]) without one, white dimmed by
    /// `brightness`, as the old white PNG glyphs were. None for pictures.
    pub fn icon_tint(&self) -> Option<Color> {
        self.tint.or_else(|| crate::icons::is_set_file(&self.image).then(|| {
            let level = self.brightness.clamp(0.0, 1.0);
            Color::srgb(level, level, level)
        }))
    }
}

impl Default for ImageRect {
    fn default() -> Self {
        ImageRect {
            image: "".to_string(),
            data: vec![],
            brightness: 1.0,
            multiply: false,
            cover_background: false,
            aspect_ratio: None,
            is_nine_slice: false,
            border_image_slice: Vec4::ZERO,
            border_image_width: Vec4::ZERO,
            tint: None,
        }
    }
}

#[derive(Component, Debug, Default)]
pub struct VScroll {}

#[derive(Component, Debug)]
pub struct HScroll {}

#[derive(Component, Debug)]
pub struct IFrame {}

#[derive(Debug, Clone, Serialize, Deserialize, Component, Reflect, Reactive)]
#[component(summary_tick)]
pub struct TextLabel {
    pub text: String,
    pub font: String,
    pub font_size: f32,
    pub alignment: Anchor,
    pub color: Color,
    pub is_single_line: bool,
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_shadow: bool,
    pub is_3d: bool,
    pub font_weight: f32,
    pub line_height: Option<f32>,
}

impl Default for TextLabel {
    fn default() -> Self {
        TextLabel {
            text: "".to_string(),
            font: "Arial".to_string(),
            font_size: DEFAULT_FONT_SIZE,
            alignment: Anchor::MiddleCenter,
            color: Color::BLACK,
            is_single_line: false,
            is_bold: false,
            is_italic: false,
            is_shadow: false,
            is_3d: false,
            font_weight: 400.0,
            line_height: None,
        }
    }
}

/// Marks a label whose text is HTML written by the app itself. Without it a
/// label shows its text as plain text, so text from records or people can never
/// become markup or script. Never add it to a label that shows such text.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct TrustedMarkup;

/*
impl Node {
    pub fn new() -> Self {
        Self {
            parent: None,
            children: Mutex::new(Vec::<Node>::new())
        }
    }

    pub fn add_child(&mut self, node: Node) {
        self.children.lock().unwrap().push(node);
        //self.children.push(node);
    }
}

trait TNode {

}

impl TNode for Node {

}

pub struct Component<T> {
    parent: Option<Box<Node>>,
    children: Mutex<Vec<Node>>,
    value: T
}

impl<T> TNode for Component<T> {

}
*/
