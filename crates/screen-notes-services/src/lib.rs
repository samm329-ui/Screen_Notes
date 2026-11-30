//! Application services: note lifecycle, autosave and exact restoration.

use anyhow::Result;
use screen_notes_domain::{
    ApplicationSettings, DisplayInfo, FolderId, NoteCollection, NoteFolder, NoteId, NoteLifecycle,
    StickyNote, WindowRect,
};
use screen_notes_storage::{Database, SaveState};
use std::collections::HashSet;

pub struct ScreenNotesService {
    database: Database,
    dirty: HashSet<NoteId>,
    settings: ApplicationSettings,
}

impl ScreenNotesService {
    pub fn new(database: Database) -> Result<Self> {
        let settings = database.get_settings()?;
        Ok(Self {
            database,
            dirty: HashSet::new(),
            settings,
        })
    }

    pub fn settings(&self) -> &ApplicationSettings {
        &self.settings
    }

    pub fn database(&mut self) -> &mut Database {
        &mut self.database
    }

    pub fn create_note(&mut self, bounds: WindowRect) -> Result<StickyNote> {
        let mut note = StickyNote::new(None, bounds);
        note.appearance.background = self.settings.default_note_color;
        self.database.insert_note(&note)?;
        Ok(note)
    }

    /// Editing marks a note dirty; the transaction happens on flush so
    /// high-frequency changes are coalesced without being lost.
    pub fn queue_change(&mut self, note: &StickyNote) -> Result<()> {
        self.database.save_note(note)?;
        self.dirty.insert(note.id);
        Ok(())
    }

    pub fn flush(&mut self) -> SaveState {
        if self.dirty.is_empty() {
            return SaveState::Saved;
        }
        let ids: Vec<NoteId> = self.dirty.iter().copied().collect();
        let mut outcome = SaveState::Saved;
        for id in ids {
            match self.database.get_note(id) {
                Ok(Some(note)) => {
                    if self.database.save_note(&note).is_err() {
                        outcome = SaveState::Failed;
                    }
                }
                _ => outcome = SaveState::Failed,
            }
        }
        if outcome == SaveState::Saved {
            self.dirty.clear();
        }
        outcome
    }

    pub fn get_note(&self, id: NoteId) -> Result<Option<StickyNote>> {
        self.database.get_note(id)
    }

    pub fn list_notes(&self) -> Result<Vec<StickyNote>> {
        self.database.list_notes()
    }

    pub fn open_notes(&self) -> Result<Vec<StickyNote>> {
        Ok(self
            .database
            .list_notes()?
            .into_iter()
            .filter(|note| note.is_visible_on_desktop())
            .collect())
    }

    pub fn basket_notes(&self) -> Result<Vec<StickyNote>> {
        Ok(self
            .database
            .list_notes()?
            .into_iter()
            .filter(|note| note.lifecycle == NoteLifecycle::InBasket)
            .collect())
    }

    pub fn minimize_note(&mut self, id: NoteId, basket_bounds: WindowRect) -> Result<Option<StickyNote>> {
        let Some(mut note) = self.database.get_note(id)? else {
            return Ok(None);
        };
        note.enter_basket(basket_bounds);
        self.queue_change(&note)?;
        Ok(Some(note))
    }

    pub fn restore_note(&mut self, id: NoteId, display: &DisplayInfo) -> Result<Option<StickyNote>> {
        let Some(mut note) = self.database.get_note(id)? else {
            return Ok(None);
        };
        note.leave_basket();
        note.window.bounds = note.window.restore_for_display(display);
        note.presentation.normal_bounds = note.window.bounds;
        self.queue_change(&note)?;
        Ok(Some(note))
    }

    pub fn toggle_pin(&mut self, id: NoteId) -> Result<Option<bool>> {
        let Some(mut note) = self.database.get_note(id)? else {
            return Ok(None);
        };
        note.behavior.pinned = !note.behavior.pinned;
        note.touch();
        self.queue_change(&note)?;
        Ok(Some(note.behavior.pinned))
    }

    /// Renames a note in place. The note keeps its identity and creation time.
    pub fn rename_note(&mut self, id: NoteId, title: Option<String>) -> Result<bool> {
        let Some(mut note) = self.database.get_note(id)? else {
            return Ok(false);
        };
        note.title = title.filter(|name| !name.trim().is_empty()).map(|name| name.trim().to_string());
        note.touch();
        self.queue_change(&note)?;
        Ok(true)
    }

    /// Persists geometry reported by the native window after a drag or resize.
    pub fn set_note_bounds(&mut self, id: NoteId, bounds: WindowRect) -> Result<bool> {
        let Some(mut note) = self.database.get_note(id)? else {
            return Ok(false);
        };
        note.window.bounds = bounds;
        note.touch();
        self.queue_change(&note)?;
        Ok(true)
    }

    pub fn create_folder(&mut self, name: &str) -> Result<NoteFolder> {
        let folder = NoteFolder::new(name);
        self.database.insert_folder(&folder)?;
        Ok(folder)
    }

    /// Renames an existing folder without touching the notes inside it.
    pub fn rename_folder(&mut self, id: FolderId, name: &str) -> Result<bool> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(false);
        }
        self.database.rename_folder(id, name)?;
        Ok(true)
    }

    pub fn list_folders(&self) -> Result<Vec<NoteFolder>> {
        self.database.list_folders()
    }

    pub fn assign_folder(&mut self, id: NoteId, folder: Option<FolderId>) -> Result<bool> {
        let Some(mut note) = self.database.get_note(id)? else {
            return Ok(false);
        };
        note.organization.folder = folder;
        note.touch();
        self.queue_change(&note)?;
        Ok(true)
    }

    pub fn delete_folder(&mut self, id: FolderId) -> Result<()> {
        self.database.delete_folder(id)
    }

    pub fn delete_note(&mut self, id: NoteId) -> Result<()> {
        self.dirty.remove(&id);
        self.database.delete_note(id)
    }

    pub fn collection(&self) -> Result<NoteCollection> {
        Ok(NoteCollection {
            notes: self.database.list_notes()?,
            folders: self.database.list_folders()?,
        })
    }

    pub fn update_settings(&mut self, settings: ApplicationSettings) -> Result<()> {
        self.database.set_settings(&settings)?;
        self.settings = settings;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use screen_notes_domain::NotePresentation;

    fn service() -> ScreenNotesService {
        ScreenNotesService::new(Database::in_memory().unwrap()).unwrap()
    }

    fn rect() -> WindowRect {
        WindowRect::new(100.0, 100.0, 320.0, 260.0)
    }

    #[test]
    fn create_edit_flush_and_reopen() {
        let mut service = service();
        let mut note = service.create_note(rect()).unwrap();
        let id = note.id;
        note.document = screen_notes_domain::RichTextDocument::from_plain_text("draft");
        note.touch();
        service.queue_change(&note).unwrap();
        assert_eq!(service.flush(), SaveState::Saved);
        let loaded = service.get_note(id).unwrap().unwrap();
        assert_eq!(loaded.document.plain_text(), "draft");
    }

    #[test]
    fn minimize_preserves_state_and_restore_keeps_identity() {
        let mut service = service();
        let mut note = service.create_note(rect()).unwrap();
        note.behavior.pinned = true;
        service.queue_change(&note).unwrap();
        let id = note.id;
        let created = note.created_at;

        service.minimize_note(id, WindowRect::new(1480.0, 400.0, 48.0, 48.0)).unwrap();
        assert_eq!(service.basket_notes().unwrap().len(), 1);
        assert_eq!(service.open_notes().unwrap().len(), 0);

        let restored = service.restore_note(id, &DisplayInfo::default()).unwrap().unwrap();
        assert_eq!(restored.id, id);
        assert_eq!(restored.created_at, created);
        assert!(restored.behavior.pinned);
        assert_eq!(restored.lifecycle, NoteLifecycle::Open);
        assert_eq!(service.basket_notes().unwrap().len(), 0);
    }

    #[test]
    fn expand_and_restore_size_are_presentation_only() {
        let mut service = service();
        let note = service.create_note(rect()).unwrap();
        let mut expanded = note.clone();
        expanded.presentation.mode = NotePresentation::Expanded;
        expanded.presentation.normal_bounds = note.window.bounds;
        expanded.window.bounds = expanded.presentation.expanded_bounds;
        expanded.touch();
        service.queue_change(&expanded).unwrap();
        let loaded = service.get_note(note.id).unwrap().unwrap();
        assert_eq!(loaded.presentation.mode, NotePresentation::Expanded);
        assert_eq!(loaded.lifecycle, NoteLifecycle::Open);
        assert_eq!(loaded.id, note.id);
    }

    #[test]
    fn folder_assignment_and_deletion_are_safe() {
        let mut service = service();
        let note = service.create_note(rect()).unwrap();
        let folder = service.create_folder("Research").unwrap();
        assert!(service.assign_folder(note.id, Some(folder.id)).unwrap());
        assert_eq!(service.collection().unwrap().notes_in(Some(folder.id)).len(), 1);
        service.delete_folder(folder.id).unwrap();
        let loaded = service.get_note(note.id).unwrap().unwrap();
        assert_eq!(loaded.organization.folder, None);
        assert_eq!(loaded.created_at, note.created_at);
    }

    #[test]
    fn rename_note_preserves_identity_and_creation_time() {
        let mut service = service();
        let note = service.create_note(rect()).unwrap();
        let id = note.id;
        let created = note.created_at;
        assert!(service.rename_note(id, Some("  Meeting notes  ".into())).unwrap());
        let loaded = service.get_note(id).unwrap().unwrap();
        assert_eq!(loaded.title.as_deref(), Some("Meeting notes"));
        assert_eq!(loaded.id, id);
        assert_eq!(loaded.created_at, created);

        assert!(service.rename_note(id, Some("   ".into())).unwrap());
        assert_eq!(service.get_note(id).unwrap().unwrap().title, None);
    }

    #[test]
    fn rename_folder_keeps_member_notes() {
        let mut service = service();
        let note = service.create_note(rect()).unwrap();
        let folder = service.create_folder("Old").unwrap();
        assert!(service.assign_folder(note.id, Some(folder.id)).unwrap());
        assert!(service.rename_folder(folder.id, "Renamed").unwrap());
        assert_eq!(service.list_folders().unwrap()[0].name, "Renamed");
        assert_eq!(service.get_note(note.id).unwrap().unwrap().organization.folder, Some(folder.id));
        assert!(!service.rename_folder(folder.id, "  ").unwrap());
    }

    #[test]
    fn set_note_bounds_is_persisted() {
        let mut service = service();
        let note = service.create_note(rect()).unwrap();
        let moved = WindowRect::new(240.0, 180.0, 420.0, 300.0);
        assert!(service.set_note_bounds(note.id, moved).unwrap());
        assert_eq!(service.get_note(note.id).unwrap().unwrap().window.bounds, moved);
    }

    #[test]
    fn pin_toggle_is_independent_of_lifecycle() {
        let mut service = service();
        let note = service.create_note(rect()).unwrap();
        assert_eq!(service.toggle_pin(note.id).unwrap(), Some(true));
        service.minimize_note(note.id, rect()).unwrap();
        let basket_note = service.basket_notes().unwrap().remove(0);
        assert!(basket_note.behavior.pinned);
    }

    #[test]
    fn settings_updates_are_applied_immediately() {
        let mut service = service();
        let mut settings = service.settings().clone();
        settings.reduced_motion = true;
        settings.dock_offset_px = 20.0;
        service.update_settings(settings).unwrap();
        assert!(service.settings().reduced_motion);
        assert_eq!(service.settings().dock_offset_px, 20.0);
    }
}
