//! Regenerate the committed safe transport artifacts, without environment overrides.

fn main() -> Result<(), openholdem_backend::protocol::export::ExportError> {
    let directory =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../frontend/src/types/generated");
    openholdem_backend::protocol::export::write_artifacts(&directory)
}
