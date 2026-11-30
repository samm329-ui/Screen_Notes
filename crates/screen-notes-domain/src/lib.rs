//! Pure domain layer for Screen Notes.
//!
//! This crate contains no GPUI, Windows or SQLite types so the same models can
//! be reused by a future native mobile client.

pub mod basket;
pub mod color;
pub mod drawing;
pub mod folder;
pub mod geometry;
pub mod grouping;
pub mod ids;
pub mod note;
pub mod richtext;
pub mod settings;

pub use basket::BasketEntry;
pub use color::{Color, NotePalette};
pub use drawing::{DrawingStroke, HighlightRegion, Point, StrokeTool};
pub use folder::{NoteCollection, NoteFolder};
pub use geometry::{DisplayInfo, NotePresentation, NotePresentationState, NoteWindowState, WindowRect};
pub use grouping::DateGroup;
pub use ids::{FolderId, NoteId, StrokeId};
pub use note::{NoteAppearance, NoteBehavior, NoteLifecycle, NoteOrganization, StickyNote};
pub use richtext::{HeadingLevel, ListKind, RichTextDocument, TextAlignment, TextStyle, TextStylePatch, TextRun};
pub use settings::{ApplicationSettings, DockCorner, DockEdge};
