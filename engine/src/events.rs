use crate::StreamScope;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use time::OffsetDateTime;
use uuid::Uuid;

pub trait Event: Clone + Send + Sync + Serialize + for<'de> Deserialize<'de> + Debug {
    type Ctx: Clone + Send + Sync + Serialize + for<'de> Deserialize<'de> + Debug;
    fn event_type(&self) -> &'static str;
    fn version(&self) -> u32;
    fn payload(&self) -> &Self::Ctx;
}

pub struct EventEnvelope<E: Event> {
    pub event_id: Uuid,
    pub scope: StreamScope,
    pub aggregate_type: String,
    pub aggregate_id: Uuid,
    pub sequence_number: u64,
    pub event: E,
    pub occurred_at: OffsetDateTime,
}

impl<E: Event> EventEnvelope<E> {
    pub fn event_type(&self) -> &'static str {
        self.event.event_type()
    }
    pub fn event_version(&self) -> u32 {
        self.event.version()
    }
    pub fn payload(&self) -> &E::Ctx {
        self.event.payload()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // use serde_json::json;
    use uuid::Uuid;

    // ── fixtures ──────────────────────────────────────────────────────────

    #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    struct ItemCreatedV1 {
        item_id: Uuid,
        name: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    struct ItemCreatedV2 {
        item_id: Uuid,
        name: String,
        category: Option<String>,
    }

    impl ItemCreatedV2 {
        fn upcast_from_v1(v1: ItemCreatedV1) -> Self {
            Self {
                item_id: v1.item_id,
                name: v1.name,
                category: None,
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    enum ItemCreatedContext {
        V1(ItemCreatedV1),
        V2(ItemCreatedV2),
    }

    impl ItemCreatedContext {
        fn version(&self) -> u32 {
            match self {
                Self::V1(_) => 1,
                Self::V2(_) => 2,
            }
        }

        fn upcast_to_current(self) -> ItemCreatedV2 {
            match self {
                Self::V1(v1) => ItemCreatedV2::upcast_from_v1(v1),
                Self::V2(v2) => v2,
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    struct StockAdjustedV1 {
        item_id: Uuid,
        delta: i64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    enum StockAdjustedContext {
        V1(StockAdjustedV1),
    }

    impl StockAdjustedContext {
        fn version(&self) -> u32 {
            1
        }

        fn upcast_to_current(self) -> StockAdjustedV1 {
            match self {
                Self::V1(v) => v,
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    enum InventoryEventContext {
        ItemCreated(ItemCreatedContext),
        StockAdjusted(StockAdjustedContext),
    }

    #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    struct InventoryEvent {
        context: InventoryEventContext,
    }

    impl Event for InventoryEvent {
        type Ctx = InventoryEventContext;

        fn event_type(&self) -> &'static str {
            match &self.context {
                InventoryEventContext::ItemCreated(_) => "inventory.item.created",
                InventoryEventContext::StockAdjusted(_) => "inventory.item.stock_adjusted",
            }
        }

        fn version(&self) -> u32 {
            match &self.context {
                InventoryEventContext::ItemCreated(c) => c.version(),
                InventoryEventContext::StockAdjusted(c) => c.version(),
            }
        }

        fn payload(&self) -> &InventoryEventContext {
            &self.context
        }
    }

    // ── event_type ────────────────────────────────────────────────────────

    #[test]
    fn event_type_is_namespaced() {
        let event = InventoryEvent {
            context: InventoryEventContext::ItemCreated(ItemCreatedContext::V1(ItemCreatedV1 {
                item_id: Uuid::new_v4(),
                name: "x".into(),
            })),
        };
        assert_eq!(event.event_type(), "inventory.item.created");
        assert!(event.event_type().contains('.'));
    }

    #[test]
    fn event_type_differs_per_concern() {
        let created = InventoryEvent {
            context: InventoryEventContext::ItemCreated(ItemCreatedContext::V1(ItemCreatedV1 {
                item_id: Uuid::new_v4(),
                name: "x".into(),
            })),
        };
        let adjusted = InventoryEvent {
            context: InventoryEventContext::StockAdjusted(StockAdjustedContext::V1(
                StockAdjustedV1 {
                    item_id: Uuid::new_v4(),
                    delta: 1,
                },
            )),
        };
        assert_ne!(created.event_type(), adjusted.event_type());
    }

    // ── version ───────────────────────────────────────────────────────────

    #[test]
    fn v1_context_reports_version_1() {
        let ctx = ItemCreatedContext::V1(ItemCreatedV1 {
            item_id: Uuid::new_v4(),
            name: "x".into(),
        });
        assert_eq!(ctx.version(), 1);
    }

    #[test]
    fn v2_context_reports_version_2() {
        let ctx = ItemCreatedContext::V2(ItemCreatedV2 {
            item_id: Uuid::new_v4(),
            name: "x".into(),
            category: None,
        });
        assert_eq!(ctx.version(), 2);
    }

    #[test]
    fn event_version_derives_from_context_variant() {
        let v1 = InventoryEvent {
            context: InventoryEventContext::ItemCreated(ItemCreatedContext::V1(ItemCreatedV1 {
                item_id: Uuid::new_v4(),
                name: "x".into(),
            })),
        };
        let v2 = InventoryEvent {
            context: InventoryEventContext::ItemCreated(ItemCreatedContext::V2(ItemCreatedV2 {
                item_id: Uuid::new_v4(),
                name: "x".into(),
                category: None,
            })),
        };
        assert_eq!(v1.version(), 1);
        assert_eq!(v2.version(), 2);
    }

    #[test]
    fn single_version_context_reports_version_1() {
        let ctx = StockAdjustedContext::V1(StockAdjustedV1 {
            item_id: Uuid::new_v4(),
            delta: 5,
        });
        assert_eq!(ctx.version(), 1);
    }

    // ── payload ───────────────────────────────────────────────────────────

    #[test]
    fn payload_returns_the_context() {
        let ctx = ItemCreatedContext::V1(ItemCreatedV1 {
            item_id: Uuid::new_v4(),
            name: "x".into(),
        });
        let event = InventoryEvent {
            context: InventoryEventContext::ItemCreated(ctx.clone()),
        };
        assert_eq!(event.payload(), &InventoryEventContext::ItemCreated(ctx));
    }

    #[test]
    fn payload_is_the_context_enum_not_the_inner_struct() {
        let event = InventoryEvent {
            context: InventoryEventContext::StockAdjusted(StockAdjustedContext::V1(
                StockAdjustedV1 {
                    item_id: Uuid::new_v4(),
                    delta: 5,
                },
            )),
        };
        let payload: &InventoryEventContext = event.payload();
        assert!(matches!(payload, InventoryEventContext::StockAdjusted(_)));
    }

    // ── upcast ────────────────────────────────────────────────────────────

    #[test]
    fn upcast_v1_to_current_fills_new_fields_with_defaults() {
        let id = Uuid::new_v4();
        let v1 = ItemCreatedV1 {
            item_id: id,
            name: "widget".into(),
        };
        let v2 = ItemCreatedContext::V1(v1.clone()).upcast_to_current();
        assert_eq!(
            v2,
            ItemCreatedV2 {
                item_id: id,
                name: "widget".into(),
                category: None
            }
        );
    }

    #[test]
    fn upcast_v2_is_identity() {
        let id = Uuid::new_v4();
        let v2 = ItemCreatedV2 {
            item_id: id,
            name: "widget".into(),
            category: Some("tools".into()),
        };
        assert_eq!(ItemCreatedContext::V2(v2.clone()).upcast_to_current(), v2);
    }

    #[test]
    fn upcast_from_v1_preserves_existing_fields() {
        let id = Uuid::new_v4();
        let v1 = ItemCreatedV1 {
            item_id: id,
            name: "widget".into(),
        };
        let v2 = ItemCreatedV2::upcast_from_v1(v1);
        assert_eq!(v2.item_id, id);
        assert_eq!(v2.name, "widget");
    }

    #[test]
    fn upcast_is_deterministic() {
        let id = Uuid::new_v4();
        let v1 = ItemCreatedV1 {
            item_id: id,
            name: "widget".into(),
        };
        let a = ItemCreatedContext::V1(v1.clone()).upcast_to_current();
        let b = ItemCreatedContext::V1(v1).upcast_to_current();
        assert_eq!(a, b);
    }

    #[test]
    fn stock_adjusted_upcast_is_identity() {
        let v1 = StockAdjustedV1 {
            item_id: Uuid::new_v4(),
            delta: 5,
        };
        assert_eq!(StockAdjustedContext::V1(v1.clone()).upcast_to_current(), v1);
    }

    // ── serialization round-trip ──────────────────────────────────────────

    #[test]
    fn event_serializes_and_deserializes() {
        let event = InventoryEvent {
            context: InventoryEventContext::ItemCreated(ItemCreatedContext::V2(ItemCreatedV2 {
                item_id: Uuid::new_v4(),
                name: "widget".into(),
                category: Some("tools".into()),
            })),
        };
        let json = serde_json::to_value(&event).unwrap();
        let back: InventoryEvent = serde_json::from_value(json).unwrap();
        assert_eq!(back, event);
    }

    #[test]
    fn payload_round_trips_through_serde_json() {
        let event = InventoryEvent {
            context: InventoryEventContext::StockAdjusted(StockAdjustedContext::V1(
                StockAdjustedV1 {
                    item_id: Uuid::new_v4(),
                    delta: 5,
                },
            )),
        };
        let json = serde_json::to_value(event.payload()).unwrap();
        let back: InventoryEventContext = serde_json::from_value(json).unwrap();
        assert_eq!(&back, event.payload());
    }

    #[test]
    fn serialized_payload_is_tagged_by_variant() {
        let event = InventoryEvent {
            context: InventoryEventContext::ItemCreated(ItemCreatedContext::V1(ItemCreatedV1 {
                item_id: Uuid::new_v4(),
                name: "widget".into(),
            })),
        };
        let json = serde_json::to_value(event.payload()).unwrap();
        assert!(json.get("ItemCreated").is_some());
        assert!(json["ItemCreated"].get("V1").is_some());
    }

    // ── version is not a field; it is the variant ─────────────────────────

    #[test]
    fn version_has_no_separate_field() {
        let event = InventoryEvent {
            context: InventoryEventContext::ItemCreated(ItemCreatedContext::V1(ItemCreatedV1 {
                item_id: Uuid::new_v4(),
                name: "widget".into(),
            })),
        };
        let json = serde_json::to_value(&event).unwrap();
        assert!(json.get("version").is_none());
        assert!(json.get("event_version").is_none());
    }
}
