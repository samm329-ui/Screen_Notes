use crate::ids::NoteId;
use crate::note::StickyNote;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub use crate::ids::FolderId;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoteFolder {
    pub id: FolderId,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

impl NoteFolder {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: FolderId::new(),
            name: name.into(),
            created_at: Utc::now(),
        }
    }

    pub fn rename(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }
}

/// Domain-level collection; UI widget state is deliberately excluded.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NoteCollection {
    pub notes: Vec<StickyNote>,
    pub folders: Vec<NoteFolder>,
}

impl NoteCollection {
    pub fn add_folder(&mut self, name: impl Into<String>) -> FolderId {
        let folder = NoteFolder::new(name);
        let id = folder.id;
        self.folders.push(folder);
        id
    }

    pub fn rename_folder(&mut self, id: FolderId, name: impl Into<String>) -> bool {
        match self.folders.iter_mut().find(|folder| folder.id == id) {
            Some(folder) => {
                folder.rename(name);
                true
            }
            None => false,
        }
    }

    /// Deleting a folder never deletes its notes; they become unfiled.
    pub fn delete_folder(&mut self, id: FolderId) -> usize {
        let before = self.folders.len();
        self.folders.retain(|folder| folder.id != id);
        for note in &mut self.notes {
            if note.organization.folder == Some(id) {
                note.organization.folder = None;
                note.touch();
            }
        }
        before - self.folders.len()
    }

    pub fn assign(&mut self, note_id: NoteId, folder: Option<FolderId>) -> bool {
        match self.notes.iter_mut().find(|note| note.id == note_id) {
            Some(note) => {
                note.organization.folder = folder;
                note.touch();
                true
            }
            None => false,
        }
    }

    pub fn notes_in(&self, folder: Option<FolderId>) -> Vec<&StickyNote> {
        self.notes
            .iter()
            .filter(|note| note.organization.folder == folder)
            .collect()
    }

    pub fn find(&self, id: NoteId) -> Option<&StickyNote> {
        self.notes.iter().find(|note| note.id == id)
    }

    pub fn find_mut(&mut self, id: NoteId) -> Option<&mut StickyNote> {
        self.notes.iter_mut().find(|note| note.id == id)
    }

    pub fn search(&self, query: &str) -> Vec<&StickyNote> {
        let needle = query.to_lowercase();
        if needle.is_empty() {
            return self.notes.iter().collect();
        }
        self.notes
            .iter()
            .filter(|note| {
                note.title.as_deref().unwrap_or("").to_lowercase().contains(&needle)
                    || note.document.plain_text().to_lowercase().contains(&needle)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::WindowRect;

    fn collection_with_note() -> (NoteCollection, crate::ids::NoteId) {
        let note = StickyNote::new(Some("Task".into()), WindowRect::new(0.0, 0.0, 300.0, 240.0));
        let id = note.id;
        let mut collection = NoteCollection::default();
        collection.notes.push(note);
        (collection, id)
    }

    #[test]
    fn folder_delete_unfiles_notes_without_deleting_them() {
        let (mut collection, id) = collection_with_note();
        let folder = collection.add_folder("Research");
        assert!(collection.assign(id, Some(folder)));
        assert_eq!(collection.delete_folder(folder), 1);
        assert!(collection.folders.is_empty());
        assert_eq!(collection.notes.len(), 1);
        assert_eq!(collection.find(id).unwrap().organization.folder, None);
    }

    #[test]
    fn search_matches_title_and_content() {
        let (mut collection, id) = collection_with_note();
        collection.find_mut(id).unwrap().document = crate::richtext::RichTextDocument::from_plain_text("meeting notes");
        assert_eq!(collection.search("MEETING").len(), 1);
        assert!(collection.search("missing").is_empty());
    }

    #[test]
    fn rename_and_assign() {
        let (mut collection, id) = collection_with_note();
        let folder = collection.add_folder("Old");
        assert!(collection.rename_folder(folder, "New"));
        assert_eq!(collection.folders[0].name, "New");
        assert!(collection.assign(id, Some(folder)));
        assert_eq!(collection.notes_in(Some(folder)).len(), 1);
    }
}
