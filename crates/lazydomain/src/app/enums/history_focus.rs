//! History view focus enum

/// History view focus (which panel is active)
///
/// When in the history view, focus can be on either the sidebar
/// (list of searches) or the results panel (results within
/// a selected search).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryFocus {
    /// Sidebar (search list) has focus
    Sidebar,
    /// Results panel has focus
    Results,
}
