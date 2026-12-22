//! Animation: the clips an actor plays and the tree that blends them.
//!
//! An actor's clips are mot files, shipped in its archives and named by a short text such as
//! `0024`. The animation manager plays them as a tree of nodes: a leaf plays 1 clip, the nodes
//! above blend their children, and a new clip on a slot fades the old one out. The tree has
//! 16 handler slots; slot 0 carries the actor's main clip.
//!
//! # The files
//!
//! 2B's dodge roll, both files in `pl000f.dat`:
//!
//! ```text
//! pl0000_0024.mot          the clip: frame count, keyed values of every animated bone
//! pl0000_0024_0_seq.bxm    what happens while it plays, on a time line
//! ```
//!
//! In the seq file the dodge sound starts at second 0 and the footsteps follow. An attack clip
//! places its hit box on a bone the same way.
//!
//! An enemy's clip works alike: `em1080_0000.mot` in `em1080.dat`.
//!
//! # States and clips
//!
//! An actor animates on 2 levels, and a 3rd piece moves it:
//!
//! ```text
//!   state machine (every frame)                 Behavior
//!   ┌──────────────────────────┐                ┌──────────────────────────────┐
//!   │ runs the handler of the  │◀── reads ──────│ state          e.g. Dodge    │
//!   │ current state            │                │ sub_state      step, 0 first │
//!   └────────────┬─────────────┘                │ sub_sub_state  free value    │
//!                │ step 0: start clip(s)        │ state_variant  free value    │
//!                │ every frame: tick + root     └──────────────────────────────┘
//!                │ motion, "done?" → next state
//!                ▼
//!   animation manager (each actor has its own)
//!   ┌───────────────────────────────────────────────────────────────┐
//!   │ motion packs: where clips are found     (see "Clip names")    │
//!   │ node tree:    what plays right now      (see "Slots")         │
//!   └──────────────┬────────────────────────────────────────────────┘
//!                  │ each clip's seq file runs with it
//!                  ▼
//!   pl0000_0024_0_seq.bxm: sounds, hit boxes, flag tracks on the clip's time line
//! ```
//!
//! The upper level is the state, 4 values on `Behavior`. `state` names what the actor is
//! doing (standing, running, a dodge, being held). `sub_state` is the step inside it: 0 when
//! the state is entered, then counted up by the state's handler. `sub_sub_state` and
//! `state_variant` are 2 more values handed along with the state; what they mean is up to the
//! handler that reads them. Changing the state saves the old 4 values on the actor as its
//! previous state and writes the new ones. For the player it also runs a short leave step for
//! the old state and an enter step for the new one (resets, sounds, sometimes a different
//! starting `sub_state`). It starts no clip: the state's handler does that. The actor's state
//! machine runs the handler of the current state every frame, and only that one: the player's
//! movement state machine for its own states, a plugin's handler for a state the plugin added.
//!
//! The lower level is the animation manager. Each actor has its own, with its own packs, tree,
//! slots and seq files; the pod's manager is not 2B's.
//!
//! # Clip names
//!
//! A clip is a `.mot` file inside an archive. The name passed to the manager is text, not a
//! number: `"0024"` is the 4 characters `0`, `0`, `2`, `4`. Its shape decides where it is
//! looked for:
//!
//! ```text
//!   name passed            file looked for                  where
//!   ─────────────────────  ───────────────────────────────  ──────────────────────────────
//!   "0024", "e010"         <prefix>_0024.mot                each pack in order, 0 to 3,
//!   starts with a digit,   ("024" is tried as "0024"        with that pack's own prefix
//!   or 4 characters at most  first)
//!   "pl0000_0024"          pl0000_0024.mot                  each pack in order, 0 to 3
//!   "em/em1076.dat/x"      em/em1076.dat/x.mot              the file system, any archive
//!
//!   a pack = 1 archive + 1 prefix, set together:
//!
//!   pack  archive  prefix   added by
//!   0     own      own      spawn
//!   1     pl000f   pl0000   the class at spawn: a player model adds its clip archive
//!   2     wpf001   wpf001   the class at spawn: a weapon adds its weapon-class archive
//!   3     …        …        empty until a class adds one
//!
//!   "0024" on this actor: pack 0 → <own>_0024.mot, pack 1 → pl000f.dat/pl0000_0024.mot, …
//! ```
//!
//! The clip's seq file is looked up the same way, always as `<name>_0_seq.bxm`; this lookup
//! never builds another number than `_0`. It holds the clip's sound track, its attack track
//! (the hit boxes) and its flag tracks: bit flags that are on during given stretches of the
//! clip. Every tick the actor reads 2 layers of flag tracks, combined over all clips that play,
//! into 2 flag words of its own.
//!
//! # Slots
//!
//! Every clip that plays is a node under 1 root. The root plays all its children at the same
//! time. A slot is a label on 1 of those nodes, so a caller can say "the clip I play here" and
//! later replace it, ask whether it is done or how far it is, change its speed or stop it:
//!
//! ```text
//!   play "0024" on slot 0 while slot 0 holds "0010", fade 0.1 s
//!
//!   before                              after
//!   root                                root
//!    ├─ "0010" ◀── slot 0                ├─ "0010"           no label, weight 0 at once,
//!    │                                   │                    removed on the next tick
//!    └─ "e010" ◀── slot 2                ├─ "0024" ◀── slot 0   fades in over 0.1 s
//!                                        └─ "e010" ◀── slot 2   untouched
//!
//!   slot 0      the actor's main clip
//!   slot 1-15   further clips beside it
//!   slot -1     no label: the clip is added and the call returns the node's handle
//!   above 15    read as such a handle
//! ```
//!
//! Only the clip's own state handler should play on slot 0. While a plugin's state is the
//! current one, the vanilla state handlers do not run, so they do not touch slot 0; any other
//! code that plays on slot 0 replaces the plugin's clip the same way.
//!
//! A handle is an entry in 1 table shared by every actor. It is valid while its node exists:
//! a node stopped without fade is removed at once, a fading node once it has faded out. A
//! handle whose node is gone finds nothing, so a call with it does nothing ("done" answers
//! yes, "how far" answers -1). A clip that lost its label to a newer clip on the same slot can
//! still be reached by its handle until it has faded out.
//!
//! # How clips mix
//!
//! A clip only moves the bones it has curves for. Where several clips move the same bone, the
//! bone is built in 3 passes, sorted by the `MotionNodeFlags` each clip was started with:
//!
//! ```text
//!   bone "spine", 3 clips play
//!
//!   pass 1  normal clips          "0010" weight 1, "0024" weight 1
//!           weighted average      → half "0010", half "0024"
//!
//!   pass 2  Overlay clips         "e010" weight 0.5
//!           pull toward them      → the result of pass 1, moved halfway to "e010"
//!           by their summed weight, at most 1, so weight 1 replaces
//!
//!   pass 3  Additive clips        each clip's offset from the bind pose
//!           add on top
//! ```
//!
//! 2 normal clips on different slots that move the same bones therefore average; a clip that
//! has to win takes `Overlay`, a clip that layers a motion over the rest takes `Additive`.
//! When stopped, an `Overlay` or `Additive` clip loses weight over its fade time until it is
//! removed; a normal clip drops to weight 0 at once.
//!
//! # Blend nodes
//!
//! A blend node takes a slot like a clip and holds clips under it instead of under the root.
//! Each clip is added under it at a place of 3 numbers, and may take a slot of its own as
//! well. The node holds a blend point of 3 numbers, turns point and places into the clips'
//! weights, and moves the actor by the root motion of its clips averaged by the same weights.
//! There are 2 kinds:
//!
//! ```text
//!   grid blend node ◀── slot 3          point (0.25, 0, 0)
//!    ├─ "0100"  at (0, 0, 0)            weight 0.75
//!    └─ "0101"  at (1, 0, 0)            weight 0.25
//!
//!   weight = (1 - |dx|) × (1 - |dy|) × (1 - |dz|) for a clip within 1 of the point on every
//!   axis, else 0; then the weights are scaled to sum 1
//!
//!
//!   ring blend node ◀── slot 3          point (x 0.5, direction 30°, y 0)
//!    ├─ "0200"  at (0,   0°, 0)  ┐ corner (0, 0) gets 0.5, shared by the 2 clips whose
//!    ├─ "0201"  at (0,  90°, 0)  ┘ directions lie either side of 30°: 0.33 and 0.17
//!    ├─ "0300"  at (1,   0°, 0)  ┐ corner (1, 0) gets 0.5, shared the same way
//!    └─ "0301"  at (1,  90°, 0)  ┘
//!
//!   x and y of the clips are whole numbers; the 4 corners around the point's (x, y) share
//!   the weight bilinearly, and at each corner the 2 clips nearest the point's direction,
//!   1 on each side, share the corner's weight linearly by angle
//! ```
//!
//! # Ticking and root motion
//!
//! Clips advance when the actor's state handler calls the tick with root motion: 1 function
//! for the player, 1 for enemies. Every vanilla state handler calls it once per frame:
//!
//! ```text
//!   1. set the speed of slot 0                   (1st argument)
//!   2. remember position and heading
//!   3. advance every clip by 1 frame             the clip moves the root bone, and with it
//!                                                the actor
//!   4. take the move from step 2 to step 3, in the actor's own frame:
//!        forward and sideways × 2nd argument
//!        up and down          × 3rd argument
//!   5. heading change         × 4th argument
//! ```
//!
//! A factor of 0 cancels that part of the move: the clip still plays, the actor stays in place
//! on that axis. A handler that never calls the tick gets no root motion.
//!
//! # Playing
//!
//! The archive loads with the object. A state starts its clip on slot 0 in step 0 and ticks it
//! every frame after; with the factors 0 the clip plays and the player stays in place:
//!
//! ```ignore
//! if pl.sub_state == 0 {
//!     pl.play_animation_once(c"0024", Some(AnimSlot::PRIMARY), 0.0, MotionNodeFlags::None, 1.0, -1.0, 1.0);
//!     pl.sub_state = 1;
//! }
//! pl.tick_anim_with_root_motion(1.0, 0.0, 0.0, 0.0);
//! ```

mod actors;
mod attacks;
mod clips;
pub mod exp;
pub mod mot;
mod node_tables;
mod nodes;
mod seq_file;
mod seq_writer;
mod seqs;
mod slots;
pub mod sop;
mod weapons;

pub use actors::AnimSlotState;
pub use attacks::{AttackEntry, SeqAttackVolume};
pub use clips::ClipInfo;
pub use nodes::{NodeDowncast, NodeDowncastMut, NodeKind};
pub use seq_file::{
    MOD_EFFECT_SOURCE, SeqAttack, SeqEffect, SeqFile, SeqFlags, SeqMesh, SeqSound, SeqSpeed,
    SeqVibration,
};
pub use slots::{ANIM_SLOT_COUNT, AnimSlot};
