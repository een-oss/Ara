//! Backend for systems without a speech engine wired up yet (Linux, macOS).
//!
//! It reports honestly instead of pretending: nothing is spoken, and the app
//! shows that speech output is not available on this system.

use ara_core_api::{AraError, AraResult};

pub(crate) fn speak() -> AraResult<()> {
    Err(AraError::Unsupported("speech output needs the Windows speech engine".into()))
}

pub(crate) fn stop() -> AraResult<()> {
    Err(AraError::Unsupported("speech output needs the Windows speech engine".into()))
}
