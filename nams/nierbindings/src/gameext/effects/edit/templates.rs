use super::super::EffectError;
use super::super::bank::EffArchive;
use super::file::EffectFile;

/// A vanilla effect a new effect can start from. Every one but the vector field lies in the core
/// package, whose textures and models are always loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    PlainSprite,
    Burst,
    SpriteOnBone,
    LayeredTexture,
    ShaderModel,
    Particles,
    Trail,
    ModelSpawner,
    LayeredEffect,
    Light,
    RadialBlur,
    CameraShake,
    Sound,
    LensFlare,
    GpuParticles,
    VectorField,
}

impl Template {
    pub const ALL: [Template; 16] = [
        Template::PlainSprite,
        Template::Burst,
        Template::SpriteOnBone,
        Template::LayeredTexture,
        Template::ShaderModel,
        Template::Particles,
        Template::Trail,
        Template::ModelSpawner,
        Template::LayeredEffect,
        Template::Light,
        Template::RadialBlur,
        Template::CameraShake,
        Template::Sound,
        Template::LensFlare,
        Template::GpuParticles,
        Template::VectorField,
    ];

    /// The package and number of the vanilla effect.
    pub const fn source(self) -> (&'static str, i32) {
        match self {
            Template::PlainSprite => ("core", 502),
            Template::Burst => ("core", 857),
            Template::SpriteOnBone => ("core", 542),
            Template::LayeredTexture => ("core", 119),
            Template::ShaderModel => ("core", 86),
            Template::Particles => ("core", 927),
            Template::Trail => ("core", 225),
            Template::ModelSpawner => ("core", 177),
            Template::LayeredEffect => ("core", 226),
            Template::Light => ("core", 410),
            Template::RadialBlur => ("core", 200),
            Template::CameraShake => ("core", 798),
            Template::Sound => ("core", 320),
            Template::LensFlare => ("core", 79),
            Template::GpuParticles => ("core", 845),
            Template::VectorField => ("et0100", 10),
        }
    }
}

impl EffectFile {
    /// A copy of the template's records, read from its package.
    pub fn from_template(template: Template) -> Result<Self, EffectError> {
        let (package, no) = template.source();
        EffectFile::open(EffArchive::package(package)?.est(no)?)
    }
}
