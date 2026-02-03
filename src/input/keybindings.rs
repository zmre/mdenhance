//! Keyboard input handling and vim-style key mapping.
//!
//! Maps crossterm KeyEvents to application-specific KeyActions,
//! supporting both vim-style navigation and standard keys.

// Allow dead code - defines the API for future use
#![allow(dead_code)]

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Actions that can be triggered by keyboard input.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum KeyAction {
    // Navigation
    /// Move up in a list (k, Up)
    Up,
    /// Move down in a list (j, Down)
    Down,
    /// Collapse/go to parent (h, Left)
    Left,
    /// Expand/enter child (l, Right)
    Right,

    // Jumps
    /// Jump to first item (gg)
    First,
    /// Jump to last item (G)
    Last,
    /// Page up (Ctrl+u, PageUp)
    PageUp,
    /// Page down (Ctrl+d, PageDown)
    PageDown,

    // Selection
    /// Confirm selection / open file (Enter)
    Enter,
    /// Toggle item selection (Space)
    Space,

    // Modes
    /// Start search mode (/)
    Search,
    /// Start reverse search (?)
    ReverseSearch,
    /// Toggle help overlay (?)
    Help,
    /// Exit current mode / cancel (Escape)
    Escape,
    /// Quit application (q)
    Quit,

    // Search input
    /// Character input for search
    Char(char),
    /// Backspace in search
    Backspace,
    /// Delete in search
    Delete,

    // Preview scroll
    /// Scroll preview up (Ctrl+p)
    PreviewUp,
    /// Scroll preview down (Ctrl+n)
    PreviewDown,
    /// Toggle preview visibility (p)
    TogglePreview,

    // Suggestions
    /// Accept suggestion (a, y)
    Accept,
    /// Reject suggestion (r, n)
    Reject,
    /// Edit suggestion (e)
    Edit,
    /// Next suggestion (Tab)
    NextSuggestion,
    /// Previous suggestion (Shift+Tab)
    PrevSuggestion,

    // Batch operations
    /// Accept all suggestions (A)
    AcceptAll,
    /// Start batch analysis (B)
    BatchAnalyze,
    /// Save changes (s, Ctrl+s)
    Save,

    // File operations
    /// Refresh file list (R)
    Refresh,
    /// Move file to suggested location (m)
    Move,
    /// Open current file in external editor (v)
    OpenEditor,

    // Queue operations
    /// Skip current file in queue (S)
    Skip,
    /// Mark file for batch processing (Space in browse mode)
    Mark,

    // Model operations
    /// Open model selection overlay (M)
    ModelSelect,

    // List mode operations (T048-T050)
    /// Navigate to next item in list (j in list mode)
    ListNext,
    /// Navigate to previous item in list (k in list mode)
    ListPrev,
    /// Accept current list item (a/y in list mode)
    ListAccept,
    /// Reject current list item (r/n/x in list mode)
    ListReject,
    /// Exit list mode / collapse list (Tab/Esc in list mode)
    ExitListMode,
    /// Enter list mode / expand list (Enter/l in category view)
    EnterListMode,

    // Custom entry (T058)
    /// Open custom entry dialog (+)
    CustomEntry,

    // Folder selection (T5.1-T5.2)
    /// Open folder tree panel for destination selection (f)
    FolderSelect,

    /// Unknown key - not mapped to any action
    Unknown,
}

/// State for tracking multi-key sequences like 'gg'.
#[derive(Debug, Default)]
pub struct KeySequenceState {
    /// Whether 'g' was pressed as the first key of a potential sequence.
    pub pending_g: bool,
}

impl KeySequenceState {
    /// Create a new key sequence state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reset the sequence state.
    pub fn reset(&mut self) {
        self.pending_g = false;
    }
}

/// Map a crossterm KeyEvent to a KeyAction in Browse mode.
///
/// This handles vim-style navigation (j/k/h/l/gg/G) and standard keys.
pub fn map_browse_key(key: &KeyEvent, seq_state: &mut KeySequenceState) -> KeyAction {
    // Check for pending 'g' sequence first
    if seq_state.pending_g {
        seq_state.reset();
        return match key.code {
            KeyCode::Char('g') => KeyAction::First,
            _ => KeyAction::Unknown,
        };
    }

    // Handle modifiers
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('c') => KeyAction::Quit,
            KeyCode::Char('u') => KeyAction::PageUp,
            KeyCode::Char('d') => KeyAction::PageDown,
            KeyCode::Char('p') => KeyAction::PreviewUp,
            KeyCode::Char('n') => KeyAction::PreviewDown,
            KeyCode::Char('s') => KeyAction::Save,
            _ => KeyAction::Unknown,
        };
    }

    match key.code {
        // Navigation
        KeyCode::Char('j') | KeyCode::Down => KeyAction::Down,
        KeyCode::Char('k') | KeyCode::Up => KeyAction::Up,
        KeyCode::Char('h') | KeyCode::Left => KeyAction::Left,
        KeyCode::Char('l') | KeyCode::Right => KeyAction::Right,

        // Jumps
        KeyCode::Char('g') => {
            seq_state.pending_g = true;
            KeyAction::Unknown // Wait for second key
        }
        KeyCode::Char('G') => KeyAction::Last,
        KeyCode::PageUp => KeyAction::PageUp,
        KeyCode::PageDown => KeyAction::PageDown,
        KeyCode::Home => KeyAction::First,
        KeyCode::End => KeyAction::Last,

        // Selection
        KeyCode::Enter => KeyAction::Enter,
        KeyCode::Char(' ') => KeyAction::Space,

        // Modes
        KeyCode::Char('/') => KeyAction::Search,
        KeyCode::Char('?') => KeyAction::Help,
        KeyCode::Esc => KeyAction::Escape,
        KeyCode::Char('q') => KeyAction::Quit,

        // Preview
        KeyCode::Char('p') => KeyAction::TogglePreview,

        // Suggestions
        KeyCode::Char('a' | 'y') => KeyAction::Accept,
        KeyCode::Char('r' | 'n') => KeyAction::Reject,
        KeyCode::Char('e') => KeyAction::Edit,
        KeyCode::Tab => KeyAction::NextSuggestion,
        KeyCode::BackTab => KeyAction::PrevSuggestion,

        // Batch operations
        KeyCode::Char('A') => KeyAction::AcceptAll,
        KeyCode::Char('B') => KeyAction::BatchAnalyze,
        KeyCode::Char('s' | 'w') => KeyAction::Save,

        // File operations
        KeyCode::Char('R') => KeyAction::Refresh,
        KeyCode::Char('m') => KeyAction::Move,
        KeyCode::Char('v') => KeyAction::OpenEditor,

        // Queue operations
        KeyCode::Char('S') => KeyAction::Skip,

        // Model selection
        KeyCode::Char('M') => KeyAction::ModelSelect,

        // Custom entry (T058)
        KeyCode::Char('+') => KeyAction::CustomEntry,

        // Folder selection (T5.1-T5.2)
        KeyCode::Char('f') => KeyAction::FolderSelect,

        _ => KeyAction::Unknown,
    }
}

/// Map a crossterm KeyEvent to a KeyAction in Search mode.
///
/// In search mode, most keys are interpreted as text input.
pub fn map_search_key(key: &KeyEvent) -> KeyAction {
    // Handle modifiers
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('c') => KeyAction::Quit,
            KeyCode::Char('u') => {
                // Clear search input (common readline binding)
                KeyAction::Escape
            }
            _ => KeyAction::Unknown,
        };
    }

    match key.code {
        KeyCode::Esc => KeyAction::Escape,
        KeyCode::Enter => KeyAction::Enter,
        KeyCode::Backspace => KeyAction::Backspace,
        KeyCode::Delete => KeyAction::Delete,
        KeyCode::Left => KeyAction::Left,
        KeyCode::Right => KeyAction::Right,
        KeyCode::Up => KeyAction::Up,
        KeyCode::Down => KeyAction::Down,
        KeyCode::Char(c) => KeyAction::Char(c),
        _ => KeyAction::Unknown,
    }
}

/// Map a crossterm KeyEvent to a KeyAction in Help mode.
///
/// Any key dismisses the help overlay.
pub fn map_help_key(key: &KeyEvent) -> KeyAction {
    // Control+C always quits
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return KeyAction::Quit;
    }

    // Any key closes help
    KeyAction::Escape
}

/// Map a crossterm KeyEvent to a KeyAction in Confirm mode.
pub fn map_confirm_key(key: &KeyEvent) -> KeyAction {
    // Handle modifiers
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return KeyAction::Quit;
    }

    match key.code {
        KeyCode::Char('y' | 'Y') | KeyCode::Enter => KeyAction::Accept,
        KeyCode::Char('n' | 'N') | KeyCode::Esc => KeyAction::Reject,
        _ => KeyAction::Unknown,
    }
}

/// Map a crossterm KeyEvent to a KeyAction in List mode (T048-T050).
///
/// List mode is for navigating within an expanded list of items (tags, people, etc.).
/// Uses j/k for item navigation, a/y for accept, r/n/x for reject, Tab/Esc to exit.
pub fn map_list_mode_key(key: &KeyEvent) -> KeyAction {
    // Handle modifiers
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('c') => KeyAction::Quit,
            _ => KeyAction::Unknown,
        };
    }

    match key.code {
        // Navigation within list (T048)
        KeyCode::Char('j') | KeyCode::Down => KeyAction::ListNext,
        KeyCode::Char('k') | KeyCode::Up => KeyAction::ListPrev,

        // Accept/Reject items (T049)
        KeyCode::Char('a' | 'y') => KeyAction::ListAccept,
        KeyCode::Char('r' | 'n' | 'x') => KeyAction::ListReject,

        // Exit list mode (T050)
        KeyCode::Tab | KeyCode::Esc | KeyCode::Char('q') => KeyAction::ExitListMode,

        // Accept all items in list
        KeyCode::Char('A') => KeyAction::AcceptAll,

        // Custom entry (T058) - also available in list mode
        KeyCode::Char('+') => KeyAction::CustomEntry,

        _ => KeyAction::Unknown,
    }
}

/// Map a crossterm KeyEvent to a KeyAction in Edit mode.
///
/// In edit mode, most keys are interpreted as text input.
pub fn map_edit_key(key: &KeyEvent) -> KeyAction {
    // Handle modifiers
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('c') => KeyAction::Quit,
            KeyCode::Char('a') => KeyAction::First, // Used as Home
            KeyCode::Char('e') => KeyAction::Last,  // Used as End
            _ => KeyAction::Unknown,
        };
    }

    match key.code {
        KeyCode::Esc => KeyAction::Escape,
        KeyCode::Enter => KeyAction::Enter,
        KeyCode::Backspace => KeyAction::Backspace,
        KeyCode::Delete => KeyAction::Delete,
        KeyCode::Left => KeyAction::Left,
        KeyCode::Right => KeyAction::Right,
        KeyCode::Home => KeyAction::First,
        KeyCode::End => KeyAction::Last,
        KeyCode::Char(c) => KeyAction::Char(c),
        _ => KeyAction::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn make_ctrl_key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    #[test]
    fn test_vim_navigation() {
        let mut seq = KeySequenceState::new();

        assert_eq!(
            map_browse_key(&make_key(KeyCode::Char('j')), &mut seq),
            KeyAction::Down
        );
        assert_eq!(
            map_browse_key(&make_key(KeyCode::Char('k')), &mut seq),
            KeyAction::Up
        );
        assert_eq!(
            map_browse_key(&make_key(KeyCode::Char('h')), &mut seq),
            KeyAction::Left
        );
        assert_eq!(
            map_browse_key(&make_key(KeyCode::Char('l')), &mut seq),
            KeyAction::Right
        );
    }

    #[test]
    fn test_arrow_keys() {
        let mut seq = KeySequenceState::new();

        assert_eq!(
            map_browse_key(&make_key(KeyCode::Down), &mut seq),
            KeyAction::Down
        );
        assert_eq!(
            map_browse_key(&make_key(KeyCode::Up), &mut seq),
            KeyAction::Up
        );
        assert_eq!(
            map_browse_key(&make_key(KeyCode::Left), &mut seq),
            KeyAction::Left
        );
        assert_eq!(
            map_browse_key(&make_key(KeyCode::Right), &mut seq),
            KeyAction::Right
        );
    }

    #[test]
    fn test_gg_sequence() {
        let mut seq = KeySequenceState::new();

        // First 'g' should set pending state
        let result = map_browse_key(&make_key(KeyCode::Char('g')), &mut seq);
        assert_eq!(result, KeyAction::Unknown);
        assert!(seq.pending_g);

        // Second 'g' should trigger First
        let result = map_browse_key(&make_key(KeyCode::Char('g')), &mut seq);
        assert_eq!(result, KeyAction::First);
        assert!(!seq.pending_g);
    }

    #[test]
    fn test_g_sequence_broken() {
        let mut seq = KeySequenceState::new();

        // First 'g'
        map_browse_key(&make_key(KeyCode::Char('g')), &mut seq);
        assert!(seq.pending_g);

        // Different key should reset and return Unknown
        let result = map_browse_key(&make_key(KeyCode::Char('j')), &mut seq);
        assert_eq!(result, KeyAction::Unknown);
        assert!(!seq.pending_g);
    }

    #[test]
    fn test_jump_to_last() {
        let mut seq = KeySequenceState::new();
        assert_eq!(
            map_browse_key(&make_key(KeyCode::Char('G')), &mut seq),
            KeyAction::Last
        );
    }

    #[test]
    fn test_ctrl_keys() {
        let mut seq = KeySequenceState::new();

        assert_eq!(
            map_browse_key(&make_ctrl_key('c'), &mut seq),
            KeyAction::Quit
        );
        assert_eq!(
            map_browse_key(&make_ctrl_key('u'), &mut seq),
            KeyAction::PageUp
        );
        assert_eq!(
            map_browse_key(&make_ctrl_key('d'), &mut seq),
            KeyAction::PageDown
        );
    }

    #[test]
    fn test_search_mode_keys() {
        assert_eq!(
            map_search_key(&make_key(KeyCode::Char('a'))),
            KeyAction::Char('a')
        );
        assert_eq!(
            map_search_key(&make_key(KeyCode::Backspace)),
            KeyAction::Backspace
        );
        assert_eq!(map_search_key(&make_key(KeyCode::Esc)), KeyAction::Escape);
        assert_eq!(map_search_key(&make_key(KeyCode::Enter)), KeyAction::Enter);
    }

    #[test]
    fn test_help_mode_keys() {
        // Any key should close help
        assert_eq!(
            map_help_key(&make_key(KeyCode::Char('x'))),
            KeyAction::Escape
        );
        assert_eq!(map_help_key(&make_key(KeyCode::Enter)), KeyAction::Escape);
        assert_eq!(map_help_key(&make_key(KeyCode::Esc)), KeyAction::Escape);

        // Except Ctrl+C which quits
        assert_eq!(map_help_key(&make_ctrl_key('c')), KeyAction::Quit);
    }

    #[test]
    fn test_confirm_mode_keys() {
        assert_eq!(
            map_confirm_key(&make_key(KeyCode::Char('y'))),
            KeyAction::Accept
        );
        assert_eq!(
            map_confirm_key(&make_key(KeyCode::Char('n'))),
            KeyAction::Reject
        );
        assert_eq!(
            map_confirm_key(&make_key(KeyCode::Enter)),
            KeyAction::Accept
        );
        assert_eq!(map_confirm_key(&make_key(KeyCode::Esc)), KeyAction::Reject);
    }

    // List mode tests (T048-T050)

    #[test]
    fn test_list_mode_navigation() {
        // T048: j/k for list navigation
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Char('j'))),
            KeyAction::ListNext
        );
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Down)),
            KeyAction::ListNext
        );
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Char('k'))),
            KeyAction::ListPrev
        );
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Up)),
            KeyAction::ListPrev
        );
    }

    #[test]
    fn test_list_mode_accept_reject() {
        // T049: a/y for accept, r/n/x for reject
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Char('a'))),
            KeyAction::ListAccept
        );
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Char('y'))),
            KeyAction::ListAccept
        );
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Char('r'))),
            KeyAction::ListReject
        );
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Char('n'))),
            KeyAction::ListReject
        );
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Char('x'))),
            KeyAction::ListReject
        );
    }

    #[test]
    fn test_list_mode_exit() {
        // T050: Tab/Esc to exit list mode
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Tab)),
            KeyAction::ExitListMode
        );
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Esc)),
            KeyAction::ExitListMode
        );
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Char('q'))),
            KeyAction::ExitListMode
        );
    }

    #[test]
    fn test_list_mode_ctrl_c_quits() {
        assert_eq!(map_list_mode_key(&make_ctrl_key('c')), KeyAction::Quit);
    }

    // Custom entry tests (T058)

    #[test]
    fn test_custom_entry_keybinding() {
        let mut seq = KeySequenceState::new();
        // + key should open custom entry in browse mode
        assert_eq!(
            map_browse_key(&make_key(KeyCode::Char('+')), &mut seq),
            KeyAction::CustomEntry
        );
    }

    #[test]
    fn test_custom_entry_in_list_mode() {
        // + key should also work in list mode
        assert_eq!(
            map_list_mode_key(&make_key(KeyCode::Char('+'))),
            KeyAction::CustomEntry
        );
    }
}
