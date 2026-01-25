//! UI components for the TUI application.
//!
//! This module contains widgets for file tree, preview, suggestions,
//! status bar, help overlay, layout management, inline editor, and theming.

// Allow dead code in UI - these define the public API
#![allow(dead_code)]

mod editor;
mod file_tree;
mod help;
mod layout;
mod preview;
mod status;
mod suggestions;
mod theme;

pub use editor::{render_inline_editor, EditorState};
pub use file_tree::FileTree;
#[allow(unused_imports)]
pub use help::{render_help_overlay, HelpOverlay, KeyBinding, KeyCategory};
#[allow(unused_imports)]
pub use layout::{
    create_confirm_area, create_help_area, create_main_layout, create_popup_area,
    create_single_pane_layout, create_two_pane_layout, AppLayout, SinglePaneLayout, TwoPaneLayout,
};
#[allow(unused_imports)]
pub use preview::{render_frontmatter_preview, render_preview, PreviewState};
pub use status::{MessageType, StatusBar};
#[allow(unused_imports)]
pub use suggestions::{render_suggestions_summary, SuggestionsPanel};
#[allow(unused_imports)]
pub use theme::{Symbols, Theme, ThemeVariant};
