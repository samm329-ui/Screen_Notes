use crate::ids::FolderId;
use crate::geometry::WindowRect;
use crate::ids::NoteId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A minimized note keeps its identity, geometry, scroll and folder.
/// The basket is temporary storage, not trash.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BasketEntry {
    pub note_id: NoteId,
    pub minimized_at: DateTime<Utc>,
    pub previous_bounds: WindowRect,
    pub scroll_offset: f32,
    pub folder: Option<FolderId>,
    pub basket_bounds: WindowRect,
}

impl BasketEntry {
    pub fn new(
        note_id: NoteId,
        previous_bounds: WindowRect,
        scroll_offset: f32,
        folder: Option<FolderId>,
        basket_bounds: WindowRect,
    ) -> Self {
        Self {
            note_id,
            minimized_at: Utc::now(),
            previous_bounds,
            scroll_offset,
            folder,
            basket_bounds,
        }
    }

    pub fn has_folder(&self) -> bool {
        self.folder.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_preserves_previous_state() {
        let bounds = WindowRect::new(10.0, 20.0, 300.0, 240.0);
        let entry = BasketEntry::new(NoteId::new(), bounds, 55.0, None, WindowRect::new(1400.0, 400.0, 48.0, 48.0));
        assert_eq!(entry.previous_bounds, bounds);
        assert_eq!(entry.scroll_offset, 55.0);
        assert!(!entry.has_folder());
    }
}
