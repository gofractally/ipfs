//! Shared client ABI. These types and constants reproduce the service's
//! declarations so client modules need no service dispatch or server imports.
pub const MAX_UNHOLD: usize = 256;
pub const UI_FILES_CHANGED: u8 = 0;
pub mod apps {
    pub const APPS: &str = "apps";
}

#[derive(
    Debug,
    Clone,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    psio::Serde,
)]
pub struct ChunkIn {
    pub hash: psibase::Checksum256,
    pub data: Vec<u8>,
}

/// An entry of a folder as it is put: a name, and the content id (in
/// text) of the stored file or folder it names. Its size and whether it
/// is a file or a folder are the store's to say. A file whose stored
/// bytes are the Brotli stream of the file is named with `.br` after its
/// name (`app.js.br`): it is then the entry `app.js`, served by that name
/// with `Content-Encoding: br`.
#[derive(
    Debug,
    Clone,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    psio::Serde,
)]
pub struct EntryIn {
    pub name: String,
    pub id: String,
}

/// One code file of an app folder, as `deploy` takes it: the file at
/// `name` in the folder (a path within it: `server/service.wasm`) is the
/// code of the sender's account (`sub` 0) or of its numbered sub-account
/// `sub` (1: the query service `<account>+1`; 2 and up: index services;
/// 255: a validator).
#[derive(
    Debug,
    Clone,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::JsonText,
    psio::Serde,
)]
pub struct CodeFile {
    pub sub: u8,
    pub name: String,
}
