//! Effects: the particles, glows and other visuals that objects, rooms and animations show.
//!
//! # What an effect is
//!
//! An effect is an `.est` file, a list of records. Each record is one emitter of particles, a
//! light, a model or another visual, and says what it follows: the entity it plays on, one of
//! that entity's bones, or the point in the world where it started. Records come in layers: a
//! play starts the outer layer, and some records start further layers of the same file. A record
//! with a length of 0 emits until it is faded out.
//!
//! # Banks
//!
//! Effects live in banks and are numbered there; [`EffectRef`] is one effect of one bank. Every
//! object has its own bank, `effect/<object>.eff` (`effect/em1000.eff` for the enemy `em1000`),
//! and so do phases, rooms, events and maps. Three global banks belong to no one: core, which
//! every object draws from, debug, and the editor bank, where NAMS keeps its own effects.
//!
//! # Playing
//!
//! A [`Playback`] owns what it plays: the effects last as long as it does, and dropping it ends
//! them on the next esp tick, so keep it next to the entity it plays on. [`Place`] says where: on an entity,
//! where the records follow the entity or its bones, or at a point in the world, where only the
//! world records start. Fading out lets the effects run down instead. Effects are started from an
//! update lane or at the start of the scene frame, never from a render or audio callback.
//!
//! # Three ways to an effect
//!
//! 1. An effect of a bank as it is. Nothing is copied; it plays from its bank.
//! 2. A file the mod ships as `effects/<name>.est`. When the mod loads it goes into the editor bank
//!    under `<mod>:<name>`, an [`EffectName`], and a [`ModEffectHandle`] plays it.
//! 3. A changed copy of another bank's effect, a [`Variant`]: some of its records, moved onto a
//!    bone or into the world, shifted or cut short. The copy is read from the archive on disk and
//!    put into the editor bank under a name, so it plays whether or not its bank is loaded.
//!
//! A file put into the editor bank goes in at the start of the next frame; until then its handle
//! starts nothing. Plugins provide and play effects the same way, through the registry NAMS
//! shares with every plugin.
//!
//! # Seq files
//!
//! An animation clip can come with a seq file, `<clip>_<n>_seq.bxm`: keys at times of the clip
//! that play effects and sounds, shake the controller, switch hit boxes and show or hide meshes.
//! An effect key names a bank and a number, a bone, and how the effect ends with the clip: fading
//! out, ending at once, or playing on. The bone moves only the records made to take the bone of
//! whoever plays them. With `EffName="<mod>:<name>"` the key plays one of NAMS's own effects
//! instead, which is how a clip plays a changed copy; the motion editor writes the key that way.
//!
//! # Examples
//!
//! An effect of a bank as it is:
//!
//! ```ignore
//! glow.play(&GlobalBank::Core.effect(GLOW_CORE), Place::On { entity, offset }, 1.0);
//! ```
//!
//! A file a mod ships as `effects/<name>.est`:
//!
//! ```ignore
//! let effect = "mymod:name".parse::<EffectName>()?.handle();
//! playback.play(&effect, Place::On { entity, offset }, 1.0);
//! ```
//!
//! A changed copy, put into the editor bank once and played by its handle:
//!
//! ```ignore
//! let explosion = Variant::of(&GlobalBank::Core.effect(EXPLOSION_CORE))?
//!     .in_world()
//!     .stopping_after(MAX_EFFECT_FRAMES)
//!     .provide(&EffectName::new("nams", "creeper_explosion")?)?;
//! playback.play(&explosion, Place::World { pos }, scale);
//! ```
//!
//! An effect key of a seq file that plays one of NAMS's own effects:
//!
//! ```xml
//! <Seq StartTime="…" ControlType="…" EffName="mymod:spark" PartsNo="…" Scale="1" />
//! ```

pub mod bank;
pub mod edit;
pub mod effect_area;
pub mod effect_light;
pub mod effect_resource;
pub mod effect_textures;
mod error;
pub mod esp_view;
mod hang;
mod handle;
mod name;
pub mod particlesocketext;
mod play;
mod variant;

pub use error::EffectError;
pub use hang::{Attach, HangOn, HangRequest, Hangable, HungEffect, HungSource, Lasts};
pub use handle::{EffectRef, Playable, Readable};
pub use name::{EffectName, ModEffectHandle};
pub use play::{Place, Playback};
pub use variant::{Anchor, OUTER_LAYER, Variant};
