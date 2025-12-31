//! View tab enum for application navigation

/// Current view tab in the application
///
/// The application has multiple tabs that users can switch between
/// using the Tab key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewTab {
    /// Main search view
    Search,
    /// Search history view
    History,
}
