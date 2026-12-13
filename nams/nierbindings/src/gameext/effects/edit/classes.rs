use EspFamily::{
    Control, Environment, Model, Other, Parent, Screen, ShaderModel, Sprite, Strip, Swarm,
};

/// Roughly what an effect class does, for grouping the classes in a picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EspFamily {
    /// Camera-facing sprites and tiled planes.
    Sprite,
    /// Classes that start other effects or steer the effects around them.
    Control,
    /// Models.
    Model,
    /// Models drawn with an effect shader.
    ShaderModel,
    /// Trails and strips.
    Strip,
    /// Many particles or models from one record.
    Swarm,
    /// Lights, screen filters, blurs, flares and camera shake.
    Screen,
    /// Sound, wind, vector fields and GPU particles.
    Environment,
    /// Classes that change the model they play on.
    Parent,
    /// Not grouped yet, and the dead classes.
    Other,
}

/// An effect class, picked by a record's `PART.espId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EspClass {
    pub id: u16,
    pub family: EspFamily,
    /// Whether the class can start. The start of a dead class always fails, so its records never
    /// show.
    pub live: bool,
}

const fn live(id: u16, family: EspFamily) -> EspClass {
    EspClass {
        id,
        family,
        live: true,
    }
}

const fn dead(id: u16) -> EspClass {
    EspClass {
        id,
        family: Other,
        live: false,
    }
}

/// Every class a record can pick, by id. A record with an id not in here starts nothing.
pub const ESP_CLASSES: [EspClass; 92] = [
    live(0, Sprite),
    live(1, Control),
    live(2, Model),
    live(3, Strip),
    live(4, Strip),
    live(5, Strip),
    live(6, Strip),
    live(7, Sprite),
    live(8, Screen),
    live(9, Screen),
    live(10, Sprite),
    dead(11),
    dead(12),
    live(13, Sprite),
    live(14, Strip),
    live(15, Model),
    live(16, Model),
    live(17, Screen),
    live(18, Screen),
    live(19, Screen),
    live(20, Screen),
    live(21, Strip),
    dead(23),
    live(24, Strip),
    live(25, Environment),
    live(26, Environment),
    live(27, Strip),
    live(28, Strip),
    live(29, Strip),
    live(30, Other),
    live(31, Strip),
    live(32, Model),
    live(33, Strip),
    live(34, Strip),
    live(35, Other),
    live(36, Strip),
    live(37, Model),
    dead(38),
    live(39, Sprite),
    live(40, Swarm),
    live(41, Swarm),
    live(42, Swarm),
    live(43, Swarm),
    live(44, Screen),
    live(45, Swarm),
    live(47, Model),
    live(48, Swarm),
    live(49, Model),
    live(50, Strip),
    live(51, Control),
    live(52, Control),
    live(53, Model),
    live(55, Swarm),
    live(61, ShaderModel),
    live(62, ShaderModel),
    live(63, ShaderModel),
    live(70, Sprite),
    live(71, Strip),
    live(80, Environment),
    live(81, Environment),
    live(90, Control),
    live(100, Control),
    live(101, Strip),
    live(102, Strip),
    live(103, Parent),
    live(105, Control),
    live(106, Parent),
    dead(107),
    live(108, Model),
    live(109, Screen),
    live(110, Strip),
    live(111, Screen),
    live(112, Swarm),
    dead(113),
    live(114, Screen),
    live(115, Strip),
    dead(116),
    live(117, Screen),
    live(118, Strip),
    live(119, Screen),
    live(120, Other),
    live(121, Other),
    dead(122),
    live(123, ShaderModel),
    live(125, Control),
    live(126, Strip),
    live(134, Sprite),
    live(150, Screen),
    live(151, Parent),
    dead(160),
    dead(161),
    live(170, Environment),
];

/// The class `id` picks; `None` for an id no class has.
pub fn esp_class(id: u16) -> Option<&'static EspClass> {
    ESP_CLASSES.iter().find(|class| class.id == id)
}
