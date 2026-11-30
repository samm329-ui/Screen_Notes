use crate::basket::BasketEntry;
use crate::color::{Color, NotePalette};
use crate::drawing::{DrawingStroke, HighlightRegion};
use crate::ids::FolderId;
use crate::geometry::{NotePresentationState, NoteWindowState, WindowRect};
use crate::ids::NoteId;
use crate::richtext::RichTextDocument;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Lifecycle is independent of presentation, organisation and pinning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoteLifecycle {
    Open,
    Minimizing,
    InBasket,
    Restoring,
    Deleted,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoteAppearance {
    pub background: Color,
    pub text: Color,
    pub corner_radius: f32,
    pub title_visible: bool,
}

impl Default for NoteAppearance {
    fn default() -> Self {
        Self {
            background: NotePalette::BUTTER,
            text: NotePalette::INK,
            corner_radius: 10.0,
            title_visible: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteBehavior {
    /// Desktop always-on-top; mobile clients substitute their own behavior.
    pub pinned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteOrganization {
    pub folder: Option<FolderId>,
}

/// Canonical, authoritative note record. Previews are derived caches.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StickyNote {
    pub id: NoteId,
    pub title: Option<String>,
    pub document: RichTextDocument,
    pub strokes: Vec<DrawingStroke>,
    pub highlights: Vec<HighlightRegion>,
    pub appearance: NoteAppearance,
    pub window: NoteWindowState,
    pub presentation: NotePresentationState,
    pub behavior: NoteBehavior,
    pub organization: NoteOrganization,
    pub lifecycle: NoteLifecycle,
    pub basket_entry: Option<BasketEntry>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Incremented on every content/appearance change; invalidates previews.
    pub revision: u64,
}

impl StickyNote {
    pub fn new(title: Option<String>, bounds: WindowRect) -> Self {
        let now = Utc::now();
        let window = NoteWindowState::new(bounds);
        let presentation = NotePresentationState::new(bounds);
        Self {
            id: NoteId::new(),
            title,
            document: RichTextDocument::default(),
            strokes: Vec::new(),
            highlights: Vec::new(),
            appearance: NoteAppearance::default(),
            window,
            presentation,
            behavior: NoteBehavior::default(),
            organization: NoteOrganization::default(),
            lifecycle: NoteLifecycle::Open,
            basket_entry: None,
            created_at: now,
            updated_at: now,
            revision: 0,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
        self.revision += 1;
    }

    pub fn is_editable(&self) -> bool {
        self.lifecycle == NoteLifecycle::Open
    }

    pub fn is_visible_on_desktop(&self) -> bool {
        matches!(self.lifecycle, NoteLifecycle::Open | NoteLifecycle::Minimizing | NoteLifecycle::Restoring)
    }

    /// Minimizing changes lifecycle only. Every other property is preserved.
    pub fn enter_basket(&mut self, basket_bounds: WindowRect) {
        let folder = self.organization.folder;
        self.basket_entry = Some(BasketEntry::new(
            self.id,
            self.window.bounds,
            self.presentation.scroll_offset,
            folder,
            basket_bounds,
        ));
        self.lifecycle = NoteLifecycle::InBasket;
        self.touch();
    }

    /// Uses the same identity; no duplicate note is created.
    pub fn leave_basket(&mut self) {
        if let Some(entry) = self.basket_entry.take() {
            self.window.bounds = entry.previous_bounds;
            self.presentation.scroll_offset = entry.scroll_offset;
            self.organization.folder = entry.folder;
        }
        self.lifecycle = NoteLifecycle::Open;
        self.touch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note() -> StickyNote {
        StickyNote::new(Some("Test".into()), WindowRect::new(10.0, 20.0, 300.0, 240.0))
    }

    #[test]
    fn creation_sets_identity_and_timestamps() {
        let note = note();
        assert_eq!(note.lifecycle, NoteLifecycle::Open);
        assert_eq!(note.created_at, note.updated_at);
        assert_eq!(note.revision, 0);
        assert_ne!(note.id, StickyNote::new(None, note.window.bounds).id);
    }

    #[test]
    fn folder_assignment_does_not_change_creation_time() {
        let mut note = note();
        let created = note.created_at;
        let folder = FolderId::new();
        note.organization.folder = Some(folder);
        assert_eq!(note.organization.folder, Some(folder));
        assert_eq!(note.created_at, created);
    }

    #[test]
    fn basket_round_trip_preserves_everything_but_lifecycle() {
        let mut note = note();
        note.behavior.pinned = true;
        note.organization.folder = Some(FolderId::new());
        note.document = RichTextDocument::from_plain_text("hello");
        note.presentation.scroll_offset = 42.0;
        let id = note.id;
        let created = note.created_at;
        let bounds = note.window.bounds;

        note.enter_basket(WindowRect::new(1400.0, 400.0, 48.0, 48.0));
        assert_eq!(note.lifecycle, NoteLifecycle::InBasket);
        assert!(note.basket_entry.is_some());
        note.leave_basket();

        assert_eq!(note.id, id);
        assert_eq!(note.created_at, created);
        assert_eq!(note.window.bounds, bounds);
        assert_eq!(note.presentation.scroll_offset, 42.0);
        assert!(note.behavior.pinned);
        assert!(note.organization.folder.is_some());
        assert_eq!(note.document.plain_text(), "hello");
        assert_eq!(note.lifecycle, NoteLifecycle::Open);
        assert!(note.basket_entry.is_none());
    }

    #[test]
    fn revision_increments_on_change() {
        let mut note = note();
        note.touch();
        assert_eq!(note.revision, 1);
    }
}
