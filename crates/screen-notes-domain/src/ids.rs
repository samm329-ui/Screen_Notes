use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

macro_rules! define_id {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            pub fn from_uuid(value: Uuid) -> Self {
                Self(value)
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl From<Uuid> for $name {
            fn from(value: Uuid) -> Self {
                Self(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

define_id!(NoteId);
define_id!(FolderId);
define_id!(StrokeId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique() {
        assert_ne!(NoteId::new(), NoteId::new());
        assert_ne!(FolderId::new(), FolderId::new());
        assert_ne!(StrokeId::new(), StrokeId::new());
    }

    #[test]
    fn ids_round_trip_through_json() {
        let id = NoteId::new();
        let json = serde_json::to_string(&id).expect("serialize");
        let back: NoteId = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(id, back);
    }
}
