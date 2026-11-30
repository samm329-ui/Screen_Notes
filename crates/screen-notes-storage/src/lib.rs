//! Authoritative SQLite store. The database, not a thumbnail cache, is the
//! source of truth for every note.

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use screen_notes_domain::{
    ApplicationSettings, FolderId, NoteBehavior, NoteFolder, NoteId, NoteLifecycle,
    NoteOrganization, NotePresentationState, NoteWindowState, StickyNote,
};
use std::path::Path;

/// Forward-only migrations, indexed by `user_version - 1`.
pub const MIGRATIONS: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS meta (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS folders (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        created_at TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS notes (
        id TEXT PRIMARY KEY,
        title TEXT,
        document_json TEXT NOT NULL,
        strokes_json TEXT NOT NULL,
        highlights_json TEXT NOT NULL,
        appearance_json TEXT NOT NULL,
        window_json TEXT NOT NULL,
        presentation_json TEXT NOT NULL,
        behavior_json TEXT NOT NULL,
        organization_json TEXT NOT NULL,
        lifecycle TEXT NOT NULL,
        basket_entry_json TEXT,
        created_at TEXT NOT NULL,
        updated_at TEXT NOT NULL,
        revision INTEGER NOT NULL
    );
    CREATE INDEX IF NOT EXISTS notes_created_at_idx ON notes(created_at);
    CREATE TABLE IF NOT EXISTS settings (
        key TEXT PRIMARY KEY,
        value_json TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS note_previews (
        note_id TEXT PRIMARY KEY,
        revision INTEGER NOT NULL,
        path TEXT,
        updated_at TEXT NOT NULL
    );",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveState {
    Idle,
    Saving,
    Saved,
    Failed,
}

pub struct Database {
    connection: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        let connection = Connection::open(path)
            .with_context(|| format!("opening database at {}", path.display()))?;
        let mut database = Self { connection };
        database.migrate()?;
        Ok(database)
    }

    pub fn in_memory() -> Result<Self> {
        let connection = Connection::open_in_memory()?;
        let mut database = Self { connection };
        database.migrate()?;
        Ok(database)
    }

    pub fn schema_version(&self) -> Result<u32> {
        let version: u32 = self.connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        Ok(version)
    }

    pub fn migrate(&mut self) -> Result<()> {
        let current = self.schema_version()? as usize;
        for (index, sql) in MIGRATIONS.iter().enumerate().skip(current) {
            let tx = self.connection.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", (index + 1) as u32)?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn insert_note(&mut self, note: &StickyNote) -> Result<()> {
        let tx = self.connection.transaction()?;
        Self::write_note(&tx, note)?;
        tx.commit()?;
        Ok(())
    }

    /// Upsert keeps reopening the same canonical identity.
    pub fn save_note(&mut self, note: &StickyNote) -> Result<SaveState> {
        let tx = self.connection.transaction()?;
        Self::write_note(&tx, note)?;
        tx.commit()?;
        Ok(SaveState::Saved)
    }

    fn write_note(tx: &Connection, note: &StickyNote) -> Result<()> {
        tx.execute(
            "INSERT INTO notes (
                id, title, document_json, strokes_json, highlights_json, appearance_json,
                window_json, presentation_json, behavior_json, organization_json, lifecycle,
                basket_entry_json, created_at, updated_at, revision
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
             ON CONFLICT(id) DO UPDATE SET
                title=excluded.title, document_json=excluded.document_json,
                strokes_json=excluded.strokes_json, highlights_json=excluded.highlights_json,
                appearance_json=excluded.appearance_json, window_json=excluded.window_json,
                presentation_json=excluded.presentation_json, behavior_json=excluded.behavior_json,
                organization_json=excluded.organization_json, lifecycle=excluded.lifecycle,
                basket_entry_json=excluded.basket_entry_json, updated_at=excluded.updated_at,
                revision=excluded.revision",
            params![
                note.id.to_string(),
                note.title,
                serde_json::to_string(&note.document)?,
                serde_json::to_string(&note.strokes)?,
                serde_json::to_string(&note.highlights)?,
                serde_json::to_string(&note.appearance)?,
                serde_json::to_string(&note.window)?,
                serde_json::to_string(&note.presentation)?,
                serde_json::to_string(&note.behavior)?,
                serde_json::to_string(&note.organization)?,
                format!("{:?}", note.lifecycle),
                note.basket_entry.as_ref().map(serde_json::to_string).transpose()?,
                note.created_at.to_rfc3339(),
                note.updated_at.to_rfc3339(),
                note.revision as i64,
            ],
        )?;
        Ok(())
    }

    pub fn get_note(&self, id: NoteId) -> Result<Option<StickyNote>> {
        self.connection
            .query_row(
                "SELECT id, title, document_json, strokes_json, highlights_json, appearance_json,
                        window_json, presentation_json, behavior_json, organization_json, lifecycle,
                        basket_entry_json, created_at, updated_at, revision
                 FROM notes WHERE id = ?1",
                params![id.to_string()],
                |row| Self::read_note(row),
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn list_notes(&self) -> Result<Vec<StickyNote>> {
        let mut statement = self.connection.prepare(
            "SELECT id, title, document_json, strokes_json, highlights_json, appearance_json,
                    window_json, presentation_json, behavior_json, organization_json, lifecycle,
                    basket_entry_json, created_at, updated_at, revision
             FROM notes ORDER BY created_at ASC",
        )?;
        let rows = statement.query_map([], |row| Self::read_note(row))?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
    }

    fn read_note(row: &rusqlite::Row<'_>) -> rusqlite::Result<StickyNote> {
        let id_text: String = row.get(0)?;
        let id = NoteId::from_uuid(uuid::Uuid::parse_str(&id_text).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error))
        })?);
        let lifecycle_text: String = row.get(10)?;
        let lifecycle = match lifecycle_text.as_str() {
            "Open" => NoteLifecycle::Open,
            "Minimizing" => NoteLifecycle::Minimizing,
            "InBasket" => NoteLifecycle::InBasket,
            "Restoring" => NoteLifecycle::Restoring,
            "Deleted" => NoteLifecycle::Deleted,
            other => return Err(rusqlite::Error::FromSqlConversionFailure(
                10,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, other.to_string())),
            )),
        };
        let basket_json: Option<String> = row.get(11)?;
        let created_at: String = row.get(12)?;
        let updated_at: String = row.get(13)?;
        let parse_time = |value: &str| {
            chrono::DateTime::parse_from_rfc3339(value)
                .map(|time| time.with_timezone(&chrono::Utc))
                .map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        12,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })
        };
        fn parse_json<T: serde::de::DeserializeOwned>(
            index: usize,
            value: String,
        ) -> rusqlite::Result<T> {
            serde_json::from_str(&value).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    index,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })
        }
        Ok(StickyNote {
            id,
            title: row.get(1)?,
            document: parse_json(2, row.get(2)?).unwrap_or_default(),
            strokes: parse_json(3, row.get(3)?).unwrap_or_default(),
            highlights: parse_json(4, row.get(4)?).unwrap_or_default(),
            appearance: parse_json(5, row.get(5)?).unwrap_or_default(),
            window: parse_json::<NoteWindowState>(6, row.get(6)?).unwrap_or_else(|_| {
                NoteWindowState::new(screen_notes_domain::WindowRect::new(80.0, 80.0, 300.0, 240.0))
            }),
            presentation: parse_json::<NotePresentationState>(7, row.get(7)?).unwrap_or_else(|_| {
                NotePresentationState::new(screen_notes_domain::WindowRect::new(80.0, 80.0, 300.0, 240.0))
            }),
            behavior: parse_json::<NoteBehavior>(8, row.get(8)?).unwrap_or_default(),
            organization: parse_json::<NoteOrganization>(9, row.get(9)?).unwrap_or_default(),
            lifecycle,
            basket_entry: basket_json
                .and_then(|json| serde_json::from_str(&json).ok()),
            created_at: parse_time(&created_at)?,
            updated_at: parse_time(&updated_at)?,
            revision: row.get::<_, i64>(14)? as u64,
        })
    }

    pub fn delete_note(&mut self, id: NoteId) -> Result<()> {
        self.connection.execute("DELETE FROM notes WHERE id = ?1", params![id.to_string()])?;
        self.connection.execute("DELETE FROM note_previews WHERE note_id = ?1", params![id.to_string()])?;
        Ok(())
    }

    pub fn insert_folder(&mut self, folder: &NoteFolder) -> Result<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO folders (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![folder.id.to_string(), folder.name, folder.created_at.to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn list_folders(&self) -> Result<Vec<NoteFolder>> {
        let mut statement = self.connection.prepare(
            "SELECT id, name, created_at FROM folders ORDER BY created_at ASC",
        )?;
        let rows = statement.query_map([], |row| {
            let id_text: String = row.get(0)?;
            let created_at: String = row.get(2)?;
            Ok(NoteFolder {
                id: FolderId::from_uuid(uuid::Uuid::parse_str(&id_text).unwrap()),
                name: row.get(1)?,
                created_at: chrono::DateTime::parse_from_rfc3339(&created_at)
                    .unwrap()
                    .with_timezone(&chrono::Utc),
            })
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
    }

    pub fn rename_folder(&mut self, id: FolderId, name: &str) -> Result<()> {
        self.connection.execute(
            "UPDATE folders SET name = ?1 WHERE id = ?2",
            params![name, id.to_string()],
        )?;
        Ok(())
    }

    /// Notes are never deleted when their folder is removed; they become unfiled.
    pub fn delete_folder(&mut self, id: FolderId) -> Result<()> {
        let tx = self.connection.transaction()?;
        tx.execute("DELETE FROM folders WHERE id = ?1", params![id.to_string()])?;
        let notes = {
            let mut statement = tx.prepare(
                "SELECT id, organization_json FROM notes WHERE organization_json LIKE ?1",
            )?;
            let rows = statement.query_map(params![format!("%{}%", id)], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        };
        for (note_id, organization_json) in notes {
            let mut organization: NoteOrganization = serde_json::from_str(&organization_json)?;
            if organization.folder == Some(id) {
                organization.folder = None;
                tx.execute(
                    "UPDATE notes SET organization_json = ?1 WHERE id = ?2",
                    params![serde_json::to_string(&organization)?, note_id],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn get_settings(&self) -> Result<ApplicationSettings> {
        let value: Option<String> = self
            .connection
            .query_row("SELECT value_json FROM settings WHERE key = 'app'", [], |row| row.get(0))
            .optional()?;
        match value {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(ApplicationSettings::default()),
        }
    }

    pub fn set_settings(&mut self, settings: &ApplicationSettings) -> Result<()> {
        self.connection.execute(
            "INSERT INTO settings (key, value_json) VALUES ('app', ?1)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![serde_json::to_string(settings)?],
        )?;
        Ok(())
    }

    /// Invalidates a derived preview when canonical content changes.
    pub fn preview_is_current(&self, note: &StickyNote) -> Result<bool> {
        let revision: Option<i64> = self
            .connection
            .query_row(
                "SELECT revision FROM note_previews WHERE note_id = ?1",
                params![note.id.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        Ok(revision == Some(note.revision as i64))
    }

    pub fn mark_preview_current(&mut self, note: &StickyNote, path: Option<&str>) -> Result<()> {
        self.connection.execute(
            "INSERT INTO note_previews (note_id, revision, path, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(note_id) DO UPDATE SET
                revision = excluded.revision, path = excluded.path, updated_at = excluded.updated_at",
            params![
                note.id.to_string(),
                note.revision as i64,
                path,
                chrono::Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use screen_notes_domain::{
        Color, DrawingStroke, NotePalette, Point, RichTextDocument, StrokeTool, WindowRect,
    };

    fn note() -> StickyNote {
        StickyNote::new(Some("Persisted".into()), WindowRect::new(40.0, 60.0, 320.0, 260.0))
    }

    #[test]
    fn migrations_create_current_schema() {
        let database = Database::in_memory().expect("database");
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len() as u32);
    }

    #[test]
    fn create_and_reopen_preserves_identity() {
        let mut database = Database::in_memory().unwrap();
        let note = note();
        let id = note.id;
        let created = note.created_at;
        database.insert_note(&note).unwrap();
        let loaded = database.get_note(id).unwrap().expect("note exists");
        assert_eq!(loaded.id, id);
        assert_eq!(loaded.created_at, created);
        assert_eq!(loaded.document.plain_text(), "");
    }

    #[test]
    fn edit_and_format_survive_reopen() {
        let mut database = Database::in_memory().unwrap();
        let mut note = note();
        note.document = RichTextDocument::from_plain_text("important text");
        note.document.apply_style(
            0..9,
            &screen_notes_domain::TextStylePatch { bold: Some(true), ..Default::default() },
        );
        note.touch();
        database.save_note(&note).unwrap();
        let loaded = database.get_note(note.id).unwrap().unwrap();
        assert_eq!(loaded, note);
        assert!(loaded.document.runs.iter().any(|run| run.style.bold));
    }

    #[test]
    fn strokes_and_highlights_survive_reopen() {
        let mut database = Database::in_memory().unwrap();
        let mut note = note();
        let mut stroke = DrawingStroke::new(StrokeTool::Marker, Color::new(255, 0, 0, 255), 3.0, 1.0, 0);
        stroke.push(Point::new(1.0, 2.0));
        stroke.push(Point::new(3.0, 4.0));
        note.strokes.push(stroke);
        note.highlights.push(screen_notes_domain::HighlightRegion::new(
            Color::new(255, 255, 0, 120), 0.5, WindowRect::new(0.0, 0.0, 50.0, 12.0), 1,
        ));
        database.save_note(&note).unwrap();
        let loaded = database.get_note(note.id).unwrap().unwrap();
        assert_eq!(loaded.strokes, note.strokes);
        assert_eq!(loaded.highlights, note.highlights);
    }

    #[test]
    fn erase_and_window_changes_survive_reopen() {
        let mut database = Database::in_memory().unwrap();
        let mut note = note();
        let mut stroke = DrawingStroke::new(StrokeTool::Highlighter, Color::new(255, 255, 0, 100), 12.0, 0.4, 0);
        for x in 0..8 { stroke.push(Point::new(x as f32, 1.0)); }
        let segments = stroke.erase(Point::new(4.0, 1.0), 0.5).unwrap();
        note.strokes = segments;
        note.window.bounds = WindowRect::new(300.0, 200.0, 640.0, 480.0);
        note.appearance.background = NotePalette::MINT;
        database.save_note(&note).unwrap();
        let loaded = database.get_note(note.id).unwrap().unwrap();
        assert_eq!(loaded.strokes.len(), 2);
        assert_eq!(loaded.window.bounds, note.window.bounds);
        assert_eq!(loaded.appearance.background, NotePalette::MINT);
    }

    #[test]
    fn minimize_restore_survive_reopen() {
        let mut database = Database::in_memory().unwrap();
        let mut note = note();
        note.behavior.pinned = true;
        note.document = RichTextDocument::from_plain_text("keep me");
        database.save_note(&note).unwrap();
        note.enter_basket(WindowRect::new(1480.0, 400.0, 48.0, 48.0));
        database.save_note(&note).unwrap();
        let minimized = database.get_note(note.id).unwrap().unwrap();
        assert_eq!(minimized.lifecycle, NoteLifecycle::InBasket);
        assert!(minimized.basket_entry.is_some());
        let mut restored = minimized;
        restored.leave_basket();
        database.save_note(&restored).unwrap();
        let final_note = database.get_note(note.id).unwrap().unwrap();
        assert_eq!(final_note.id, note.id);
        assert_eq!(final_note.lifecycle, NoteLifecycle::Open);
        assert!(final_note.behavior.pinned);
        assert_eq!(final_note.document.plain_text(), "keep me");
    }

    #[test]
    fn folder_save_and_safe_delete() {
        let mut database = Database::in_memory().unwrap();
        let mut note = note();
        let folder = NoteFolder::new("Research");
        database.insert_folder(&folder).unwrap();
        note.organization.folder = Some(folder.id);
        database.save_note(&note).unwrap();
        let created = note.created_at;

        database.delete_folder(folder.id).unwrap();
        let loaded = database.get_note(note.id).unwrap().unwrap();
        assert!(database.list_folders().unwrap().is_empty());
        assert_eq!(loaded.organization.folder, None);
        assert_eq!(loaded.created_at, created);
    }

    #[test]
    fn preview_cache_tracks_revision() {
        let mut database = Database::in_memory().unwrap();
        let mut note = note();
        database.save_note(&note).unwrap();
        assert!(!database.preview_is_current(&note).unwrap());
        database.mark_preview_current(&note, Some("cache/thumb.png")).unwrap();
        assert!(database.preview_is_current(&note).unwrap());
        note.touch();
        assert!(!database.preview_is_current(&note).unwrap());
    }

    #[test]
    fn settings_round_trip() {
        let mut database = Database::in_memory().unwrap();
        let mut settings = ApplicationSettings::default();
        settings.dock_offset_px = 24.0;
        settings.reduced_motion = true;
        database.set_settings(&settings).unwrap();
        assert_eq!(database.get_settings().unwrap(), settings);
    }

    #[test]
    fn migration_from_older_version_is_idempotent() {
        let mut database = Database::in_memory().unwrap();
        assert_eq!(database.schema_version().unwrap(), 1);
        database.migrate().unwrap();
        assert_eq!(database.schema_version().unwrap(), 1);
    }
}
