//! Deterministic safe transport generation. Run `cargo run --example export_protocol`.

mod fixtures;
pub use fixtures::fixtures;

use std::{collections::BTreeMap, path::Path};

use schemars::{JsonSchema, generate::SchemaSettings};
use ts_rs::{Config, TS, TypeVisitor};

use super::{
    dto::{
        ClientMessage,
        rest::{RestRequest, RestResponse},
    },
    events::ServerMessage,
};

/// Generator failures preserve I/O and serialization causes.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    /// Artifact encoding failure.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// Artifact filesystem failure.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// Invalid built-in typed fixture.
    #[error(transparent)]
    Scalar(#[from] super::dto::scalars::InvalidScalar),
    /// Invalid built-in exact quantity.
    #[error(transparent)]
    Money(#[from] crate::engine::money::MoneyError),
}

wire_struct!(Fixtures, "Serialized examples of all four protocol entry points.", {
    client: Vec<ClientMessage>, server: Vec<ServerMessage>,
    rest_request: Vec<RestRequest>, rest_response: Vec<RestResponse>,
});

#[derive(Default)]
struct Declarations(BTreeMap<String, String>);

impl TypeVisitor for Declarations {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        let config = Config::new();
        if T::output_path().is_some() {
            let name = T::name(&config);
            if self.0.contains_key(&name) {
                return;
            }
            let declaration = T::inline(&config)
                .lines()
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join("\n");
            self.0.insert(
                name.clone(),
                format!("export type {name} = DeepReadonly<{declaration}>;"),
            );
            T::visit_dependencies(self);
        }
    }
}

fn schema<T: JsonSchema>() -> Result<String, serde_json::Error> {
    let schema = SchemaSettings::draft07()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<T>();
    Ok(format!("{}\n", serde_json::to_string_pretty(&schema)?))
}

/// Builds byte-stable artifacts without consulting environment or engine state.
/// # Errors
/// Returns fixture construction or JSON encoding failures.
pub fn artifacts() -> Result<BTreeMap<String, String>, ExportError> {
    let mut declarations = Declarations::default();
    declarations.visit::<Fixtures>();
    let types = format!(
        "type DeepReadonly<T> = T extends string | number | boolean | null ? T : {{ readonly [Key in keyof T]: DeepReadonly<T[Key]> }};\n{}\n",
        declarations.0.into_values().collect::<Vec<_>>().join("\n")
    );
    Ok(BTreeMap::from([
        (".gitattributes".into(), "* text eol=lf\n".into()),
        (
            "biome.json".into(),
            "{\n  \"extends\": \"//\",\n  \"formatter\": { \"enabled\": false }\n}\n".into(),
        ),
        ("protocol.ts".into(), types),
        ("client.schema.json".into(), schema::<ClientMessage>()?),
        ("server.schema.json".into(), schema::<ServerMessage>()?),
        ("rest-request.schema.json".into(), schema::<RestRequest>()?),
        (
            "rest-response.schema.json".into(),
            schema::<RestResponse>()?,
        ),
        (
            "fixtures.json".into(),
            format!("{}\n", serde_json::to_string_pretty(&fixtures()?)?),
        ),
    ]))
}

/// Writes generated artifacts into the explicitly selected directory.
/// # Errors
/// Returns generation or filesystem failures without partial success claims.
pub fn write_artifacts(directory: &Path) -> Result<(), ExportError> {
    let output = artifacts()?;
    std::fs::create_dir_all(directory)?;
    for (name, contents) in output {
        std::fs::write(directory.join(name), contents)?;
    }
    Ok(())
}
