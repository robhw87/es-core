use super::{ItemAdjustContext, ItemAdjustV2, ItemCreateContext, ItemCreateV1, ItemPayload};
use engine::EngineError;

pub enum ItemInput {
    Create(ItemCreateInput),
    Adjust(ItemAdjustInput),
}

impl From<ItemCreateInput> for ItemInput {
    fn from(v: ItemCreateInput) -> Self {
        Self::Create(v)
    }
}

impl From<ItemAdjustInput> for ItemInput {
    fn from(v: ItemAdjustInput) -> Self {
        Self::Adjust(v)
    }
}

impl ItemInput {
    pub fn cast(self) -> Result<ItemPayload, EngineError> {
        match self {
            Self::Create(input) => input.cast(),
            Self::Adjust(input) => input.cast(),
        }
    }
}

pub struct ItemCreateInput {
    pub item_number: String,
    pub item_desc: String,
}

impl ItemCreateInput {
    pub fn cast(self) -> Result<ItemPayload, EngineError> {
        if self.item_number.trim().is_empty() {
            return Err(EngineError::validation("item_number cannot be empty"));
        }
        Ok(ItemPayload::Create(ItemCreateContext::V1(ItemCreateV1 {
            item_number: self.item_number,
            item_desc: self.item_desc,
        })))
    }
}

pub struct ItemAdjustInput {
    pub delta: i64,
    pub reason: Option<String>,
}

impl ItemAdjustInput {
    pub fn cast(self) -> Result<ItemPayload, EngineError> {
        if self.delta == 0 {
            return Err(EngineError::validation(format!("delta cannot be zero")));
        }
        Ok(ItemPayload::Adjust(ItemAdjustContext::V2(ItemAdjustV2 {
            delta: self.delta,
            reason: self.reason,
        })))
    }
}


