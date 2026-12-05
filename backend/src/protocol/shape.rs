macro_rules! wire_struct {
    ($name:ident, $doc:literal, { $($field:ident: $ty:ty),* $(,)? }) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema, ts_rs::TS)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        pub struct $name {
            $(#[doc = concat!("Wire field `", stringify!($field), "`.")]
              #[serde(deserialize_with = "crate::protocol::shape::required")]
              pub $field: $ty,)*
        }
    };
}

macro_rules! wire_enum {
    ($name:ident, $doc:literal, { $($variant:ident { $($(#[$meta:meta])* $field:ident: $ty:ty),* $(,)? }),* $(,)? }) => {
        wire_enum!($name, $doc, "snake_case", { $($variant { $($(#[$meta])* $field: $ty,)* },)* });
    };
    ($name:ident, $doc:literal, $rename:literal, { $($variant:ident { $($(#[$meta:meta])* $field:ident: $ty:ty),* $(,)? }),* $(,)? }) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema, ts_rs::TS)]
        #[serde(tag = "type", rename_all = $rename, rename_all_fields = "camelCase", deny_unknown_fields)]
        pub enum $name {
            $(#[doc = concat!("Wire variant `", stringify!($variant), "`.")]
              $variant { $(#[doc = concat!("Wire field `", stringify!($field), "`.")]
                  #[serde(deserialize_with = "crate::protocol::shape::required")]
                  $(#[$meta])*
                  $field: $ty,)* },)*
        }
    };
}

pub(super) fn required<'de, T: serde::Deserialize<'de>, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    T::deserialize(deserializer)
}
