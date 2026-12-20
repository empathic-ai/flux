use ::serde::de::DeserializeSeed;
use ::serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error as DeError, MapAccess, Visitor},
    ser::SerializeMap,
};
use bevy_reflect::{
    serde::{ReflectDeserializer, ReflectSerializer},
    structs::*,
    *,
};
use crate::types::REFLECT_CLONE_FAILED;
use reflect_steroids::prelude::*;
use std::{
    collections::{BTreeMap, HashMap},
    fmt,
};

pub(crate) fn register_common_types(registry: &mut TypeRegistry) {
    registry.register_global_types();
    registry.register::<String>();
    registry.register::<Option<String>>();
    registry.register::<Vec<String>>();
    registry.register::<BTreeMap<String, String>>();
    registry.register::<HashMap<String, String>>();
    registry.register::<uuid::Uuid>();
}

pub fn serialize<S>(value: &DynamicStruct, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    //info!("Using dynamic struct serializer.");

    let mut registry = TypeRegistry::new();
    register_common_types(&mut registry);
    let reflect_deserializer = ReflectSerializer::new(value, &registry);

    reflect_deserializer.serialize(serializer)
}

pub fn deserialize<'de, D>(deserializer: D) -> Result<DynamicStruct, D::Error>
where
    D: Deserializer<'de>,
{
    let mut registry = TypeRegistry::new();
    register_common_types(&mut registry);
    let reflect_deserializer = ReflectDeserializer::new(&registry);
    let value = reflect_deserializer.deserialize(deserializer)?;

    //info!("Using dynamic struct deserializer.");

    if let ReflectRef::Struct(struct_ref) = value.reflect_ref() {
        Ok(struct_ref.to_dynamic_struct().expect(REFLECT_CLONE_FAILED))
    } else {
        Err(::serde::de::Error::custom("Value was not a dynamic struct"))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use serde::{Deserialize, Serialize};
    use smart_clone::SmartClone;

    use crate::prelude::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize, Reflect, SmartClone)]
    struct WifiConfigEvent {
        wifi_configs: HashMap<String, String>,
    }

    // Receiving reflected payloads requires their concrete type registration.
    enable_global_type_registration!(WifiConfigEvent);

    #[test]
    fn network_event_serializes_hash_map_payloads() {
        let ev = NetworkEvent::new(
            Id::nil(),
            WifiConfigEvent {
                wifi_configs: HashMap::from([
                    ("Home WiFi".to_string(), "secret".to_string()),
                    ("Office".to_string(), "pass".to_string()),
                ]),
            },
        );

        let json = serde_json::to_string(&ev).expect("network event should serialize to JSON");
        let _: NetworkEvent =
            serde_json::from_str(&json).expect("network event should deserialize from JSON");
        let bytes = postcard::to_allocvec(&ev).expect("network event should serialize");
        let decoded =
            postcard::from_bytes::<NetworkEvent>(&bytes).expect("network event should deserialize");

        let payload = decoded
            .get_ev::<WifiConfigEvent>()
            .expect("event payload should be present");

        assert_eq!(
            payload.wifi_configs.get("Home WiFi"),
            Some(&"secret".to_string())
        );
    }
}
