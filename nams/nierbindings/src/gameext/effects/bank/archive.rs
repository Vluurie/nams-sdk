use crate::gameext::cpk_read;
use crate::gameext::cpk_read::CpkLocation;
use crate::gameext::dat_parser::DatArchive;
use crate::gameext::effects::EffectError;
use crate::gameext::est::header::whole_len;

/// The first effect number that names a `.sst` file instead of an `.est` file.
pub const SST_FIRST: i32 = 1000;
/// One past the last effect number that has a file.
const SST_END: i32 = 2 * SST_FIRST;

/// The file of effect `no` inside its archive: `NNN.est` up to 999, `NNN.sst` from 1000 on.
pub fn entry_name(no: i32) -> Option<String> {
    let extension = match no {
        0..SST_FIRST => "est",
        SST_FIRST..SST_END => "sst",
        _ => return None,
    };
    Some(format!("{:03}.{extension}", no % SST_FIRST))
}

/// The effect number of a file inside an archive, the reverse of [`entry_name`].
fn entry_no(file: &str) -> Option<i32> {
    let (stem, extension) = file.rsplit_once('.')?;
    let no: i32 = stem.parse().ok().filter(|no| (0..SST_FIRST).contains(no))?;
    if extension.eq_ignore_ascii_case("est") {
        Some(no)
    } else if extension.eq_ignore_ascii_case("sst") {
        Some(SST_FIRST + no)
    } else {
        None
    }
}

/// An effect archive, read out of the game's archives and unpacked once.
pub struct EffArchive {
    path: String,
    bytes: Vec<u8>,
}

/// Where a package sits in the game's archives. Finding it asks the engine's mounted slots;
/// reading it afterwards is plain file access and needs nothing from the engine.
pub struct EffLocation {
    path: String,
    at: CpkLocation,
}

fn package_path(name: &str) -> String {
    format!("effect/{name}.eff")
}

fn unreadable(path: &str, reason: String) -> EffectError {
    EffectError::FileUnreadable {
        path: path.to_owned(),
        reason,
    }
}

impl EffLocation {
    /// The package `effect/<name>.eff`, such as `core`, `em1071` or `r200`.
    pub fn find(name: &str) -> Result<Self, EffectError> {
        let path = package_path(name);
        let at = cpk_read::locate(&path).map_err(|reason| unreadable(&path, reason))?;
        Ok(Self { path, at })
    }

    /// Reads the package straight from its `.cpk` on disk, unpacked when stored compressed; `Err(FileUnreadable)` when reading or unpacking fails, `Err(NotAnArchive)` when the bytes are no `.dat` archive.
    pub fn read(&self) -> Result<EffArchive, EffectError> {
        let bytes = self
            .at
            .read(&self.path)
            .map_err(|reason| unreadable(&self.path, reason))?;
        EffArchive::unpacked(&self.path, bytes)
    }
}

impl EffArchive {
    /// The package `effect/<name>.eff`, such as `core`, `em1071` or `r200`.
    pub fn package(name: &str) -> Result<Self, EffectError> {
        Self::open(&package_path(name))
    }

    /// The archive at `path` inside the mounted `.cpk` archives, such as `effect/core.eff`, read from disk and unpacked; `Err(FileUnreadable)` when no mounted archive carries it or reading fails, `Err(NotAnArchive)` when it is no `.dat` archive.
    pub fn open(path: &str) -> Result<Self, EffectError> {
        let bytes = cpk_read::read(path).map_err(|reason| unreadable(path, reason))?;
        Self::unpacked(path, bytes)
    }

    fn unpacked(path: &str, bytes: Vec<u8>) -> Result<Self, EffectError> {
        let archive = Self {
            path: path.to_owned(),
            bytes,
        };
        archive.dat()?;
        Ok(archive)
    }

    /// The bytes of effect `no`, up to the end of its effect file.
    pub fn est(&self, no: i32) -> Result<&[u8], EffectError> {
        let file = entry_name(no).ok_or(EffectError::NumberOutOfRange { no })?;
        let Some(bytes) = self.dat()?.file_bytes(&file) else {
            return Err(EffectError::FileMissing {
                path: self.path.clone(),
                file,
            });
        };
        let Some(len) = whole_len(bytes) else {
            return Err(EffectError::FileNotAnEst {
                path: self.path.clone(),
                file,
            });
        };
        Ok(&bytes[..len])
    }

    /// The numbers of the effects the archive holds, lowest first.
    pub fn numbers(&self) -> Result<Vec<i32>, EffectError> {
        let dat = self.dat()?;
        let mut numbers: Vec<i32> = dat.file_names().filter_map(entry_no).collect();
        numbers.sort_unstable();
        Ok(numbers)
    }

    fn dat(&self) -> Result<DatArchive<'_>, EffectError> {
        DatArchive::parse(&self.bytes).ok_or_else(|| EffectError::NotAnArchive {
            path: self.path.clone(),
        })
    }
}
