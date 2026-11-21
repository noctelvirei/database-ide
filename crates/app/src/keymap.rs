//! The app's actions and their keys: SSMS's shortcuts as listed in the spec's Keyboard
//! table, plus the pane keys. Not remappable in v1.
//!
//! Find and replace (Ctrl+F, Ctrl+H, and Alt+R / Alt+A in the find panel) and the editor's
//! own keys are bound by gpui-component, as are a dialog's keys: Tab and Shift+Tab between
//! fields, Enter for its action and Escape to cancel.
//!
//! The messages strip's Up, Down and Enter work while it has focus, to choose an error and
//! go to its line.
//!
//! The results grids' keys work while a grid has focus (results.rs lists them). Plain
//! arrows, Home, End, Page Up and Page Down are gpui-component's table keys. Ctrl+C and
//! Ctrl+Shift+C copy as SSMS does, without and with headers, and Ctrl+S saves the focused
//! grid's result set to a file. A plan's keys work while it has focus; its Ctrl+S saves the
//! plan rather than the tab.
//!
//! The menu bar's keys (menu_bar.rs) work anywhere in the workbench: Alt+F, Alt+E, Alt+V,
//! Alt+Q and Alt+H open its menus, F10 opens File, and Escape closes Help's panels.
//!
//! The explorer's keys work while it has focus, so they don't take keys from the editor.
//! They follow Windows' file explorer where it has one: F2 renames, Delete deletes,
//! Alt+Enter opens properties, Ctrl+Shift+N makes a folder, Ctrl+X and Ctrl+V move.
//! Ctrl+F filters the objects by name, and the context-menu key (or Shift+F10) opens the
//! selected row's menu: Script as, and Refresh.

use gpui::{App, KeyBinding, actions};

actions!(
    workbench,
    [
        /// Moves focus to the next pane, wrapping after the last (F6).
        NextPane,
        /// Moves focus to the previous pane, wrapping before the first (Shift+F6).
        PrevPane,
        FocusExplorer,
        ToggleResults,
        /// Runs the selection, or the whole tab (F5, Ctrl+E).
        Run,
        CancelRun,
        EstimatedPlan,
        ToggleActualPlan,
        ToggleResultsToFile,
        /// Switches the plan between tree and graph (F9).
        TogglePlanView,
        /// Opens a new query tab on the current connection (Ctrl+N).
        NewQueryTab,
        NextQueryTab,
        CommentLines,
        UncommentLines,
        /// Formats the selection, or the whole tab (Ctrl+K Ctrl+F).
        Format,
        RefreshAutocomplete,
        PickDatabase,
        /// Opens a `.sql` or `.sqlplan` file (Ctrl+O).
        OpenFile,
        /// Saves the tab to its `.sql` file (Ctrl+S).
        SaveFile,
        OpenFileMenu,
        OpenEditMenu,
        OpenViewMenu,
        OpenQueryMenu,
        OpenHelpMenu,
        Quit,
        ShowHistory,
        /// Lists every menu item's keys (Help, Keyboard shortcuts).
        ShowShortcuts,
        /// Shows the version, licences and repository (Help, About).
        ShowAbout,
        /// Closes Help's open panel (Escape).
        ClosePanel,
    ]
);

actions!(
    explorer,
    [
        /// Adds a connection in the selected folder (Insert).
        NewConnection,
        /// Adds a folder in the selected folder (Ctrl+Shift+N).
        NewFolder,
        /// Opens the selected connection or folder's dialog (Alt+Enter).
        EditItem,
        RenameItem,
        /// Deletes the selected connection, or folder and all it holds, after asking (Delete).
        DeleteItem,
        /// Picks up the selected item to move it (Ctrl+X).
        CutItem,
        /// Moves the picked-up item into the selected folder (Ctrl+V).
        PasteItem,
        /// Moves the picked-up item to the top level (Ctrl+Shift+V).
        PasteItemAtTop,
        /// Connects the selected connection, or opens or closes a folder (Enter).
        ConnectItem,
        DisconnectItem,
        /// Moves focus to the explorer's filter box (Ctrl+F).
        FilterObjects,
        ItemMenu,
        /// Opens the selected object's CREATE script in a new query tab.
        ScriptCreate,
        /// Opens the selected object's ALTER script in a new query tab.
        ScriptAlter,
        /// Opens a SELECT of the selected table or view in a new query tab.
        ScriptSelect,
        /// Loads the selected connection's databases, database's objects or table's indexes
        /// again.
        RefreshItem,
        /// Tests the connection dialog's details (Alt+T).
        TestConnection,
        /// Presses a dialog's action from a closed drop-down (Enter).
        ConfirmFromChoice,
    ]
);

actions!(
    messages,
    [
        /// Chooses the previous error that names a line (Up).
        PreviousError,
        /// Chooses the next error that names a line (Down).
        NextError,
        /// Moves the editor's caret to the chosen error's line (Enter).
        GoToError,
    ]
);

actions!(
    results,
    [
        /// Grows the selected block by a row upwards (Shift+Up).
        ExtendUp,
        /// Grows the selected block by a row downwards (Shift+Down).
        ExtendDown,
        /// Grows the selected block by a column to the left (Shift+Left).
        ExtendLeft,
        /// Grows the selected block by a column to the right (Shift+Right).
        ExtendRight,
        FirstCell,
        /// Selects the grid's last cell: the last column of the last row so far (Ctrl+End).
        LastCell,
        SelectAll,
        /// Selects the selected cell's row (Shift+Space).
        SelectRow,
        /// Selects the selected cell's column (Ctrl+Space).
        SelectColumn,
        /// Copies the selected block as tab-separated text (Ctrl+C).
        CopyBlock,
        CopyBlockWithHeaders,
        NextResult,
        PreviousResult,
        /// Fills the results pane with the focused grid or plan, or stacks them again
        /// (Alt+Enter).
        ToggleMaximise,
        PreviousOperator,
        NextOperator,
        /// Selects the plan's first operator, the statement (Home).
        FirstOperator,
        LastOperator,
        /// Selects the operator the selected one feeds (Left).
        ParentOperator,
        /// Selects the selected operator's first input (Right).
        ChildOperator,
        /// Saves the focused plan as a `.sqlplan` file (Ctrl+S).
        SavePlan,
        /// Saves the focused grid's result set as CSV, XLSX or INSERT statements (Ctrl+S).
        SaveResults,
    ]
);

/// Binds every key above for the whole app. Call once, after `gpui_component::init`.
pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("f6", NextPane, None),
        KeyBinding::new("shift-f6", PrevPane, None),
        KeyBinding::new("f8", FocusExplorer, None),
        KeyBinding::new("ctrl-r", ToggleResults, None),
        KeyBinding::new("f5", Run, None),
        KeyBinding::new("ctrl-e", Run, None),
        KeyBinding::new("alt-pause", CancelRun, None),
        KeyBinding::new("ctrl-l", EstimatedPlan, None),
        KeyBinding::new("ctrl-m", ToggleActualPlan, None),
        KeyBinding::new("ctrl-shift-f", ToggleResultsToFile, None),
        KeyBinding::new("f9", TogglePlanView, None),
        KeyBinding::new("ctrl-n", NewQueryTab, None),
        KeyBinding::new("ctrl-tab", NextQueryTab, None),
        KeyBinding::new("ctrl-k ctrl-c", CommentLines, None),
        KeyBinding::new("ctrl-k ctrl-u", UncommentLines, None),
        KeyBinding::new("ctrl-k ctrl-f", Format, None),
        KeyBinding::new("ctrl-shift-r", RefreshAutocomplete, None),
        KeyBinding::new("ctrl-u", PickDatabase, None),
        KeyBinding::new("ctrl-o", OpenFile, None),
        KeyBinding::new("ctrl-s", SaveFile, Some("Workbench")),
        KeyBinding::new("ctrl-shift-h", ShowHistory, Some("Workbench")),
        KeyBinding::new("alt-f", OpenFileMenu, Some("Workbench")),
        KeyBinding::new("f10", OpenFileMenu, Some("Workbench")),
        KeyBinding::new("alt-e", OpenEditMenu, Some("Workbench")),
        KeyBinding::new("alt-v", OpenViewMenu, Some("Workbench")),
        KeyBinding::new("alt-q", OpenQueryMenu, Some("Workbench")),
        KeyBinding::new("alt-h", OpenHelpMenu, Some("Workbench")),
        KeyBinding::new("escape", ClosePanel, Some("MenuPanel")),
        KeyBinding::new("insert", NewConnection, Some("Explorer")),
        KeyBinding::new("ctrl-shift-n", NewFolder, Some("Explorer")),
        KeyBinding::new("alt-enter", EditItem, Some("Explorer")),
        KeyBinding::new("f2", RenameItem, Some("Explorer")),
        KeyBinding::new("delete", DeleteItem, Some("Explorer")),
        KeyBinding::new("ctrl-x", CutItem, Some("Explorer")),
        KeyBinding::new("ctrl-v", PasteItem, Some("Explorer")),
        KeyBinding::new("ctrl-shift-v", PasteItemAtTop, Some("Explorer")),
        KeyBinding::new("enter", ConnectItem, Some("Explorer")),
        KeyBinding::new("ctrl-shift-d", DisconnectItem, Some("Explorer")),
        KeyBinding::new("ctrl-f", FilterObjects, Some("Explorer")),
        KeyBinding::new("menu", ItemMenu, Some("Explorer")),
        KeyBinding::new("shift-f10", ItemMenu, Some("Explorer")),
        KeyBinding::new("alt-t", TestConnection, Some("ConnectionForm")),
        KeyBinding::new("shift-up", ExtendUp, Some("Results")),
        KeyBinding::new("shift-down", ExtendDown, Some("Results")),
        KeyBinding::new("shift-left", ExtendLeft, Some("Results")),
        KeyBinding::new("shift-right", ExtendRight, Some("Results")),
        KeyBinding::new("ctrl-home", FirstCell, Some("Results")),
        KeyBinding::new("ctrl-end", LastCell, Some("Results")),
        KeyBinding::new("ctrl-a", SelectAll, Some("Results")),
        KeyBinding::new("shift-space", SelectRow, Some("Results")),
        KeyBinding::new("ctrl-space", SelectColumn, Some("Results")),
        KeyBinding::new("ctrl-c", CopyBlock, Some("Results")),
        KeyBinding::new("ctrl-shift-c", CopyBlockWithHeaders, Some("Results")),
        KeyBinding::new("ctrl-down", NextResult, Some("Results")),
        KeyBinding::new("ctrl-up", PreviousResult, Some("Results")),
        KeyBinding::new("alt-enter", ToggleMaximise, Some("Results")),
        KeyBinding::new("ctrl-s", SaveResults, Some("Results")),
        KeyBinding::new("up", PreviousOperator, Some("Plan")),
        KeyBinding::new("down", NextOperator, Some("Plan")),
        KeyBinding::new("home", FirstOperator, Some("Plan")),
        KeyBinding::new("end", LastOperator, Some("Plan")),
        KeyBinding::new("left", ParentOperator, Some("Plan")),
        KeyBinding::new("right", ChildOperator, Some("Plan")),
        KeyBinding::new("ctrl-s", SavePlan, Some("Plan")),
        KeyBinding::new("up", PreviousError, Some("Messages")),
        KeyBinding::new("down", NextError, Some("Messages")),
        KeyBinding::new("enter", GoToError, Some("Messages")),
        KeyBinding::new("enter", ConfirmFromChoice, Some("Dialog > Select")),
    ]);
}
