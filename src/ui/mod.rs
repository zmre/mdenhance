//! UI components for the TUI application.
//!
//! This module contains widgets for file tree, preview, suggestions,
//! status bar, help overlay, layout management, inline editor, and theming.

// Allow dead code in UI - these define the public API
#![allow(dead_code)]

mod custom_entry;
mod editor;
mod file_tree;
mod folder_tree_panel;
mod help;
mod layout;
mod model_selector;
mod move_preview;
mod path_editor;
mod preview;
mod status;
mod suggestions;
mod theme;

pub use custom_entry::{CustomEntryState, CustomEntryTarget, render_custom_entry};
pub use editor::{EditorState, render_inline_editor};
pub use file_tree::FileTree;
#[allow(unused_imports)]
pub use folder_tree_panel::FolderTreePanel;
#[allow(unused_imports)]
pub use help::{HelpOverlay, KeyBinding, KeyCategory, render_help_overlay};
#[allow(unused_imports)]
pub use layout::{
    AppLayout, SinglePaneLayout, TwoPaneLayout, create_confirm_area, create_help_area,
    create_main_layout, create_popup_area, create_single_pane_layout, create_two_pane_layout,
};
#[allow(unused_imports)]
pub use model_selector::{ModelSelectorState, render_model_selector};
#[allow(unused_imports)]
pub use move_preview::{MovePreviewState, render_move_preview};
#[allow(unused_imports)]
pub use path_editor::{PathEditor, PathEditorAction};
#[allow(unused_imports)]
pub use preview::{
    MarkdownStyler, PreviewRequest, PreviewState, render_frontmatter_preview, render_preview,
    render_preview_with_theme,
};
pub use status::{MessageType, StatusBar};
#[allow(unused_imports)]
pub use suggestions::{SuggestionsPanel, render_suggestions_summary};
#[allow(unused_imports)]
pub use theme::{Symbols, Theme, ThemeVariant};
