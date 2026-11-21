# Doc comment audit, 2026-11-20

Source revision: `4ba8bed` (main, after the plain comment audit in [comments-2026-11-20.md](comments-2026-11-20.md)). The owner ruled that CODE_STANDARDS.md's Comments section, not the old rule that every public item gets a doc comment, decides which doc comments stay. Every doc comment block was read beside the item it documents and given one disposition.

## Scope

- Covered and fully audited: every `///` and `//!` block in the 153 tracked `.rs` files under `crates/`, 1,676 blocks in all, found with the same Rust-aware lexer as the first audit. A block is a run of consecutive doc lines of one kind.
- 28 of those blocks are the plain comments the first audit turned into doc comments; they were judged then and are listed here as kept.
- There are still no `// SAFETY:` comments.
- Not covered: the verify skill's judge files and Markdown, as before.

## Result

| Category | Blocks | Lines removed | Outcome |
|---|---|---|---|
| Keep | 1,362 | 31, from 18 trimmed blocks | stays; trimmed sentences deleted, moved to an ADR or ticketed |
| Tautology | 233 | 236 | deleted |
| Stale | 19 | 19 | deleted; each row below says what the code does instead |
| Decision | 14 | 19 | deleted; rule in ADRs 0002 to 0005, or already recorded there |
| Excuse | 5 | 4 | 4 deleted with a ticket; 1 kept with a ticket |
| Protected | 15 | 0 | stays (doctests and code examples) |

309 doc comment lines are gone (2,405 counted comment lines down to 2,096) and `scripts/comment-allowance.json` is tightened to match; one file no longer has any. Removing the field docs inside eight enum variants let rustfmt join each variant onto one line (29 lines down to 8). That drops each variant's trailing comma, which is the only code token that changed: a comment-stripped token diff against `4ba8bed` shows no other difference. ADRs 0002 to 0005 gained 20 rules.

Doc comments become `#[doc]` attributes that macros can read, so the deletions were checked against the two readers here: no block in `crates/dbide-cli` (clap's `--help` text) changed, and the app never calls gpui's `Action::documentation`; Help > Keyboard shortcuts takes its text from the menu labels.

## Tickets

| Ticket | Blocks |
|---|---|
| DAT-83 (#67), a physical Alt+Break cancels nothing | D0262 and D0703 trims |
| DAT-84 (#68), Comment and Uncomment lines | D0281, D0695, D0657 trim |
| DAT-85 (#69), TlsMode::Optional requires encryption on SQL Server | D0853, kept: the doc states the intended behaviour and the code is what is wrong |
| DAT-86 (#70), credential storage on macOS and Linux | D0909 |
| DAT-87 (#71), temporal text versus date/time types | D1457, D1552 trim |
| DAT-88 (#72), plan icon phrase order | D0587, kept: the doc is right and `BY_WORDS` breaks it |

## Unresolved

- D0639, the `crates/app/src/ui_script.rs` module doc, is protected (it holds the script format example). It says a mark waits up to 10 s, but the runner waits 30 s. Fixing the doc means rewriting kept wording, which this audit doesn't do.
- Dead code, found while reading, not changed here: `mssql::Error::Server`, `mysql::Error::ConnectTimeout`, `mysql::Error::Server` and `postgres::Error::ConnectTimeout` are never constructed.

## Every block

| Id | Where (at 4ba8bed) | Category | Disposition | Removed text |
|---|---|---|---|---|
| D0001 | `crates/app/src/choice.rs`:1 | keep | kept |  |
| D0002 | `crates/app/src/choice.rs`:10 | tautology | deleted | /// A select whose rows are a table's labels. |
| D0003 | `crates/app/src/choice.rs`:13-14 | keep | kept |  |
| D0004 | `crates/app/src/choice.rs`:26-27 | keep | kept |  |
| D0005 | `crates/app/src/choice.rs`:36 | tautology | deleted | /// The chosen row's label. |
| D0006 | `crates/app/src/choice.rs`:45-50 | keep | kept |  |
| D0007 | `crates/app/src/connection_dialog.rs`:1-5 | keep | kept |  |
| D0008 | `crates/app/src/connection_dialog.rs`:47 | tautology | deleted | /// The danger check choices; the first inherits from the folder. |
| D0009 | `crates/app/src/connection_dialog.rs`:54 | tautology | deleted | /// Where Test stands, shown under the form. |
| D0010 | `crates/app/src/connection_dialog.rs`:64-65 | keep | kept |  |
| D0011 | `crates/app/src/connection_dialog.rs`:81 | keep | kept |  |
| D0012 | `crates/app/src/connection_dialog.rs`:86 | keep | kept |  |
| D0013 | `crates/app/src/connection_dialog.rs`:89 | keep | kept |  |
| D0014 | `crates/app/src/connection_dialog.rs`:111 | keep | kept |  |
| D0015 | `crates/app/src/connection_dialog.rs`:117-118 | keep | kept |  |
| D0016 | `crates/app/src/connection_dialog.rs`:123 | keep | kept |  |
| D0017 | `crates/app/src/connection_dialog.rs`:208 | tautology | deleted | /// The field the dialog focuses when it opens. |
| D0018 | `crates/app/src/connection_dialog.rs`:213-214 | keep | kept |  |
| D0019 | `crates/app/src/connection_dialog.rs`:230 | keep | kept |  |
| D0020 | `crates/app/src/connection_dialog.rs`:261-262 | keep | kept |  |
| D0021 | `crates/app/src/connection_dialog.rs`:278 | keep | kept |  |
| D0022 | `crates/app/src/connection_dialog.rs`:326-327 | keep | kept |  |
| D0023 | `crates/app/src/explorer.rs`:1-8 | keep | kept |  |
| D0024 | `crates/app/src/explorer.rs`:46 | keep | kept |  |
| D0025 | `crates/app/src/explorer.rs`:48 | keep | kept |  |
| D0026 | `crates/app/src/explorer.rs`:50 | keep | kept |  |
| D0027 | `crates/app/src/explorer.rs`:52 | keep | kept |  |
| D0028 | `crates/app/src/explorer.rs`:57 | keep | kept |  |
| D0029 | `crates/app/src/explorer.rs`:61 | keep | kept |  |
| D0030 | `crates/app/src/explorer.rs`:67 | keep | kept |  |
| D0031 | `crates/app/src/explorer.rs`:69 | keep | kept |  |
| D0032 | `crates/app/src/explorer.rs`:81 | keep | kept |  |
| D0033 | `crates/app/src/explorer.rs`:88 | keep | kept |  |
| D0034 | `crates/app/src/explorer.rs`:90 | keep | kept |  |
| D0035 | `crates/app/src/explorer.rs`:95 | tautology | deleted | /// True for the rows that stand in for a list rather than show an item. |
| D0036 | `crates/app/src/explorer.rs`:109-110 | keep | kept |  |
| D0037 | `crates/app/src/explorer.rs`:121 | keep | kept |  |
| D0038 | `crates/app/src/explorer.rs`:125 | keep | kept |  |
| D0039 | `crates/app/src/explorer.rs`:129 | keep | kept |  |
| D0040 | `crates/app/src/explorer.rs`:149 | keep | kept |  |
| D0041 | `crates/app/src/explorer.rs`:153 | keep | kept |  |
| D0042 | `crates/app/src/explorer.rs`:155-157 | keep | kept |  |
| D0043 | `crates/app/src/explorer.rs`:159 | tautology | deleted | /// The number the next connect attempt gets. |
| D0044 | `crates/app/src/explorer.rs`:161 | stale | deleted; explorer.rs expanded also holds connection IDs (items checks c.id) and object row IDs (TreeEvent::Expanded and objects.rs toggle insert any row ID), not only folders. | /// Folders the user has opened, by ID. |
| D0045 | `crates/app/src/explorer.rs`:163 | keep | kept |  |
| D0046 | `crates/app/src/explorer.rs`:166 | keep | kept |  |
| D0047 | `crates/app/src/explorer.rs`:170 | keep | kept |  |
| D0048 | `crates/app/src/explorer.rs`:177 | keep | kept |  |
| D0049 | `crates/app/src/explorer.rs`:237-242 | keep | kept |  |
| D0050 | `crates/app/src/explorer.rs`:252-253 | keep | kept |  |
| D0051 | `crates/app/src/explorer.rs`:307 | keep | kept |  |
| D0052 | `crates/app/src/explorer.rs`:346-347 | keep | kept |  |
| D0053 | `crates/app/src/explorer.rs`:357-359 | keep | kept |  |
| D0054 | `crates/app/src/explorer.rs`:373 | keep | kept |  |
| D0055 | `crates/app/src/explorer.rs`:402 | keep | kept |  |
| D0056 | `crates/app/src/explorer.rs`:423 | keep | kept |  |
| D0057 | `crates/app/src/explorer.rs`:434-438 | keep | kept |  |
| D0058 | `crates/app/src/explorer.rs`:450 | keep | kept |  |
| D0059 | `crates/app/src/explorer.rs`:501-503 | keep | kept |  |
| D0060 | `crates/app/src/explorer.rs`:818 | keep | kept |  |
| D0061 | `crates/app/src/explorer.rs`:827-828 | keep | kept |  |
| D0062 | `crates/app/src/explorer.rs`:848 | keep | kept |  |
| D0063 | `crates/app/src/explorer/connect.rs`:1-4 | keep | kept |  |
| D0064 | `crates/app/src/explorer/connect.rs`:19 | tautology | deleted | /// What to do once a connection's password is known. |
| D0065 | `crates/app/src/explorer/connect.rs`:22 | keep | kept |  |
| D0066 | `crates/app/src/explorer/connect.rs`:24 | keep | kept |  |
| D0067 | `crates/app/src/explorer/connect.rs`:26 | keep | kept |  |
| D0068 | `crates/app/src/explorer/connect.rs`:31-32 | keep | kept |  |
| D0069 | `crates/app/src/explorer/connect.rs`:44 | keep | kept |  |
| D0070 | `crates/app/src/explorer/connect.rs`:73-75 | keep | kept |  |
| D0071 | `crates/app/src/explorer/connect.rs`:90-91 | keep | kept |  |
| D0072 | `crates/app/src/explorer/connect.rs`:138-139 | keep | kept |  |
| D0073 | `crates/app/src/explorer/connect.rs`:150-151 | keep | kept |  |
| D0074 | `crates/app/src/explorer/connect.rs`:159-161 | keep | kept |  |
| D0075 | `crates/app/src/explorer/objects.rs`:1-12 | keep | kept |  |
| D0076 | `crates/app/src/explorer/objects.rs`:33 | keep | kept |  |
| D0077 | `crates/app/src/explorer/objects.rs`:36 | keep | kept |  |
| D0078 | `crates/app/src/explorer/objects.rs`:38 | keep | kept |  |
| D0079 | `crates/app/src/explorer/objects.rs`:40 | keep | kept |  |
| D0080 | `crates/app/src/explorer/objects.rs`:42-43 | keep | kept |  |
| D0081 | `crates/app/src/explorer/objects.rs`:45 | keep | kept |  |
| D0082 | `crates/app/src/explorer/objects.rs`:48 | keep | kept |  |
| D0083 | `crates/app/src/explorer/objects.rs`:50 | keep | kept |  |
| D0084 | `crates/app/src/explorer/objects.rs`:54 | keep | kept |  |
| D0085 | `crates/app/src/explorer/objects.rs`:59 | keep | kept |  |
| D0086 | `crates/app/src/explorer/objects.rs`:63 | keep | kept |  |
| D0087 | `crates/app/src/explorer/objects.rs`:66 | keep | kept |  |
| D0088 | `crates/app/src/explorer/objects.rs`:72 | tautology | deleted | /// A list's load state. |
| D0089 | `crates/app/src/explorer/objects.rs`:109 | keep | kept |  |
| D0090 | `crates/app/src/explorer/objects.rs`:129-130 | keep | kept |  |
| D0091 | `crates/app/src/explorer/objects.rs`:147 | keep | kept |  |
| D0092 | `crates/app/src/explorer/objects.rs`:162 | keep | kept |  |
| D0093 | `crates/app/src/explorer/objects.rs`:169 | keep | kept |  |
| D0094 | `crates/app/src/explorer/objects.rs`:215-217 | keep | kept |  |
| D0095 | `crates/app/src/explorer/objects.rs`:231 | keep | kept |  |
| D0096 | `crates/app/src/explorer/objects.rs`:238 | keep | kept |  |
| D0097 | `crates/app/src/explorer/objects.rs`:262 | keep | kept |  |
| D0098 | `crates/app/src/explorer/objects.rs`:287 | keep | kept |  |
| D0099 | `crates/app/src/explorer/objects.rs`:297 | keep | kept |  |
| D0100 | `crates/app/src/explorer/objects.rs`:308 | keep | kept |  |
| D0101 | `crates/app/src/explorer/objects.rs`:316 | keep | kept |  |
| D0102 | `crates/app/src/explorer/objects.rs`:322-325 | keep | kept |  |
| D0103 | `crates/app/src/explorer/objects.rs`:347 | tautology | deleted | /// The children placeholder or rows for a list in state `load`. |
| D0104 | `crates/app/src/explorer/objects.rs`:367-368 | keep | kept |  |
| D0105 | `crates/app/src/explorer/objects.rs`:398 | keep | kept |  |
| D0106 | `crates/app/src/explorer/objects.rs`:405 | keep | kept |  |
| D0107 | `crates/app/src/explorer/objects.rs`:430 | keep | kept |  |
| D0108 | `crates/app/src/explorer/objects.rs`:521 | keep | kept |  |
| D0109 | `crates/app/src/explorer/objects.rs`:573 | keep | kept |  |
| D0110 | `crates/app/src/explorer/objects.rs`:582 | keep | kept |  |
| D0111 | `crates/app/src/explorer/objects.rs`:600-601 | keep | kept |  |
| D0112 | `crates/app/src/explorer/objects.rs`:649-651 | keep | kept |  |
| D0113 | `crates/app/src/explorer/objects.rs`:679-680 | keep | kept |  |
| D0114 | `crates/app/src/explorer/objects.rs`:716 | keep | kept |  |
| D0115 | `crates/app/src/explorer/objects.rs`:782-783 | keep | kept |  |
| D0116 | `crates/app/src/explorer/objects.rs`:791 | tautology | deleted | /// A query tab's target on `database` of connected connection `connection`. |
| D0117 | `crates/app/src/explorer/objects.rs`:805-806 | keep | kept |  |
| D0118 | `crates/app/src/explorer/objects.rs`:824 | tautology | deleted | /// The selected object, with the connection and database it is in. |
| D0119 | `crates/app/src/explorer/objects.rs`:843-844 | keep | kept |  |
| D0120 | `crates/app/src/explorer/objects.rs`:859-860 | keep | kept |  |
| D0121 | `crates/app/src/explorer/objects.rs`:894-895 | keep | kept |  |
| D0122 | `crates/app/src/explorer/objects.rs`:929-930 | keep | kept |  |
| D0123 | `crates/app/src/explorer/search.rs`:1-11 | keep | kept |  |
| D0124 | `crates/app/src/explorer/search.rs`:24 | keep | kept |  |
| D0125 | `crates/app/src/explorer/search.rs`:27 | keep | kept |  |
| D0126 | `crates/app/src/explorer/search.rs`:36 | keep | kept |  |
| D0127 | `crates/app/src/explorer/search.rs`:38 | keep | kept |  |
| D0128 | `crates/app/src/explorer/search.rs`:40 | keep | kept |  |
| D0129 | `crates/app/src/explorer/search.rs`:52 | tautology | deleted | /// The hit in `database` with catalog key `key`. |
| D0130 | `crates/app/src/explorer/search.rs`:63-64 | keep | kept |  |
| D0131 | `crates/app/src/explorer/search.rs`:70 | tautology | deleted | /// The filter's text, trimmed and in lower case. |
| D0132 | `crates/app/src/explorer/search.rs`:75 | keep | kept |  |
| D0133 | `crates/app/src/explorer/search.rs`:80 | keep | kept |  |
| D0134 | `crates/app/src/explorer/search.rs`:103-104 | keep | kept |  |
| D0135 | `crates/app/src/explorer/search.rs`:116-119 | keep | kept |  |
| D0136 | `crates/app/src/explorer/search.rs`:151 | keep | kept |  |
| D0137 | `crates/app/src/explorer/search.rs`:159-160 | keep | kept |  |
| D0138 | `crates/app/src/explorer/search.rs`:186-187 | keep | kept |  |
| D0139 | `crates/app/src/explorer/search.rs`:235 | keep | kept |  |
| D0140 | `crates/app/src/export_file.rs`:1-3 | keep | kept |  |
| D0141 | `crates/app/src/export_file.rs`:12 | decision | deleted; rule in ADR 0002 | /// The name the save prompt suggests; CSV is the format most people want. |
| D0142 | `crates/app/src/export_file.rs`:15-18 | keep | kept |  |
| D0143 | `crates/app/src/export_file.rs`:34-35 | keep | kept |  |
| D0144 | `crates/app/src/export_file.rs`:48 | tautology | deleted | /// `path`'s extension in lower case. |
| D0145 | `crates/app/src/export_file.rs`:55-56 | keep | kept |  |
| D0146 | `crates/app/src/export_file.rs`:62 | tautology | deleted | /// `dir/name.ext` gives `name`. |
| D0147 | `crates/app/src/export_file.rs`:70-73 | keep | kept |  |
| D0148 | `crates/app/src/export_file.rs`:88 | keep | kept |  |
| D0149 | `crates/app/src/file_prompt.rs`:1-3 | keep | kept |  |
| D0150 | `crates/app/src/file_prompt.rs`:12-13 | keep | kept |  |
| D0151 | `crates/app/src/file_prompt.rs`:20 | tautology | deleted | /// Queues `path` as the answer to the next prompt. |
| D0152 | `crates/app/src/file_prompt.rs`:26 | keep | kept |  |
| D0153 | `crates/app/src/file_prompt.rs`:44 | keep | kept |  |
| D0154 | `crates/app/src/file_prompt.rs`:54 | keep | kept |  |
| D0155 | `crates/app/src/folder_dialog.rs`:1-2 | keep | kept |  |
| D0156 | `crates/app/src/folder_dialog.rs`:19 | keep | kept |  |
| D0157 | `crates/app/src/folder_dialog.rs`:26 | keep | kept |  |
| D0158 | `crates/app/src/folder_dialog.rs`:44 | keep | kept |  |
| D0159 | `crates/app/src/folder_dialog.rs`:67 | keep | kept |  |
| D0160 | `crates/app/src/folder_dialog.rs`:82 | keep | kept |  |
| D0161 | `crates/app/src/history.rs`:1-4 | keep | kept |  |
| D0162 | `crates/app/src/history.rs`:13 | tautology | deleted | /// How long an entry is kept. |
| D0163 | `crates/app/src/history.rs`:16-17 | keep | kept |  |
| D0164 | `crates/app/src/history.rs`:20 | keep | kept |  |
| D0165 | `crates/app/src/history.rs`:23 | keep | kept |  |
| D0166 | `crates/app/src/history.rs`:25 | keep | kept |  |
| D0167 | `crates/app/src/history.rs`:27 | keep | kept |  |
| D0168 | `crates/app/src/history.rs`:29 | keep | kept |  |
| D0169 | `crates/app/src/history.rs`:32 | keep | kept |  |
| D0170 | `crates/app/src/history.rs`:37 | tautology | deleted | /// How a run ended. |
| D0171 | `crates/app/src/history.rs`:41 | keep | kept |  |
| D0172 | `crates/app/src/history.rs`:45 | keep | kept |  |
| D0173 | `crates/app/src/history.rs`:52 | keep | kept |  |
| D0174 | `crates/app/src/history.rs`:58 | tautology | deleted | /// Milliseconds since the Unix epoch, now. |
| D0175 | `crates/app/src/history.rs`:65 | keep | kept |  |
| D0176 | `crates/app/src/history.rs`:80-81 | keep | kept |  |
| D0177 | `crates/app/src/history.rs`:111-112 | keep | kept |  |
| D0178 | `crates/app/src/history.rs`:131-132 | keep | kept |  |
| D0179 | `crates/app/src/history.rs`:158 | tautology | deleted | /// How long ago something happened, as the panel says it. |
| D0180 | `crates/app/src/history_panel.rs`:1-3 | keep | kept |  |
| D0181 | `crates/app/src/history_panel.rs`:20 | keep | kept |  |
| D0182 | `crates/app/src/history_panel.rs`:23 | tautology | deleted | /// The open panel. |
| D0183 | `crates/app/src/history_panel.rs`:28 | keep | kept |  |
| D0184 | `crates/app/src/history_panel.rs`:32 | keep | kept |  |
| D0185 | `crates/app/src/history_panel.rs`:36 | keep | kept |  |
| D0186 | `crates/app/src/history_panel.rs`:38 | keep | kept |  |
| D0187 | `crates/app/src/history_panel.rs`:43-44 | keep | kept |  |
| D0188 | `crates/app/src/history_panel.rs`:146 | tautology | deleted | /// What the panel shows now. |
| D0189 | `crates/app/src/keymap.rs`:1-24 | keep | kept |  |
| D0190 | `crates/app/src/keymap.rs`:31 | keep | kept |  |
| D0191 | `crates/app/src/keymap.rs`:33 | keep | kept |  |
| D0192 | `crates/app/src/keymap.rs`:35 | tautology | deleted | /// Moves focus to the object explorer (F8). |
| D0193 | `crates/app/src/keymap.rs`:37 | tautology | deleted | /// Hides or shows the results pane (Ctrl+R). |
| D0194 | `crates/app/src/keymap.rs`:39 | keep | kept |  |
| D0195 | `crates/app/src/keymap.rs`:41 | tautology | deleted | /// Cancels the running query (Alt+Break). |
| D0196 | `crates/app/src/keymap.rs`:43 | tautology | deleted | /// Shows the estimated plan (Ctrl+L). |
| D0197 | `crates/app/src/keymap.rs`:45 | tautology | deleted | /// Turns including the actual plan on or off (Ctrl+M). |
| D0198 | `crates/app/src/keymap.rs`:47-48 | tautology | deleted | /// Turns sending each run's rows to a file instead of the grid on or off /// (Ctrl+Shift+F). |
| D0199 | `crates/app/src/keymap.rs`:50 | keep | kept |  |
| D0200 | `crates/app/src/keymap.rs`:52 | keep | kept |  |
| D0201 | `crates/app/src/keymap.rs`:54 | tautology | deleted | /// Moves to the next query tab (Ctrl+Tab). |
| D0202 | `crates/app/src/keymap.rs`:56 | tautology | deleted | /// Comments out the selected lines (Ctrl+K Ctrl+C). |
| D0203 | `crates/app/src/keymap.rs`:58 | tautology | deleted | /// Uncomments the selected lines (Ctrl+K Ctrl+U). |
| D0204 | `crates/app/src/keymap.rs`:60 | keep | kept |  |
| D0205 | `crates/app/src/keymap.rs`:62 | tautology | deleted | /// Reloads the autocomplete object list (Ctrl+Shift+R). |
| D0206 | `crates/app/src/keymap.rs`:64 | tautology | deleted | /// Picks the tab's current database (Ctrl+U). |
| D0207 | `crates/app/src/keymap.rs`:66 | keep | kept |  |
| D0208 | `crates/app/src/keymap.rs`:68 | keep | kept |  |
| D0209 | `crates/app/src/keymap.rs`:70 | tautology | deleted | /// Opens the menu bar's File menu (Alt+F, F10). |
| D0210 | `crates/app/src/keymap.rs`:72 | tautology | deleted | /// Opens the menu bar's Edit menu (Alt+E). |
| D0211 | `crates/app/src/keymap.rs`:74 | tautology | deleted | /// Opens the menu bar's View menu (Alt+V). |
| D0212 | `crates/app/src/keymap.rs`:76 | tautology | deleted | /// Opens the menu bar's Query menu (Alt+Q). |
| D0213 | `crates/app/src/keymap.rs`:78 | tautology | deleted | /// Opens the menu bar's Help menu (Alt+H). |
| D0214 | `crates/app/src/keymap.rs`:80 | tautology | deleted | /// Closes the app (File, Exit). |
| D0215 | `crates/app/src/keymap.rs`:82 | tautology | deleted | /// Opens the query history panel (Ctrl+Shift+H). |
| D0216 | `crates/app/src/keymap.rs`:84 | keep | kept |  |
| D0217 | `crates/app/src/keymap.rs`:86 | keep | kept |  |
| D0218 | `crates/app/src/keymap.rs`:88 | keep | kept |  |
| D0219 | `crates/app/src/keymap.rs`:96 | keep | kept |  |
| D0220 | `crates/app/src/keymap.rs`:98 | keep | kept |  |
| D0221 | `crates/app/src/keymap.rs`:100 | keep | kept |  |
| D0222 | `crates/app/src/keymap.rs`:102 | tautology | deleted | /// Renames the selected connection or folder (F2). |
| D0223 | `crates/app/src/keymap.rs`:104 | keep | kept |  |
| D0224 | `crates/app/src/keymap.rs`:106 | keep | kept |  |
| D0225 | `crates/app/src/keymap.rs`:108 | keep | kept |  |
| D0226 | `crates/app/src/keymap.rs`:110 | keep | kept |  |
| D0227 | `crates/app/src/keymap.rs`:112 | keep | kept |  |
| D0228 | `crates/app/src/keymap.rs`:114 | tautology | deleted | /// Disconnects the selected connection (Ctrl+Shift+D). |
| D0229 | `crates/app/src/keymap.rs`:116 | keep | kept |  |
| D0230 | `crates/app/src/keymap.rs`:118 | tautology | deleted | /// Opens the selected row's menu (the context-menu key, Shift+F10). |
| D0231 | `crates/app/src/keymap.rs`:120 | keep | kept |  |
| D0232 | `crates/app/src/keymap.rs`:122 | keep | kept |  |
| D0233 | `crates/app/src/keymap.rs`:124 | keep | kept |  |
| D0234 | `crates/app/src/keymap.rs`:126-127 | keep | kept |  |
| D0235 | `crates/app/src/keymap.rs`:129 | keep | kept |  |
| D0236 | `crates/app/src/keymap.rs`:131 | keep | kept |  |
| D0237 | `crates/app/src/keymap.rs`:139 | keep | kept |  |
| D0238 | `crates/app/src/keymap.rs`:141 | keep | kept |  |
| D0239 | `crates/app/src/keymap.rs`:143 | keep | kept |  |
| D0240 | `crates/app/src/keymap.rs`:151 | keep | kept |  |
| D0241 | `crates/app/src/keymap.rs`:153 | keep | kept |  |
| D0242 | `crates/app/src/keymap.rs`:155 | keep | kept |  |
| D0243 | `crates/app/src/keymap.rs`:157 | keep | kept |  |
| D0244 | `crates/app/src/keymap.rs`:159 | tautology | deleted | /// Selects the grid's first cell (Ctrl+Home). |
| D0245 | `crates/app/src/keymap.rs`:161 | keep | kept |  |
| D0246 | `crates/app/src/keymap.rs`:163 | tautology | deleted | /// Selects every cell of the grid (Ctrl+A). |
| D0247 | `crates/app/src/keymap.rs`:165 | keep | kept |  |
| D0248 | `crates/app/src/keymap.rs`:167 | keep | kept |  |
| D0249 | `crates/app/src/keymap.rs`:169 | keep | kept |  |
| D0250 | `crates/app/src/keymap.rs`:171 | tautology | deleted | /// Copies the selected block with its column names (Ctrl+Shift+C). |
| D0251 | `crates/app/src/keymap.rs`:173 | stale | deleted; keymap.rs action NextResult: says it moves to the next result set's grid, but step_grid in results.rs steps through all sections, plans included, as the results.rs module doc says (Ctrl+Down moves between grids and plans). | /// Moves to the next result set's grid (Ctrl+Down). |
| D0252 | `crates/app/src/keymap.rs`:175 | stale | deleted; keymap.rs action PreviousResult: says it moves to the previous result set's grid, but step_grid in results.rs steps through all sections, plans included, as the results.rs module doc says (Ctrl+Up moves between grids and plans). | /// Moves to the previous result set's grid (Ctrl+Up). |
| D0253 | `crates/app/src/keymap.rs`:177-178 | keep | kept |  |
| D0254 | `crates/app/src/keymap.rs`:180 | tautology | deleted | /// Selects the plan's previous operator (Up). |
| D0255 | `crates/app/src/keymap.rs`:182 | tautology | deleted | /// Selects the plan's next operator (Down). |
| D0256 | `crates/app/src/keymap.rs`:184 | keep | kept |  |
| D0257 | `crates/app/src/keymap.rs`:186 | tautology | deleted | /// Selects the plan's last operator (End). |
| D0258 | `crates/app/src/keymap.rs`:188 | keep | kept |  |
| D0259 | `crates/app/src/keymap.rs`:190 | keep | kept |  |
| D0260 | `crates/app/src/keymap.rs`:192 | keep | kept |  |
| D0261 | `crates/app/src/keymap.rs`:194 | keep | kept |  |
| D0262 | `crates/app/src/keymap.rs`:199-202 | keep | kept; trimmed, ticket DAT-83 (#67) | Alt+Break is bound as `alt-pause`, but gpui 0.3.12 does not translate the Windows Pause/Break key into a keystroke, so a physical Alt+Break does not reach the app yet. |
| D0263 | `crates/app/src/main.rs`:1-5 | keep | kept |  |
| D0264 | `crates/app/src/main.rs`:49 | protected | kept (doctest or code example) |  |
| D0265 | `crates/app/src/main.rs`:52 | protected | kept (doctest or code example) |  |
| D0266 | `crates/app/src/main.rs`:55 | protected | kept (doctest or code example) |  |
| D0267 | `crates/app/src/main.rs`:143 | keep | kept |  |
| D0268 | `crates/app/src/menu_bar.rs`:1-13 | keep | kept; trimmed, already in docs/spec.md, Menu bar | The bar is built from gpui-component's `PopupMenu` rather than its `AppMenuBar`, whose menus can't be opened by Alt+letter without changing gpui-kit. |
| D0269 | `crates/app/src/menu_bar.rs`:34 | keep | kept |  |
| D0270 | `crates/app/src/menu_bar.rs`:47 | keep | kept |  |
| D0271 | `crates/app/src/menu_bar.rs`:58 | keep | kept |  |
| D0272 | `crates/app/src/menu_bar.rs`:65-66 | keep | kept |  |
| D0273 | `crates/app/src/menu_bar.rs`:69 | keep | kept |  |
| D0274 | `crates/app/src/menu_bar.rs`:71 | keep | kept |  |
| D0275 | `crates/app/src/menu_bar.rs`:73 | keep | kept |  |
| D0276 | `crates/app/src/menu_bar.rs`:78 | tautology | deleted | /// The active tab's plans show as a graph. |
| D0277 | `crates/app/src/menu_bar.rs`:80 | keep | kept |  |
| D0278 | `crates/app/src/menu_bar.rs`:82 | stale | deleted; menu_bar.rs Situation::edit_target: the doc says the other menus' actions also go here, but target() sends them to `previous`, and edit_target is the editor rather than the focus before the menu whenever focus was outside the results (workbench.rs situation). | /// Where Edit's actions go, and the other menus' (the focus before the menu opened). |
| D0279 | `crates/app/src/menu_bar.rs`:87 | keep | kept |  |
| D0280 | `crates/app/src/menu_bar.rs`:92 | keep | kept |  |
| D0281 | `crates/app/src/menu_bar.rs`:112 | excuse | deleted; ticket DAT-84 (#68) | /// `menu`'s items in `s`. Items for features not built yet are left out. |
| D0282 | `crates/app/src/menu_bar.rs`:175 | tautology | deleted | /// Where `menu`'s actions go. |
| D0283 | `crates/app/src/menu_bar.rs`:183-184 | keep | kept |  |
| D0284 | `crates/app/src/menu_bar.rs`:192 | keep | kept |  |
| D0285 | `crates/app/src/menu_bar.rs`:194 | keep | kept |  |
| D0286 | `crates/app/src/menu_bar.rs`:199 | keep | kept |  |
| D0287 | `crates/app/src/menu_bar.rs`:203 | keep | kept |  |
| D0288 | `crates/app/src/menu_bar.rs`:207 | keep | kept |  |
| D0289 | `crates/app/src/menu_bar.rs`:215 | keep | kept |  |
| D0290 | `crates/app/src/menu_bar.rs`:220 | keep | kept |  |
| D0291 | `crates/app/src/menu_bar.rs`:228 | keep | kept |  |
| D0292 | `crates/app/src/menu_bar.rs`:230 | keep | kept |  |
| D0293 | `crates/app/src/menu_bar.rs`:244 | keep | kept |  |
| D0294 | `crates/app/src/menu_bar.rs`:313-315 | keep | kept |  |
| D0295 | `crates/app/src/menu_bar.rs`:322 | keep | kept |  |
| D0296 | `crates/app/src/menu_bar.rs`:329 | keep | kept |  |
| D0297 | `crates/app/src/menu_bar.rs`:334 | stale | deleted; menu_bar.rs MenuBar::show_shortcuts: the doc says it shows the shortcuts or About, but this function only builds and shows the Shortcuts panel; About is show_about. | /// Help's panels: the keyboard shortcuts of every menu item, or About. |
| D0298 | `crates/app/src/menu_bar.rs`:362 | keep | kept |  |
| D0299 | `crates/app/src/menu_bar.rs`:375 | keep | kept |  |
| D0300 | `crates/app/src/menu_bar.rs`:391-392 | keep | kept |  |
| D0301 | `crates/app/src/menu_bar.rs`:483-484 | keep | kept |  |
| D0302 | `crates/app/src/menu_bar.rs`:501 | keep | kept |  |
| D0303 | `crates/app/src/menu_bar.rs`:572 | tautology | deleted | /// The action that opens `menu`, as its Alt key does. |
| D0304 | `crates/app/src/messages.rs`:1-6 | keep | kept |  |
| D0305 | `crates/app/src/messages.rs`:11 | tautology | deleted | /// How a line is drawn. |
| D0306 | `crates/app/src/messages.rs`:15 | keep | kept |  |
| D0307 | `crates/app/src/messages.rs`:17 | keep | kept |  |
| D0308 | `crates/app/src/messages.rs`:19 | keep | kept |  |
| D0309 | `crates/app/src/messages.rs`:23 | tautology | deleted | /// One line of the strip. |
| D0310 | `crates/app/src/messages.rs`:28 | keep | kept |  |
| D0311 | `crates/app/src/messages.rs`:33 | keep | kept |  |
| D0312 | `crates/app/src/messages.rs`:42 | keep | kept |  |
| D0313 | `crates/app/src/messages.rs`:48 | keep | kept |  |
| D0314 | `crates/app/src/messages.rs`:52 | keep | kept |  |
| D0315 | `crates/app/src/messages.rs`:69-71 | keep | kept |  |
| D0316 | `crates/app/src/messages.rs`:87 | keep | kept |  |
| D0317 | `crates/app/src/messages.rs`:94 | tautology | deleted | /// The editor line the chosen message points at, for Enter. |
| D0318 | `crates/app/src/open_tabs.rs`:1-3 | keep | kept |  |
| D0319 | `crates/app/src/open_tabs.rs`:11 | tautology | deleted | /// One tab as it is kept. |
| D0320 | `crates/app/src/open_tabs.rs`:15 | keep | kept |  |
| D0321 | `crates/app/src/open_tabs.rs`:19 | keep | kept |  |
| D0322 | `crates/app/src/open_tabs.rs`:24 | keep | kept |  |
| D0323 | `crates/app/src/open_tabs.rs`:30-33 | keep | kept |  |
| D0324 | `crates/app/src/open_tabs.rs`:46 | keep | kept |  |
| D0325 | `crates/app/src/open_tabs.rs`:53 | keep | kept |  |
| D0326 | `crates/app/src/palette.rs`:1-2 | keep | kept |  |
| D0327 | `crates/app/src/palette.rs`:6 | keep | kept |  |
| D0328 | `crates/app/src/palette.rs`:19 | tautology | deleted | /// The choice for a saved colour. |
| D0329 | `crates/app/src/palette.rs`:26 | keep | kept |  |
| D0330 | `crates/app/src/palette.rs`:35 | keep | kept |  |
| D0331 | `crates/app/src/query_tab.rs`:1-9 | keep | kept |  |
| D0332 | `crates/app/src/query_tab.rs`:31 | keep | kept |  |
| D0333 | `crates/app/src/query_tab.rs`:51 | keep | kept |  |
| D0334 | `crates/app/src/query_tab.rs`:55 | keep | kept |  |
| D0335 | `crates/app/src/query_tab.rs`:57 | keep | kept |  |
| D0336 | `crates/app/src/query_tab.rs`:59 | keep | kept |  |
| D0337 | `crates/app/src/query_tab.rs`:63 | keep | kept |  |
| D0338 | `crates/app/src/query_tab.rs`:67 | stale | deleted; query_tab.rs Status::Unconnected: 'The tab has no connection' is wrong for a restored tab, which is Unconnected with a target (is_asleep in query_tab/file.rs; take_session says it connects when run). | /// The tab has no connection. |
| D0339 | `crates/app/src/query_tab.rs`:70 | keep | kept |  |
| D0340 | `crates/app/src/query_tab.rs`:73 | tautology | deleted | /// Switching to another database. |
| D0341 | `crates/app/src/query_tab.rs`:75 | keep | kept |  |
| D0342 | `crates/app/src/query_tab.rs`:77 | keep | kept |  |
| D0343 | `crates/app/src/query_tab.rs`:79 | keep | kept |  |
| D0344 | `crates/app/src/query_tab.rs`:83 | keep | kept |  |
| D0345 | `crates/app/src/query_tab.rs`:91 | keep | kept |  |
| D0346 | `crates/app/src/query_tab.rs`:93 | keep | kept |  |
| D0347 | `crates/app/src/query_tab.rs`:95 | keep | kept |  |
| D0348 | `crates/app/src/query_tab.rs`:97 | keep | kept |  |
| D0349 | `crates/app/src/query_tab.rs`:99 | keep | kept |  |
| D0350 | `crates/app/src/query_tab.rs`:101 | keep | kept |  |
| D0351 | `crates/app/src/query_tab.rs`:103 | keep | kept |  |
| D0352 | `crates/app/src/query_tab.rs`:105 | tautology | deleted | /// The editor's text. |
| D0353 | `crates/app/src/query_tab.rs`:109 | keep | kept |  |
| D0354 | `crates/app/src/query_tab.rs`:114 | keep | kept |  |
| D0355 | `crates/app/src/query_tab.rs`:124 | keep | kept |  |
| D0356 | `crates/app/src/query_tab.rs`:127 | keep | kept |  |
| D0357 | `crates/app/src/query_tab.rs`:129-130 | keep | kept |  |
| D0358 | `crates/app/src/query_tab.rs`:132-133 | keep | kept |  |
| D0359 | `crates/app/src/query_tab.rs`:135 | keep | kept |  |
| D0360 | `crates/app/src/query_tab.rs`:137 | tautology | deleted | /// True while the formatter works on the tab's text. |
| D0361 | `crates/app/src/query_tab.rs`:139 | keep | kept |  |
| D0362 | `crates/app/src/query_tab.rs`:141 | keep | kept |  |
| D0363 | `crates/app/src/query_tab.rs`:143 | keep | kept |  |
| D0364 | `crates/app/src/query_tab.rs`:145 | keep | kept |  |
| D0365 | `crates/app/src/query_tab.rs`:147-148 | keep | kept |  |
| D0366 | `crates/app/src/query_tab.rs`:152 | keep | kept |  |
| D0367 | `crates/app/src/query_tab.rs`:154 | keep | kept |  |
| D0368 | `crates/app/src/query_tab.rs`:156 | keep | kept |  |
| D0369 | `crates/app/src/query_tab.rs`:158 | keep | kept |  |
| D0370 | `crates/app/src/query_tab.rs`:162 | keep | kept |  |
| D0371 | `crates/app/src/query_tab.rs`:165 | keep | kept |  |
| D0372 | `crates/app/src/query_tab.rs`:169 | keep | kept |  |
| D0373 | `crates/app/src/query_tab.rs`:182 | keep | kept |  |
| D0374 | `crates/app/src/query_tab.rs`:238-239 | keep | kept |  |
| D0375 | `crates/app/src/query_tab.rs`:253-256 | keep | kept |  |
| D0376 | `crates/app/src/query_tab.rs`:347-348 | keep | kept |  |
| D0377 | `crates/app/src/query_tab.rs`:375 | keep | kept |  |
| D0378 | `crates/app/src/query_tab.rs`:389 | keep | kept |  |
| D0379 | `crates/app/src/query_tab.rs`:395 | keep | kept |  |
| D0380 | `crates/app/src/query_tab.rs`:402 | keep | kept |  |
| D0381 | `crates/app/src/query_tab.rs`:409 | keep | kept |  |
| D0382 | `crates/app/src/query_tab.rs`:436 | keep | kept |  |
| D0383 | `crates/app/src/query_tab.rs`:489-490 | keep | kept |  |
| D0384 | `crates/app/src/query_tab.rs`:515 | keep | kept |  |
| D0385 | `crates/app/src/query_tab.rs`:524-525 | keep | kept |  |
| D0386 | `crates/app/src/query_tab.rs`:537-538 | keep | kept |  |
| D0387 | `crates/app/src/query_tab.rs`:550-551 | keep | kept |  |
| D0388 | `crates/app/src/query_tab.rs`:588-589 | keep | kept |  |
| D0389 | `crates/app/src/query_tab.rs`:602-603 | keep | kept |  |
| D0390 | `crates/app/src/query_tab.rs`:620-622 | keep | kept |  |
| D0391 | `crates/app/src/query_tab.rs`:660-661 | keep | kept |  |
| D0392 | `crates/app/src/query_tab.rs`:844 | tautology | deleted | /// The engine of the tab's connection. |
| D0393 | `crates/app/src/query_tab.rs`:849 | keep | kept |  |
| D0394 | `crates/app/src/query_tab.rs`:854-855 | keep | kept |  |
| D0395 | `crates/app/src/query_tab.rs`:868 | tautology | deleted | /// True while a run is under way, so Stop can cancel it. |
| D0396 | `crates/app/src/query_tab.rs`:873 | keep | kept |  |
| D0397 | `crates/app/src/query_tab.rs`:886 | keep | kept |  |
| D0398 | `crates/app/src/query_tab.rs`:918 | keep | kept |  |
| D0399 | `crates/app/src/query_tab.rs`:947 | keep | kept |  |
| D0400 | `crates/app/src/query_tab.rs`:955 | keep | kept |  |
| D0401 | `crates/app/src/query_tab.rs`:960 | tautology | deleted | /// Gives the editor keyboard focus. |
| D0402 | `crates/app/src/query_tab/dialogs.rs`:1-2 | keep | kept |  |
| D0403 | `crates/app/src/query_tab/dialogs.rs`:22 | tautology | deleted | /// The open dialog, kept for the UI script's state lines. |
| D0404 | `crates/app/src/query_tab/dialogs.rs`:26-27 | keep | kept |  |
| D0405 | `crates/app/src/query_tab/dialogs.rs`:36 | tautology | deleted | /// One flagged statement as the dialog lists it. |
| D0406 | `crates/app/src/query_tab/dialogs.rs`:39 | keep | kept |  |
| D0407 | `crates/app/src/query_tab/dialogs.rs`:42 | keep | kept |  |
| D0408 | `crates/app/src/query_tab/dialogs.rs`:46-47 | keep | kept |  |
| D0409 | `crates/app/src/query_tab/dialogs.rs`:51 | tautology | deleted | /// The tab is asking the server. |
| D0410 | `crates/app/src/query_tab/dialogs.rs`:53 | keep | kept |  |
| D0411 | `crates/app/src/query_tab/dialogs.rs`:55 | keep | kept |  |
| D0412 | `crates/app/src/query_tab/dialogs.rs`:76 | keep | kept |  |
| D0413 | `crates/app/src/query_tab/dialogs.rs`:99 | keep | kept |  |
| D0414 | `crates/app/src/query_tab/dialogs.rs`:109-112 | keep | kept; trimmed, rule in ADR 0002 | PostgreSQL names are case-sensitive, so `orders` must pick `orders` even when `Orders` comes first. |
| D0415 | `crates/app/src/query_tab/dialogs.rs`:132 | tautology | deleted | /// A closer that clears the tab's dialog and gives its editor focus. |
| D0416 | `crates/app/src/query_tab/dialogs.rs`:144 | keep | kept |  |
| D0417 | `crates/app/src/query_tab/dialogs.rs`:164-167 | keep | kept |  |
| D0418 | `crates/app/src/query_tab/dialogs.rs`:248-251 | keep | kept |  |
| D0419 | `crates/app/src/query_tab/dialogs.rs`:298-299 | keep | kept |  |
| D0420 | `crates/app/src/query_tab/file.rs`:1-3 | keep | kept |  |
| D0421 | `crates/app/src/query_tab/file.rs`:17 | tautology | deleted | /// The name the save prompt suggests for a tab with no file. |
| D0422 | `crates/app/src/query_tab/file.rs`:20 | tautology | deleted | /// The `.sql` file a tab is tied to. |
| D0423 | `crates/app/src/query_tab/file.rs`:24-25 | keep | kept |  |
| D0424 | `crates/app/src/query_tab/file.rs`:30 | keep | kept |  |
| D0425 | `crates/app/src/query_tab/file.rs`:41 | keep | kept |  |
| D0426 | `crates/app/src/query_tab/file.rs`:43-44 | keep | kept |  |
| D0427 | `crates/app/src/query_tab/file.rs`:46 | keep | kept |  |
| D0428 | `crates/app/src/query_tab/file.rs`:53-54 | keep | kept |  |
| D0429 | `crates/app/src/query_tab/file.rs`:71 | keep | kept |  |
| D0430 | `crates/app/src/query_tab/file.rs`:86 | tautology | deleted | /// The file the tab is tied to, if any. |
| D0431 | `crates/app/src/query_tab/file.rs`:91 | keep | kept |  |
| D0432 | `crates/app/src/query_tab/file.rs`:98 | keep | kept |  |
| D0433 | `crates/app/src/query_tab/file.rs`:109 | keep | kept |  |
| D0434 | `crates/app/src/query_tab/file.rs`:129-130 | keep | kept |  |
| D0435 | `crates/app/src/query_tab/file.rs`:153 | decision | deleted; rule in ADR 0002 | /// Writes the text to `path`; a `.sql` file is small, so on the UI thread. |
| D0436 | `crates/app/src/query_tab/file.rs`:174 | keep | kept |  |
| D0437 | `crates/app/src/query_tab/file.rs`:179-180 | keep | kept |  |
| D0438 | `crates/app/src/query_tab/file.rs`:192-193 | keep | kept |  |
| D0439 | `crates/app/src/query_tab/file.rs`:198-199 | keep | kept |  |
| D0440 | `crates/app/src/query_tab/file.rs`:212-213 | keep | kept |  |
| D0441 | `crates/app/src/query_tab/file.rs`:233 | tautology | deleted | /// Notes what `event` says about the run's outcome. |
| D0442 | `crates/app/src/query_tab/file.rs`:246-247 | keep | kept |  |
| D0443 | `crates/app/src/query_tab/file.rs`:256 | keep | kept |  |
| D0444 | `crates/app/src/replace_file.rs`:1-3 | keep | kept |  |
| D0445 | `crates/app/src/replace_file.rs`:8-9 | keep | kept |  |
| D0446 | `crates/app/src/replace_file.rs`:19-20 | keep | kept |  |
| D0447 | `crates/app/src/results.rs`:1-13 | keep | kept |  |
| D0448 | `crates/app/src/results.rs`:39-40 | keep | kept |  |
| D0449 | `crates/app/src/results.rs`:44 | keep | kept |  |
| D0450 | `crates/app/src/results.rs`:49 | keep | kept |  |
| D0451 | `crates/app/src/results.rs`:54 | keep | kept |  |
| D0452 | `crates/app/src/results.rs`:56 | keep | kept |  |
| D0453 | `crates/app/src/results.rs`:59-60 | keep | kept |  |
| D0454 | `crates/app/src/results.rs`:63 | keep | kept |  |
| D0455 | `crates/app/src/results.rs`:67 | keep | kept |  |
| D0456 | `crates/app/src/results.rs`:74 | keep | kept |  |
| D0457 | `crates/app/src/results.rs`:79 | keep | kept |  |
| D0458 | `crates/app/src/results.rs`:86 | keep | kept |  |
| D0459 | `crates/app/src/results.rs`:88 | keep | kept |  |
| D0460 | `crates/app/src/results.rs`:90 | keep | kept |  |
| D0461 | `crates/app/src/results.rs`:92 | keep | kept |  |
| D0462 | `crates/app/src/results.rs`:94 | keep | kept |  |
| D0463 | `crates/app/src/results.rs`:96 | keep | kept |  |
| D0464 | `crates/app/src/results.rs`:98 | keep | kept |  |
| D0465 | `crates/app/src/results.rs`:100-101 | keep | kept |  |
| D0466 | `crates/app/src/results.rs`:103-104 | keep | kept |  |
| D0467 | `crates/app/src/results.rs`:106 | tautology | deleted | /// The stacked grids' scroll position. |
| D0468 | `crates/app/src/results.rs`:137-138 | keep | kept |  |
| D0469 | `crates/app/src/results.rs`:152-153 | keep | kept; trimmed, repeated the code | Adds a grid for a result set that has just started. |
| D0470 | `crates/app/src/results.rs`:195-196 | keep | kept |  |
| D0471 | `crates/app/src/results.rs`:203 | tautology | deleted | /// The grids and plans, together. |
| D0472 | `crates/app/src/results.rs`:208 | keep | kept |  |
| D0473 | `crates/app/src/results.rs`:213-214 | keep | kept |  |
| D0474 | `crates/app/src/results.rs`:233 | tautology | deleted | /// The focused section's plan, when it is one. |
| D0475 | `crates/app/src/results.rs`:238 | keep | kept |  |
| D0476 | `crates/app/src/results.rs`:246 | keep | kept |  |
| D0477 | `crates/app/src/results.rs`:252-254 | keep | kept |  |
| D0478 | `crates/app/src/results.rs`:276 | keep | kept |  |
| D0479 | `crates/app/src/results.rs`:281 | keep | kept |  |
| D0480 | `crates/app/src/results.rs`:319 | tautology | deleted | /// The plans, in order. |
| D0481 | `crates/app/src/results.rs`:328-329 | keep | kept |  |
| D0482 | `crates/app/src/results.rs`:352 | keep | kept |  |
| D0483 | `crates/app/src/results.rs`:357-358 | keep | kept |  |
| D0484 | `crates/app/src/results.rs`:370 | keep | kept |  |
| D0485 | `crates/app/src/results.rs`:389 | keep | kept |  |
| D0486 | `crates/app/src/results.rs`:439 | keep | kept |  |
| D0487 | `crates/app/src/results.rs`:483 | keep | kept |  |
| D0488 | `crates/app/src/results.rs`:503 | tautology | deleted | /// Moves the focused plan's selected operator. |
| D0489 | `crates/app/src/results.rs`:513 | keep | kept |  |
| D0490 | `crates/app/src/results.rs`:548-550 | keep | kept |  |
| D0491 | `crates/app/src/results.rs`:601 | keep | kept |  |
| D0492 | `crates/app/src/results.rs`:631-632 | keep | kept |  |
| D0493 | `crates/app/src/results.rs`:672 | keep | kept |  |
| D0494 | `crates/app/src/results/grid.rs`:1-14 | keep | kept |  |
| D0495 | `crates/app/src/results/grid.rs`:28 | keep | kept |  |
| D0496 | `crates/app/src/results/grid.rs`:30 | keep | kept |  |
| D0497 | `crates/app/src/results/grid.rs`:32 | keep | kept |  |
| D0498 | `crates/app/src/results/grid.rs`:35 | keep | kept |  |
| D0499 | `crates/app/src/results/grid.rs`:42 | keep | kept |  |
| D0500 | `crates/app/src/results/grid.rs`:55 | tautology | deleted | /// The table's view of one result set. |
| D0501 | `crates/app/src/results/grid.rs`:59 | keep | kept |  |
| D0502 | `crates/app/src/results/grid.rs`:61 | keep | kept |  |
| D0503 | `crates/app/src/results/grid.rs`:63-64 | keep | kept |  |
| D0504 | `crates/app/src/results/grid.rs`:66-67 | decision | deleted; rule in ADR 0002 | /// The table's selection, kept here because cells draw inside the table's update, where /// the table's own selection can't be read. |
| D0505 | `crates/app/src/results/grid.rs`:69-70 | keep | kept |  |
| D0506 | `crates/app/src/results/grid.rs`:72 | keep | kept |  |
| D0507 | `crates/app/src/results/grid.rs`:94-95 | keep | kept |  |
| D0508 | `crates/app/src/results/grid.rs`:100-101 | keep | kept |  |
| D0509 | `crates/app/src/results/grid.rs`:106 | tautology | deleted | /// Why the grid couldn't read its rows, if it couldn't. |
| D0510 | `crates/app/src/results/grid.rs`:111-112 | keep | kept |  |
| D0511 | `crates/app/src/results/grid.rs`:117 | keep | kept |  |
| D0512 | `crates/app/src/results/grid.rs`:122 | keep | kept |  |
| D0513 | `crates/app/src/results/grid.rs`:128 | keep | kept |  |
| D0514 | `crates/app/src/results/grid.rs`:152-154 | keep | kept |  |
| D0515 | `crates/app/src/results/grid.rs`:172-173 | keep | kept |  |
| D0516 | `crates/app/src/results/grid.rs`:208 | keep | kept |  |
| D0517 | `crates/app/src/results/grid.rs`:213 | stale | deleted; Grid::set_anchor in crates/app/src/results/grid.rs: only Results::select_all (Ctrl+A) calls it; Shift+Space goes through Results::select_line, which calls set_selected_row, so 'and Shift+Space' is wrong. | /// Keeps `anchor` as the block's fixed corner, for Ctrl+A and Shift+Space. |
| D0518 | `crates/app/src/results/grid.rs`:219 | keep | kept |  |
| D0519 | `crates/app/src/results/grid.rs`:224 | keep | kept |  |
| D0520 | `crates/app/src/results/grid.rs`:259 | keep | kept |  |
| D0521 | `crates/app/src/results/grid.rs`:276 | keep | kept |  |
| D0522 | `crates/app/src/results/plan.rs`:1-11 | keep | kept |  |
| D0523 | `crates/app/src/results/plan.rs`:29 | keep | kept |  |
| D0524 | `crates/app/src/results/plan.rs`:32 | tautology | deleted | /// How far each level of the tree is indented. |
| D0525 | `crates/app/src/results/plan.rs`:35 | keep | kept |  |
| D0526 | `crates/app/src/results/plan.rs`:37 | keep | kept |  |
| D0527 | `crates/app/src/results/plan.rs`:39 | keep | kept |  |
| D0528 | `crates/app/src/results/plan.rs`:41 | keep | kept |  |
| D0529 | `crates/app/src/results/plan.rs`:43 | keep | kept |  |
| D0530 | `crates/app/src/results/plan.rs`:45 | keep | kept |  |
| D0531 | `crates/app/src/results/plan.rs`:47 | keep | kept |  |
| D0532 | `crates/app/src/results/plan.rs`:50 | keep | kept |  |
| D0533 | `crates/app/src/results/plan.rs`:52 | keep | kept |  |
| D0534 | `crates/app/src/results/plan.rs`:54 | keep | kept |  |
| D0535 | `crates/app/src/results/plan.rs`:56 | keep | kept |  |
| D0536 | `crates/app/src/results/plan.rs`:58 | keep | kept |  |
| D0537 | `crates/app/src/results/plan.rs`:63 | keep | kept |  |
| D0538 | `crates/app/src/results/plan.rs`:66 | keep | kept |  |
| D0539 | `crates/app/src/results/plan.rs`:70 | keep | kept |  |
| D0540 | `crates/app/src/results/plan.rs`:73 | keep | kept |  |
| D0541 | `crates/app/src/results/plan.rs`:77 | keep | kept |  |
| D0542 | `crates/app/src/results/plan.rs`:79 | keep | kept |  |
| D0543 | `crates/app/src/results/plan.rs`:81 | keep | kept |  |
| D0544 | `crates/app/src/results/plan.rs`:86 | keep | kept |  |
| D0545 | `crates/app/src/results/plan.rs`:89 | keep | kept |  |
| D0546 | `crates/app/src/results/plan.rs`:94 | keep | kept |  |
| D0547 | `crates/app/src/results/plan.rs`:97-98 | keep | kept |  |
| D0548 | `crates/app/src/results/plan.rs`:100 | keep | kept |  |
| D0549 | `crates/app/src/results/plan.rs`:102 | keep | kept |  |
| D0550 | `crates/app/src/results/plan.rs`:104 | tautology | deleted | /// True for the statement's costliest operator. |
| D0551 | `crates/app/src/results/plan.rs`:110 | tautology | deleted | /// Where a key moves the selection. |
| D0552 | `crates/app/src/results/plan.rs`:117 | keep | kept |  |
| D0553 | `crates/app/src/results/plan.rs`:119 | keep | kept |  |
| D0554 | `crates/app/src/results/plan.rs`:124-125 | keep | kept |  |
| D0555 | `crates/app/src/results/plan.rs`:165 | keep | kept |  |
| D0556 | `crates/app/src/results/plan.rs`:170 | tautology | deleted | /// The operator `row` stands for. |
| D0557 | `crates/app/src/results/plan.rs`:175 | tautology | deleted | /// Selects operator `row`, as a click does. |
| D0558 | `crates/app/src/results/plan.rs`:180 | keep | kept |  |
| D0559 | `crates/app/src/results/plan.rs`:198-199 | keep | kept |  |
| D0560 | `crates/app/src/results/plan.rs`:205 | keep | kept |  |
| D0561 | `crates/app/src/results/plan.rs`:240-241 | keep | kept |  |
| D0562 | `crates/app/src/results/plan.rs`:282-284 | keep | kept |  |
| D0563 | `crates/app/src/results/plan.rs`:408 | keep | kept |  |
| D0564 | `crates/app/src/results/plan.rs`:421 | tautology | deleted | /// The operator at `path` below `root`. |
| D0565 | `crates/app/src/results/plan.rs`:426 | keep | kept |  |
| D0566 | `crates/app/src/results/plan.rs`:463 | keep | kept |  |
| D0567 | `crates/app/src/results/plan.rs`:478 | keep | kept |  |
| D0568 | `crates/app/src/results/plan/graph.rs`:1-7 | keep | kept |  |
| D0569 | `crates/app/src/results/plan/graph.rs`:18 | tautology | deleted | /// One operator box's width and height. |
| D0570 | `crates/app/src/results/plan/graph.rs`:21 | keep | kept |  |
| D0571 | `crates/app/src/results/plan/graph.rs`:24 | tautology | deleted | /// The empty margin around the graph. |
| D0572 | `crates/app/src/results/plan/graph.rs`:26 | keep | kept |  |
| D0573 | `crates/app/src/results/plan/graph.rs`:30 | keep | kept |  |
| D0574 | `crates/app/src/results/plan/graph.rs`:33 | tautology | deleted | /// Each row's parent row; `None` for the root. |
| D0575 | `crates/app/src/results/plan/graph.rs`:40 | keep | kept |  |
| D0576 | `crates/app/src/results/plan/graph.rs`:71 | tautology | deleted | /// Row `ix`'s parent row, `None` for the root. |
| D0577 | `crates/app/src/results/plan/graph.rs`:76 | keep | kept |  |
| D0578 | `crates/app/src/results/plan/graph.rs`:82 | tautology | deleted | /// The whole graph's width and height. |
| D0579 | `crates/app/src/results/plan/graph.rs`:91-92 | keep | kept |  |
| D0580 | `crates/app/src/results/plan/graph.rs`:97 | keep | kept |  |
| D0581 | `crates/app/src/results/plan/graph.rs`:118-121 | decision | deleted; rule in ADR 0002 | /// An empty element laid over the graph's scroll area, the same size, drawn just before /// it. If `reveal` asked, it scrolls the selected box into view by the least amount while /// the frame is laid out: the area's size is known only then, and gpui's own /// `scroll_to_item` uses the last frame's size, which a graph just shown doesn't have. |
| D0582 | `crates/app/src/results/plan/graph.rs`:149-150 | keep | kept |  |
| D0583 | `crates/app/src/results/plan/graph.rs`:164-165 | keep | kept |  |
| D0584 | `crates/app/src/results/plan/icons.rs`:1-4 | protected | kept (doctest or code example) |  |
| D0585 | `crates/app/src/results/plan/icons.rs`:12 | keep | kept |  |
| D0586 | `crates/app/src/results/plan/icons.rs`:453 | tautology | deleted | /// The icon for an operator nothing else matches. |
| D0587 | `crates/app/src/results/plan/icons.rs`:456-457 | keep | kept; ticket DAT-88 (#72) |  |
| D0588 | `crates/app/src/results/plan/icons.rs`:498 | decision | deleted; rule in ADR 0002 | /// The decoded icons, made once: an image's ID is a hash of its bytes. |
| D0589 | `crates/app/src/results/plan/icons.rs`:509 | keep | kept |  |
| D0590 | `crates/app/src/results/plan/icons.rs`:514 | tautology | deleted | /// The icon's file name for `operator`. |
| D0591 | `crates/app/src/runtime.rs`:1-11 | keep | kept |  |
| D0592 | `crates/app/src/runtime.rs`:31 | keep | kept |  |
| D0593 | `crates/app/src/runtime.rs`:35-36 | keep | kept |  |
| D0594 | `crates/app/src/runtime.rs`:38 | keep | kept |  |
| D0595 | `crates/app/src/runtime.rs`:40-41 | keep | kept |  |
| D0596 | `crates/app/src/runtime.rs`:43-44 | keep | kept |  |
| D0597 | `crates/app/src/runtime.rs`:46 | keep | kept |  |
| D0598 | `crates/app/src/runtime.rs`:48-49 | keep | kept |  |
| D0599 | `crates/app/src/runtime.rs`:51-53 | keep | kept |  |
| D0600 | `crates/app/src/runtime.rs`:60 | tautology | deleted | /// What a run asks of the server. |
| D0601 | `crates/app/src/runtime.rs`:63 | tautology | deleted | /// Runs the batch for its results. |
| D0602 | `crates/app/src/runtime.rs`:65-66 | keep | kept |  |
| D0603 | `crates/app/src/runtime.rs`:68-70 | keep | kept |  |
| D0604 | `crates/app/src/runtime.rs`:78-79 | keep | kept |  |
| D0605 | `crates/app/src/runtime.rs`:82 | keep | kept |  |
| D0606 | `crates/app/src/runtime.rs`:84 | keep | kept |  |
| D0607 | `crates/app/src/runtime.rs`:86 | tautology | deleted | /// A table's indexes. |
| D0608 | `crates/app/src/runtime.rs`:88 | tautology | deleted | /// An object's script in `form`, for a new query tab. |
| D0609 | `crates/app/src/runtime.rs`:90-92 | keep | kept |  |
| D0610 | `crates/app/src/runtime.rs`:101 | keep | kept |  |
| D0611 | `crates/app/src/runtime.rs`:110 | tautology | deleted | /// The object kinds the explorer lists under a database. |
| D0612 | `crates/app/src/runtime.rs`:119-120 | keep | kept |  |
| D0613 | `crates/app/src/runtime.rs`:131 | tautology | deleted | /// Runs one explorer call on `session`. |
| D0614 | `crates/app/src/runtime.rs`:172 | keep | kept |  |
| D0615 | `crates/app/src/runtime.rs`:219 | keep | kept |  |
| D0616 | `crates/app/src/runtime.rs`:223 | decision | deleted; rule in ADR 0002 | /// Two worker threads: connecting and streaming results are I/O-bound. |
| D0617 | `crates/app/src/runtime.rs`:233 | keep | kept |  |
| D0618 | `crates/app/src/runtime.rs`:254 | keep | kept |  |
| D0619 | `crates/app/src/runtime.rs`:259-261 | keep | kept |  |
| D0620 | `crates/app/src/runtime.rs`:346-347 | keep | kept |  |
| D0621 | `crates/app/src/runtime.rs`:364-370 | keep | kept |  |
| D0622 | `crates/app/src/runtime.rs`:392 | keep | kept |  |
| D0623 | `crates/app/src/runtime.rs`:409 | tautology | deleted | /// Makes one explorer catalog call on `session`, with the session back. |
| D0624 | `crates/app/src/runtime.rs`:421-422 | keep | kept |  |
| D0625 | `crates/app/src/runtime.rs`:446 | keep | kept |  |
| D0626 | `crates/app/src/runtime.rs`:450-451 | keep | kept |  |
| D0627 | `crates/app/src/runtime.rs`:456-457 | keep | kept |  |
| D0628 | `crates/app/src/runtime.rs`:470-471 | keep | kept |  |
| D0629 | `crates/app/src/runtime.rs`:482 | tautology | deleted | /// Completes the last result set and hands every store over. |
| D0630 | `crates/app/src/runtime.rs`:495-496 | decision | deleted; rule in ADR 0002 | /// Spill reads and writes block on the disk; this lets the runtime move its other tasks /// to another worker meanwhile. |
| D0631 | `crates/app/src/runtime.rs`:501 | keep | kept |  |
| D0632 | `crates/app/src/sql_file.rs`:1-3 | keep | kept |  |
| D0633 | `crates/app/src/sql_file.rs`:9 | tautology | deleted | /// How a file's text is stored. |
| D0634 | `crates/app/src/sql_file.rs`:15 | keep | kept |  |
| D0635 | `crates/app/src/sql_file.rs`:17 | keep | kept |  |
| D0636 | `crates/app/src/sql_file.rs`:19 | keep | kept |  |
| D0637 | `crates/app/src/sql_file.rs`:23-24 | keep | kept |  |
| D0638 | `crates/app/src/sql_file.rs`:30 | keep | kept |  |
| D0639 | `crates/app/src/ui_script.rs`:1-39 | protected | kept (doctest or code example) |  |
| D0640 | `crates/app/src/ui_script.rs`:53 | keep | kept |  |
| D0641 | `crates/app/src/ui_script.rs`:65 | keep | kept |  |
| D0642 | `crates/app/src/ui_script.rs`:67 | keep | kept |  |
| D0643 | `crates/app/src/ui_script.rs`:69 | keep | kept |  |
| D0644 | `crates/app/src/ui_script.rs`:71 | keep | kept |  |
| D0645 | `crates/app/src/ui_script.rs`:73 | keep | kept |  |
| D0646 | `crates/app/src/ui_script.rs`:75-76 | keep | kept |  |
| D0647 | `crates/app/src/ui_script.rs`:78 | keep | kept |  |
| D0648 | `crates/app/src/ui_script.rs`:80 | keep | kept |  |
| D0649 | `crates/app/src/ui_script.rs`:84 | tautology | deleted | /// A script read from disk, ready to play. |
| D0650 | `crates/app/src/ui_script.rs`:93-94 | keep | kept |  |
| D0651 | `crates/app/src/ui_script.rs`:112 | keep | kept |  |
| D0652 | `crates/app/src/ui_script.rs`:199-201 | keep | kept |  |
| D0653 | `crates/app/src/ui_script.rs`:220 | keep | kept |  |
| D0654 | `crates/app/src/ui_script.rs`:228 | keep | kept |  |
| D0655 | `crates/app/src/ui_script.rs`:244-246 | keep | kept; trimmed, rule in ADR 0002 | Two million-row saves and a million-row run take about 30 s on a loaded machine, so this leaves room for slower ones; the whole script still has the test harness's own deadline. |
| D0656 | `crates/app/src/ui_script.rs`:249-251 | keep | kept |  |
| D0657 | `crates/app/src/workbench.rs`:1-9 | keep | kept; trimmed, ticket DAT-84 (#68) | U1 built the frame: the panes, moving focus between them, and every key in the keymap. U2 put the saved connections in the explorer (`explorer.rs`); U3 the query tabs (`query_tab.rs`) and the messages strip (`messages.rs`); U7 the plans (`results/plan.rs`). Actions whose feature is not built yet say so in the messages strip. U10 kept the tabs, files and history (`workbench/files.rs`). |
| D0658 | `crates/app/src/workbench.rs`:44 | keep | kept |  |
| D0659 | `crates/app/src/workbench.rs`:47 | keep | kept |  |
| D0660 | `crates/app/src/workbench.rs`:80 | keep | kept |  |
| D0661 | `crates/app/src/workbench.rs`:83 | tautology | deleted | /// The pane holding keyboard focus, if any. |
| D0662 | `crates/app/src/workbench.rs`:85 | keep | kept |  |
| D0663 | `crates/app/src/workbench.rs`:88 | keep | kept |  |
| D0664 | `crates/app/src/workbench.rs`:90 | keep | kept |  |
| D0665 | `crates/app/src/workbench.rs`:92 | keep | kept |  |
| D0666 | `crates/app/src/workbench.rs`:95 | keep | kept |  |
| D0667 | `crates/app/src/workbench.rs`:97 | keep | kept |  |
| D0668 | `crates/app/src/workbench.rs`:100 | keep | kept |  |
| D0669 | `crates/app/src/workbench.rs`:102 | keep | kept |  |
| D0670 | `crates/app/src/workbench.rs`:104 | keep | kept |  |
| D0671 | `crates/app/src/workbench.rs`:106 | keep | kept |  |
| D0672 | `crates/app/src/workbench.rs`:108 | keep | kept |  |
| D0673 | `crates/app/src/workbench.rs`:111 | keep | kept |  |
| D0674 | `crates/app/src/workbench.rs`:115 | keep | kept |  |
| D0675 | `crates/app/src/workbench.rs`:119 | keep | kept |  |
| D0676 | `crates/app/src/workbench.rs`:122 | tautology | deleted | /// The number the next tab's title gets. |
| D0677 | `crates/app/src/workbench.rs`:127 | keep | kept |  |
| D0678 | `crates/app/src/workbench.rs`:130 | tautology | deleted | /// The inspector value's scroll position. |
| D0679 | `crates/app/src/workbench.rs`:133 | keep | kept |  |
| D0680 | `crates/app/src/workbench.rs`:135 | keep | kept |  |
| D0681 | `crates/app/src/workbench.rs`:137 | keep | kept |  |
| D0682 | `crates/app/src/workbench.rs`:140 | keep | kept |  |
| D0683 | `crates/app/src/workbench.rs`:142 | keep | kept |  |
| D0684 | `crates/app/src/workbench.rs`:144 | keep | kept |  |
| D0685 | `crates/app/src/workbench.rs`:146 | keep | kept |  |
| D0686 | `crates/app/src/workbench.rs`:151-154 | keep | kept |  |
| D0687 | `crates/app/src/workbench.rs`:219 | tautology | deleted | /// The title the next new tab gets. |
| D0688 | `crates/app/src/workbench.rs`:225 | keep | kept |  |
| D0689 | `crates/app/src/workbench.rs`:238 | keep | kept |  |
| D0690 | `crates/app/src/workbench.rs`:269 | keep | kept |  |
| D0691 | `crates/app/src/workbench.rs`:280-281 | keep | kept |  |
| D0692 | `crates/app/src/workbench.rs`:293 | keep | kept |  |
| D0693 | `crates/app/src/workbench.rs`:316 | keep | kept |  |
| D0694 | `crates/app/src/workbench.rs`:341-342 | keep | kept |  |
| D0695 | `crates/app/src/workbench.rs`:362 | excuse | deleted; ticket DAT-84 (#68) | /// Records an action whose feature a later ticket builds. |
| D0696 | `crates/app/src/workbench.rs`:368-369 | keep | kept |  |
| D0697 | `crates/app/src/workbench.rs`:421 | keep | kept |  |
| D0698 | `crates/app/src/workbench.rs`:428 | keep | kept |  |
| D0699 | `crates/app/src/workbench.rs`:461-462 | keep | kept |  |
| D0700 | `crates/app/src/workbench.rs`:500 | keep | kept |  |
| D0701 | `crates/app/src/workbench.rs`:533-534 | keep | kept |  |
| D0702 | `crates/app/src/workbench.rs`:556 | keep | kept |  |
| D0703 | `crates/app/src/workbench.rs`:577-579 | keep | kept; trimmed, ticket DAT-83 (#67) | Stop is the way to cancel from a real keyboard on Windows, where gpui doesn't pass Alt+Break through (keymap.rs). |
| D0704 | `crates/app/src/workbench.rs`:616-617 | keep | kept |  |
| D0705 | `crates/app/src/workbench.rs`:874-875 | keep | kept |  |
| D0706 | `crates/app/src/workbench/files.rs`:1-4 | keep | kept |  |
| D0707 | `crates/app/src/workbench/files.rs`:18 | keep | kept |  |
| D0708 | `crates/app/src/workbench/files.rs`:22-23 | keep | kept |  |
| D0709 | `crates/app/src/workbench/files.rs`:48-49 | keep | kept |  |
| D0710 | `crates/app/src/workbench/files.rs`:63 | tautology | deleted | /// What a tab asks of the workbench. |
| D0711 | `crates/app/src/workbench/files.rs`:92-93 | keep | kept |  |
| D0712 | `crates/app/src/workbench/files.rs`:114 | keep | kept |  |
| D0713 | `crates/app/src/workbench/files.rs`:133 | keep | kept |  |
| D0714 | `crates/app/src/workbench/files.rs`:148 | keep | kept |  |
| D0715 | `crates/app/src/workbench/files.rs`:162-163 | keep | kept |  |
| D0716 | `crates/app/src/workbench/files.rs`:197-199 | keep | kept |  |
| D0717 | `crates/app/src/workbench/files.rs`:220 | keep | kept |  |
| D0718 | `crates/app/src/workbench/files.rs`:227 | keep | kept |  |
| D0719 | `crates/app/src/workbench/files.rs`:257 | keep | kept |  |
| D0720 | `crates/app/tests/lab/mod.rs`:1 | keep | kept |  |
| D0721 | `crates/app/tests/lab/mod.rs`:9 | keep | kept |  |
| D0722 | `crates/app/tests/lab/mod.rs`:20-21 | keep | kept |  |
| D0723 | `crates/app/tests/million/mod.rs`:1 | keep | kept |  |
| D0724 | `crates/app/tests/million/mod.rs`:5-6 | keep | kept |  |
| D0725 | `crates/app/tests/passwords/mod.rs`:1 | keep | kept |  |
| D0726 | `crates/app/tests/passwords/mod.rs`:8-9 | keep | kept |  |
| D0727 | `crates/app/tests/support/mod.rs`:1-2 | keep | kept |  |
| D0728 | `crates/app/tests/support/mod.rs`:11-17 | keep | kept |  |
| D0729 | `crates/app/tests/support/mod.rs`:66-67 | keep | kept |  |
| D0730 | `crates/app/tests/support/mod.rs`:102-103 | keep | kept |  |
| D0731 | `crates/app/tests/support/mod.rs`:119 | tautology | deleted | /// The state recorded after the step called `step`. |
| D0732 | `crates/app/tests/ui_connections.rs`:1-7 | keep | kept |  |
| D0733 | `crates/app/tests/ui_connections.rs`:24 | keep | kept |  |
| D0734 | `crates/app/tests/ui_connections.rs`:27 | keep | kept |  |
| D0735 | `crates/app/tests/ui_connections.rs`:36 | keep | kept |  |
| D0736 | `crates/app/tests/ui_connections.rs`:89-90 | keep | kept |  |
| D0737 | `crates/app/tests/ui_connections.rs`:112 | keep | kept |  |
| D0738 | `crates/app/tests/ui_connections.rs`:125-127 | keep | kept |  |
| D0739 | `crates/app/tests/ui_connections.rs`:307 | tautology | deleted | /// Sets or clears the read-only flag on `path`. |
| D0740 | `crates/app/tests/ui_connections.rs`:395 | keep | kept |  |
| D0741 | `crates/app/tests/ui_explorer.rs`:1-4 | keep | kept |  |
| D0742 | `crates/app/tests/ui_explorer.rs`:19 | keep | kept |  |
| D0743 | `crates/app/tests/ui_explorer.rs`:22 | tautology | deleted | /// The selected explorer row. |
| D0744 | `crates/app/tests/ui_explorer.rs`:30-31 | keep | kept |  |
| D0745 | `crates/app/tests/ui_exports.rs`:1-4 | keep | kept |  |
| D0746 | `crates/app/tests/ui_exports.rs`:23 | keep | kept |  |
| D0747 | `crates/app/tests/ui_exports.rs`:27 | keep | kept |  |
| D0748 | `crates/app/tests/ui_exports.rs`:30 | keep | kept |  |
| D0749 | `crates/app/tests/ui_exports.rs`:32 | keep | kept |  |
| D0750 | `crates/app/tests/ui_exports.rs`:34 | tautology | deleted | /// Runs a SQL script file. |
| D0751 | `crates/app/tests/ui_exports.rs`:120-121 | keep | kept |  |
| D0752 | `crates/app/tests/ui_exports.rs`:124-125 | keep | kept |  |
| D0753 | `crates/app/tests/ui_files.rs`:1-3 | keep | kept |  |
| D0754 | `crates/app/tests/ui_files.rs`:18 | tautology | deleted | /// Plays `steps` in the app on `appdata`, then quits it. |
| D0755 | `crates/app/tests/ui_files.rs`:25 | keep | kept |  |
| D0756 | `crates/app/tests/ui_format.rs`:1-4 | keep | kept |  |
| D0757 | `crates/app/tests/ui_format.rs`:21 | keep | kept |  |
| D0758 | `crates/app/tests/ui_format.rs`:23-24 | keep | kept |  |
| D0759 | `crates/app/tests/ui_grid.rs`:1-4 | keep | kept |  |
| D0760 | `crates/app/tests/ui_grid.rs`:22-23 | keep | kept |  |
| D0761 | `crates/app/tests/ui_grid.rs`:26 | keep | kept |  |
| D0762 | `crates/app/tests/ui_grid.rs`:29 | keep | kept |  |
| D0763 | `crates/app/tests/ui_grid.rs`:38 | keep | kept |  |
| D0764 | `crates/app/tests/ui_grid.rs`:182-183 | keep | kept |  |
| D0765 | `crates/app/tests/ui_menu.rs`:1-4 | keep | kept |  |
| D0766 | `crates/app/tests/ui_menu.rs`:17 | keep | kept |  |
| D0767 | `crates/app/tests/ui_plans.rs`:1-5 | keep | kept |  |
| D0768 | `crates/app/tests/ui_plans.rs`:20 | keep | kept |  |
| D0769 | `crates/app/tests/ui_plans.rs`:26 | keep | kept |  |
| D0770 | `crates/app/tests/ui_plans.rs`:30 | stale | deleted; fn plan (crates/app/tests/ui_plans.rs) returns the state's single plan and asserts there is exactly one; the doc instead describes plans, operators and join operator names, which live in operators and assert_join. | /// The test's plans, operators and the operator names a join can show as. |
| D0771 | `crates/app/tests/ui_plans.rs`:41 | keep | kept |  |
| D0772 | `crates/app/tests/ui_plans.rs`:60-61 | keep | kept |  |
| D0773 | `crates/app/tests/ui_plans.rs`:235 | keep | kept |  |
| D0774 | `crates/app/tests/ui_query.rs`:1-9 | keep | kept |  |
| D0775 | `crates/app/tests/ui_query.rs`:27 | keep | kept |  |
| D0776 | `crates/app/tests/ui_query.rs`:30-31 | keep | kept |  |
| D0777 | `crates/app/tests/ui_query.rs`:33 | keep | kept |  |
| D0778 | `crates/app/tests/ui_query.rs`:35 | keep | kept |  |
| D0779 | `crates/app/tests/ui_query.rs`:39 | keep | kept |  |
| D0780 | `crates/app/tests/ui_query.rs`:53 | keep | kept |  |
| D0781 | `crates/app/tests/ui_query.rs`:76 | keep | kept |  |
| D0782 | `crates/app/tests/ui_query.rs`:81 | keep | kept |  |
| D0783 | `crates/app/tests/ui_query.rs`:259-261 | keep | kept |  |
| D0784 | `crates/app/tests/ui_search.rs`:1-4 | keep | kept |  |
| D0785 | `crates/app/tests/ui_search.rs`:19 | keep | kept |  |
| D0786 | `crates/app/tests/ui_search.rs`:22 | tautology | deleted | /// The selected explorer row. |
| D0787 | `crates/app/tests/ui_search.rs`:30 | tautology | deleted | /// The messages strip's lines. |
| D0788 | `crates/app/tests/ui_search.rs`:40-41 | keep | kept |  |
| D0789 | `crates/app/tests/ui_search.rs`:104 | keep | kept |  |
| D0790 | `crates/app/tests/ui_workbench.rs`:1-2 | keep | kept |  |
| D0791 | `crates/dbide-cli/src/main.rs`:20 | protected | kept (doctest or code example) |  |
| D0792 | `crates/dbide-cli/src/main.rs`:22 | protected | kept (doctest or code example) |  |
| D0793 | `crates/dbide-cli/src/main.rs`:24 | protected | kept (doctest or code example) |  |
| D0794 | `crates/dbide-cli/src/main.rs`:27 | protected | kept (doctest or code example) |  |
| D0795 | `crates/dbide-cli/src/main.rs`:31 | protected | kept (doctest or code example) |  |
| D0796 | `crates/dbide-cli/src/main.rs`:33 | protected | kept (doctest or code example) |  |
| D0797 | `crates/dbide-cli/src/main.rs`:36 | protected | kept (doctest or code example) |  |
| D0798 | `crates/dbide-cli/src/main.rs`:39 | protected | kept (doctest or code example) |  |
| D0799 | `crates/dbide-cli/src/main.rs`:42 | protected | kept (doctest or code example) |  |
| D0800 | `crates/engine/src/completion.rs`:1 | keep | kept |  |
| D0801 | `crates/engine/src/completion.rs`:13 | keep | kept |  |
| D0802 | `crates/engine/src/completion.rs`:16 | keep | kept |  |
| D0803 | `crates/engine/src/completion.rs`:18 | keep | kept |  |
| D0804 | `crates/engine/src/completion.rs`:22 | keep | kept |  |
| D0805 | `crates/engine/src/completion.rs`:25 | keep | kept |  |
| D0806 | `crates/engine/src/completion.rs`:27 | keep | kept |  |
| D0807 | `crates/engine/src/completion.rs`:29 | keep | kept |  |
| D0808 | `crates/engine/src/completion.rs`:31 | keep | kept |  |
| D0809 | `crates/engine/src/completion.rs`:35 | keep | kept |  |
| D0810 | `crates/engine/src/completion.rs`:38 | keep | kept |  |
| D0811 | `crates/engine/src/completion.rs`:40 | keep | kept |  |
| D0812 | `crates/engine/src/completion.rs`:42 | keep | kept |  |
| D0813 | `crates/engine/src/completion.rs`:44 | keep | kept |  |
| D0814 | `crates/engine/src/completion.rs`:48-50 | keep | kept |  |
| D0815 | `crates/engine/src/completion.rs`:128-129 | keep | kept |  |
| D0816 | `crates/engine/src/completion.rs`:144-146 | keep | kept |  |
| D0817 | `crates/engine/src/completion.rs`:165 | tautology | deleted | /// The tokenizer's SQL syntax rules for a connection's engine. |
| D0818 | `crates/engine/src/completion.rs`:174 | keep | kept |  |
| D0819 | `crates/engine/src/completion.rs`:176 | keep | kept |  |
| D0820 | `crates/engine/src/completion.rs`:178 | keep | kept |  |
| D0821 | `crates/engine/src/completion.rs`:180 | keep | kept |  |
| D0822 | `crates/engine/src/completion.rs`:182 | keep | kept |  |
| D0823 | `crates/engine/src/completion.rs`:187 | keep | kept |  |
| D0824 | `crates/engine/src/completion.rs`:195 | tautology | deleted | /// Opening delimiter for a quoted identifier. |
| D0825 | `crates/engine/src/completion.rs`:203 | keep | kept |  |
| D0826 | `crates/engine/src/completion.rs`:211 | tautology | deleted | /// Whether the token can name a source or alias at this position. |
| D0827 | `crates/engine/src/completion.rs`:217 | keep | kept |  |
| D0828 | `crates/engine/src/completion.rs`:229 | keep | kept |  |
| D0829 | `crates/engine/src/completion.rs`:239 | keep | kept |  |
| D0830 | `crates/engine/src/completion.rs`:315 | keep | kept |  |
| D0831 | `crates/engine/src/completion.rs`:317 | tautology | deleted | /// Catalog components and alias recovered from the source. |
| D0832 | `crates/engine/src/completion.rs`:319 | tautology | deleted | /// Token index immediately following the source. |
| D0833 | `crates/engine/src/completion.rs`:323 | keep | kept |  |
| D0834 | `crates/engine/src/completion.rs`:363 | keep | kept |  |
| D0835 | `crates/engine/src/completion/keywords.rs`:1 | keep | kept |  |
| D0836 | `crates/engine/src/completion/keywords.rs`:5 | keep | kept |  |
| D0837 | `crates/engine/src/completion/keywords.rs`:17-18 | keep | kept; converted from plain comment B139 in the first audit |  |
| D0838 | `crates/engine/src/completion/keywords.rs`:31 | keep | kept; converted from plain comment B140 in the first audit |  |
| D0839 | `crates/engine/src/completion/keywords.rs`:51 | keep | kept; converted from plain comment B141 in the first audit |  |
| D0840 | `crates/engine/src/connections.rs`:1 | keep | kept |  |
| D0841 | `crates/engine/src/connections.rs`:16 | tautology | deleted | /// Failures reading, validating, editing or saving a connections tree. |
| D0842 | `crates/engine/src/connections.rs`:19 | keep | kept |  |
| D0843 | `crates/engine/src/connections.rs`:22 | keep | kept |  |
| D0844 | `crates/engine/src/connections.rs`:25 | keep | kept |  |
| D0845 | `crates/engine/src/connections.rs`:28 | tautology | deleted | /// The requested connection or folder does not exist. |
| D0846 | `crates/engine/src/connections.rs`:31 | keep | kept |  |
| D0847 | `crates/engine/src/connections.rs`:36 | keep | kept |  |
| D0848 | `crates/engine/src/connections.rs`:40 | keep | kept |  |
| D0849 | `crates/engine/src/connections.rs`:42 | tautology | deleted | /// The Windows account running the application. |
| D0850 | `crates/engine/src/connections.rs`:44 | keep | kept |  |
| D0851 | `crates/engine/src/connections.rs`:48 | keep | kept |  |
| D0852 | `crates/engine/src/connections.rs`:52 | tautology | deleted | /// Require an encrypted connection. |
| D0853 | `crates/engine/src/connections.rs`:54 | excuse | kept (the code is what is wrong); ticket DAT-85 (#69) |  |
| D0854 | `crates/engine/src/connections.rs`:56 | keep | kept |  |
| D0855 | `crates/engine/src/connections.rs`:60 | keep | kept |  |
| D0856 | `crates/engine/src/connections.rs`:64 | keep | kept |  |
| D0857 | `crates/engine/src/connections.rs`:66 | keep | kept |  |
| D0858 | `crates/engine/src/connections.rs`:69 | keep | kept |  |
| D0859 | `crates/engine/src/connections.rs`:71 | keep | kept |  |
| D0860 | `crates/engine/src/connections.rs`:73 | keep | kept |  |
| D0861 | `crates/engine/src/connections.rs`:75 | keep | kept |  |
| D0862 | `crates/engine/src/connections.rs`:77 | keep | kept |  |
| D0863 | `crates/engine/src/connections.rs`:79 | keep | kept |  |
| D0864 | `crates/engine/src/connections.rs`:81 | keep | kept |  |
| D0865 | `crates/engine/src/connections.rs`:83 | stale | deleted; crates/engine/src/connections.rs Connection::tls is a three-way TlsMode (Mandatory, Optional, Off), not a yes/no 'whether to require TLS'; the trust half repeats the TlsMode doc. | /// Whether to require TLS; certificate trust is configured separately. |
| D0866 | `crates/engine/src/connections.rs`:85 | keep | kept |  |
| D0867 | `crates/engine/src/connections.rs`:87 | keep | kept |  |
| D0868 | `crates/engine/src/connections.rs`:89 | keep | kept |  |
| D0869 | `crates/engine/src/connections.rs`:91 | keep | kept |  |
| D0870 | `crates/engine/src/connections.rs`:93 | keep | kept |  |
| D0871 | `crates/engine/src/connections.rs`:98-99 | keep | kept |  |
| D0872 | `crates/engine/src/connections.rs`:137 | keep | kept |  |
| D0873 | `crates/engine/src/connections.rs`:141 | keep | kept |  |
| D0874 | `crates/engine/src/connections.rs`:143 | keep | kept |  |
| D0875 | `crates/engine/src/connections.rs`:145 | tautology | deleted | /// Password-free server details. |
| D0876 | `crates/engine/src/connections.rs`:149 | keep | kept |  |
| D0877 | `crates/engine/src/connections.rs`:153 | keep | kept |  |
| D0878 | `crates/engine/src/connections.rs`:155 | keep | kept |  |
| D0879 | `crates/engine/src/connections.rs`:157 | keep | kept |  |
| D0880 | `crates/engine/src/connections.rs`:159 | keep | kept |  |
| D0881 | `crates/engine/src/connections.rs`:161 | keep | kept |  |
| D0882 | `crates/engine/src/connections.rs`:165 | keep | kept |  |
| D0883 | `crates/engine/src/connections.rs`:168 | keep | kept |  |
| D0884 | `crates/engine/src/connections.rs`:170 | keep | kept |  |
| D0885 | `crates/engine/src/connections.rs`:174 | keep | kept |  |
| D0886 | `crates/engine/src/connections.rs`:202 | keep | kept |  |
| D0887 | `crates/engine/src/connections.rs`:214-215 | keep | kept |  |
| D0888 | `crates/engine/src/connections.rs`:232 | keep | kept |  |
| D0889 | `crates/engine/src/connections.rs`:237 | keep | kept |  |
| D0890 | `crates/engine/src/connections.rs`:242 | keep | kept |  |
| D0891 | `crates/engine/src/connections.rs`:262 | keep | kept |  |
| D0892 | `crates/engine/src/connections.rs`:279-280 | keep | kept |  |
| D0893 | `crates/engine/src/connections.rs`:301 | keep | kept |  |
| D0894 | `crates/engine/src/connections.rs`:318 | keep | kept |  |
| D0895 | `crates/engine/src/connections.rs`:335 | keep | kept |  |
| D0896 | `crates/engine/src/connections.rs`:362-363 | keep | kept |  |
| D0897 | `crates/engine/src/connections.rs`:391 | keep | kept; trimmed, repeated the code | Resolve both settings in one call. |
| D0898 | `crates/engine/src/connections.rs`:462 | keep | kept |  |
| D0899 | `crates/engine/src/connections/connection_string.rs`:1 | keep | kept |  |
| D0900 | `crates/engine/src/connections/connection_string.rs`:7 | keep | kept |  |
| D0901 | `crates/engine/src/connections/connection_string.rs`:12 | keep | kept |  |
| D0902 | `crates/engine/src/connections/connection_string.rs`:15 | keep | kept |  |
| D0903 | `crates/engine/src/connections/connection_string.rs`:17 | keep | kept |  |
| D0904 | `crates/engine/src/connections/connection_string.rs`:21-23 | keep | kept |  |
| D0905 | `crates/engine/src/connections/credentials.rs`:1 | keep | kept |  |
| D0906 | `crates/engine/src/connections/credentials.rs`:5 | keep | kept |  |
| D0907 | `crates/engine/src/connections/credentials.rs`:8 | keep | kept |  |
| D0908 | `crates/engine/src/connections/credentials.rs`:11 | keep | kept |  |
| D0909 | `crates/engine/src/connections/credentials.rs`:14 | excuse | deleted; ticket DAT-86 (#70) | /// Native credentials are not supported on this platform yet. |
| D0910 | `crates/engine/src/connections/credentials.rs`:17 | keep | kept |  |
| D0911 | `crates/engine/src/connections/credentials.rs`:28-30 | keep | kept; trimmed, rule in ADR 0004 | Credential Manager loses concurrent updates across threads and processes, so each native call holds one exclusive file lock shared by all services, for that call only. |
| D0912 | `crates/engine/src/connections/credentials.rs`:45 | keep | kept |  |
| D0913 | `crates/engine/src/connections/credentials.rs`:54 | keep | kept |  |
| D0914 | `crates/engine/src/connections/credentials.rs`:65-66 | keep | kept |  |
| D0915 | `crates/engine/src/connections/credentials.rs`:80 | keep | kept |  |
| D0916 | `crates/engine/src/connections/credentials.rs`:101 | keep | kept |  |
| D0917 | `crates/engine/src/connections/credentials.rs`:113 | keep | kept |  |
| D0918 | `crates/engine/src/connections/credentials.rs`:117 | keep | kept |  |
| D0919 | `crates/engine/src/connections/regsrvr.rs`:1 | keep | kept |  |
| D0920 | `crates/engine/src/connections/regsrvr.rs`:12 | keep | kept |  |
| D0921 | `crates/engine/src/connections/regsrvr.rs`:15 | tautology | deleted | /// The explicit import file could not be read. |
| D0922 | `crates/engine/src/connections/regsrvr.rs`:18 | keep | kept |  |
| D0923 | `crates/engine/src/connections/regsrvr.rs`:21 | tautology | deleted | /// A registered server has a malformed connection string. |
| D0924 | `crates/engine/src/connections/regsrvr.rs`:24 | keep | kept |  |
| D0925 | `crates/engine/src/connections/regsrvr.rs`:29-30 | keep | kept |  |
| D0926 | `crates/engine/src/connections/regsrvr.rs`:54-56 | keep | kept |  |
| D0927 | `crates/engine/src/danger.rs`:1 | keep | kept |  |
| D0928 | `crates/engine/src/danger.rs`:17 | tautology | deleted | /// The database product whose SQL syntax the batch uses. |
| D0929 | `crates/engine/src/danger.rs`:20 | tautology | deleted | /// Microsoft SQL Server, using T-SQL syntax. |
| D0930 | `crates/engine/src/danger.rs`:22 | tautology | deleted | /// PostgreSQL, including its quoted and dollar-quoted literals. |
| D0931 | `crates/engine/src/danger.rs`:24 | tautology | deleted | /// MySQL, including backtick-quoted identifiers. |
| D0932 | `crates/engine/src/danger.rs`:28 | keep | kept |  |
| D0933 | `crates/engine/src/danger.rs`:31 | keep | kept |  |
| D0934 | `crates/engine/src/danger.rs`:33 | keep | kept |  |
| D0935 | `crates/engine/src/danger.rs`:35 | keep | kept |  |
| D0936 | `crates/engine/src/danger.rs`:37 | tautology | deleted | /// A TRUNCATE of a table. |
| D0937 | `crates/engine/src/danger.rs`:39 | keep | kept |  |
| D0938 | `crates/engine/src/danger.rs`:41 | keep | kept |  |
| D0939 | `crates/engine/src/danger.rs`:43 | tautology | deleted | /// A RESTORE DATABASE operation. |
| D0940 | `crates/engine/src/danger.rs`:45 | keep | kept |  |
| D0941 | `crates/engine/src/danger.rs`:47 | keep | kept |  |
| D0942 | `crates/engine/src/danger.rs`:49 | tautology | deleted | /// A SHUTDOWN of the server. |
| D0943 | `crates/engine/src/danger.rs`:53 | keep | kept |  |
| D0944 | `crates/engine/src/danger.rs`:56 | tautology | deleted | /// The operation requiring confirmation. |
| D0945 | `crates/engine/src/danger.rs`:58 | keep | kept |  |
| D0946 | `crates/engine/src/danger.rs`:60 | keep | kept |  |
| D0947 | `crates/engine/src/danger.rs`:64 | keep | kept |  |
| D0948 | `crates/engine/src/danger.rs`:67 | keep | kept |  |
| D0949 | `crates/engine/src/danger.rs`:69 | keep | kept |  |
| D0950 | `crates/engine/src/danger.rs`:73-76 | keep | kept |  |
| D0951 | `crates/engine/src/danger/estimates.rs`:1 | keep | kept |  |
| D0952 | `crates/engine/src/danger/estimates.rs`:18-20 | keep | kept |  |
| D0953 | `crates/engine/src/danger/estimates.rs`:35-39 | keep | kept; trimmed, repeated the code | The callback is `Send` so the future can run on a multi-threaded runtime. |
| D0954 | `crates/engine/src/danger/fallback.rs`:1 | keep | kept |  |
| D0955 | `crates/engine/src/danger/fallback.rs`:9 | keep | kept |  |
| D0956 | `crates/engine/src/danger/literals.rs`:1 | keep | kept |  |
| D0957 | `crates/engine/src/danger/literals.rs`:5 | keep | kept |  |
| D0958 | `crates/engine/src/export.rs`:1-5 | keep | kept |  |
| D0959 | `crates/engine/src/export.rs`:24 | keep | kept |  |
| D0960 | `crates/engine/src/export.rs`:27 | keep | kept |  |
| D0961 | `crates/engine/src/export.rs`:30 | keep | kept |  |
| D0962 | `crates/engine/src/export.rs`:32 | tautology | deleted | /// Whether to prefix UTF-8 output with a byte-order mark. |
| D0963 | `crates/engine/src/export.rs`:35-37 | keep | kept |  |
| D0964 | `crates/engine/src/export.rs`:39 | keep | kept |  |
| D0965 | `crates/engine/src/export.rs`:41 | keep | kept |  |
| D0966 | `crates/engine/src/export.rs`:43-45 | keep | kept |  |
| D0967 | `crates/engine/src/export.rs`:56 | keep | kept |  |
| D0968 | `crates/engine/src/export.rs`:59 | keep | kept |  |
| D0969 | `crates/engine/src/export.rs`:62 | tautology | deleted | /// The result store was unavailable. |
| D0970 | `crates/engine/src/export.rs`:65 | stale | deleted; export.rs Error::Clipboard wraps clipboard::Error, which also has a Spill read-failure variant, so 'exceeded a caller's bound' does not cover every case. | /// Clipboard output exceeded a caller's bound. |
| D0971 | `crates/engine/src/export.rs`:68 | tautology | deleted | /// CSV encoding failed. |
| D0972 | `crates/engine/src/export.rs`:71 | tautology | deleted | /// Workbook encoding failed. |
| D0973 | `crates/engine/src/export.rs`:74 | keep | kept |  |
| D0974 | `crates/engine/src/export.rs`:77 | keep | kept |  |
| D0975 | `crates/engine/src/export.rs`:80 | keep | kept |  |
| D0976 | `crates/engine/src/export.rs`:82 | keep | kept |  |
| D0977 | `crates/engine/src/export.rs`:85 | keep | kept |  |
| D0978 | `crates/engine/src/export.rs`:90 | keep | kept |  |
| D0979 | `crates/engine/src/export.rs`:93 | keep | kept |  |
| D0980 | `crates/engine/src/export.rs`:95 | keep | kept |  |
| D0981 | `crates/engine/src/export.rs`:97 | keep | kept |  |
| D0982 | `crates/engine/src/export.rs`:101 | keep | kept |  |
| D0983 | `crates/engine/src/export.rs`:104 | keep | kept |  |
| D0984 | `crates/engine/src/export.rs`:108-110 | keep | kept |  |
| D0985 | `crates/engine/src/export.rs`:141-143 | keep | kept |  |
| D0986 | `crates/engine/src/export.rs`:158-162 | keep | kept |  |
| D0987 | `crates/engine/src/export.rs`:181-182 | keep | kept |  |
| D0988 | `crates/engine/src/export.rs`:199-210 | keep | kept; trimmed, repeated the code | A borrow lets callers share an `Arc<AtomicU64>` with a polling thread without transferring ownership. |
| D0989 | `crates/engine/src/export/clipboard.rs`:1 | keep | kept |  |
| D0990 | `crates/engine/src/export/clipboard.rs`:7 | keep | kept |  |
| D0991 | `crates/engine/src/export/clipboard.rs`:10 | keep | kept |  |
| D0992 | `crates/engine/src/export/clipboard.rs`:13 | tautology | deleted | /// Maximum data rows allowed. |
| D0993 | `crates/engine/src/export/clipboard.rs`:16 | keep | kept |  |
| D0994 | `crates/engine/src/export/clipboard.rs`:19 | tautology | deleted | /// Maximum encoded bytes allowed. |
| D0995 | `crates/engine/src/export/clipboard.rs`:22 | tautology | deleted | /// A spill read failed. |
| D0996 | `crates/engine/src/export/csv.rs`:1 | keep | kept |  |
| D0997 | `crates/engine/src/export/csv.rs`:8 | tautology | deleted | /// A CSV encoding or flush failure. |
| D0998 | `crates/engine/src/export/csv.rs`:11 | tautology | deleted | /// Writing a record failed. |
| D0999 | `crates/engine/src/export/csv.rs`:14 | keep | kept |  |
| D1000 | `crates/engine/src/export/insert.rs`:1 | keep | kept |  |
| D1001 | `crates/engine/src/export/insert.rs`:10 | tautology | deleted | /// A SQL export that could not be represented or written. |
| D1002 | `crates/engine/src/export/insert.rs`:13 | keep | kept |  |
| D1003 | `crates/engine/src/export/insert.rs`:16 | keep | kept |  |
| D1004 | `crates/engine/src/export/insert.rs`:19 | keep | kept |  |
| D1005 | `crates/engine/src/export/insert.rs`:22 | tautology | deleted | /// Writing or flushing failed. |
| D1006 | `crates/engine/src/export/text.rs`:1 | keep | kept |  |
| D1007 | `crates/engine/src/export/text.rs`:5 | keep | kept |  |
| D1008 | `crates/engine/src/export/xlsx.rs`:1 | keep | kept |  |
| D1009 | `crates/engine/src/export/xlsx.rs`:9 | tautology | deleted | /// Workbook creation, cell encoding or finalization failed. |
| D1010 | `crates/engine/src/export/xlsx.rs`:12 | keep | kept |  |
| D1011 | `crates/engine/src/export/xlsx.rs`:15 | keep | kept |  |
| D1012 | `crates/engine/src/export/xlsx.rs`:18 | keep | kept |  |
| D1013 | `crates/engine/src/format.rs`:1 | keep | kept |  |
| D1014 | `crates/engine/src/format.rs`:8 | keep | kept |  |
| D1015 | `crates/engine/src/format.rs`:11 | keep | kept |  |
| D1016 | `crates/engine/src/format.rs`:14-15 | keep | kept |  |
| D1017 | `crates/engine/src/format.rs`:18 | keep | kept |  |
| D1018 | `crates/engine/src/format.rs`:21 | keep | kept |  |
| D1019 | `crates/engine/src/format.rs`:26-31 | keep | kept |  |
| D1020 | `crates/engine/src/format.rs`:40-42 | keep | kept |  |
| D1021 | `crates/engine/src/format.rs`:75-76 | tautology | deleted | /// Copies the nonblank lines of the text between two batches (its `GO` lines) unchanged, /// each on a line of its own. |
| D1022 | `crates/engine/src/format.rs`:85 | keep | kept |  |
| D1023 | `crates/engine/src/format.rs`:123-124 | keep | kept |  |
| D1024 | `crates/engine/src/format.rs`:138 | keep | kept; converted from plain comment B153 in the first audit |  |
| D1025 | `crates/engine/src/format.rs`:163 | keep | kept |  |
| D1026 | `crates/engine/src/format.rs`:198 | keep | kept; converted from plain comment B154 in the first audit |  |
| D1027 | `crates/engine/src/format.rs`:317-319 | keep | kept; trimmed, rule in ADR 0004 | PostgreSQL joins such literals only across a line break, so this must survive formatting. |
| D1028 | `crates/engine/src/format.rs`:338-343 | keep | kept |  |
| D1029 | `crates/engine/src/format.rs`:403 | keep | kept |  |
| D1030 | `crates/engine/src/format.rs`:446 | keep | kept; converted from plain comment B160 in the first audit |  |
| D1031 | `crates/engine/src/format.rs`:448 | keep | kept; converted from plain comment B161 in the first audit |  |
| D1032 | `crates/engine/src/format.rs`:451 | keep | kept; converted from plain comment B162 in the first audit |  |
| D1033 | `crates/engine/src/grid_edit.rs`:1 | keep | kept |  |
| D1034 | `crates/engine/src/grid_edit.rs`:17 | keep | kept |  |
| D1035 | `crates/engine/src/grid_edit.rs`:20 | stale | deleted; Error::Unsupported is now returned only when a Script's engine does not match the session (Mssql::save, MySql::save, Postgres::save) or from an unreachable arm in grid_edit::inspect; all three engines have catalog lookups and Save runners, so 'no catalog lookup or Save runner yet' is false. | /// The engine has no catalog lookup or Save runner yet. |
| D1036 | `crates/engine/src/grid_edit.rs`:23 | keep | kept |  |
| D1037 | `crates/engine/src/grid_edit.rs`:26 | keep | kept |  |
| D1038 | `crates/engine/src/grid_edit.rs`:29 | keep | kept |  |
| D1039 | `crates/engine/src/grid_edit.rs`:32 | keep | kept |  |
| D1040 | `crates/engine/src/grid_edit.rs`:35 | keep | kept |  |
| D1041 | `crates/engine/src/grid_edit.rs`:37 | stale | deleted; Server.code holds the SQL Server error number (mssql/grid_edit.rs server) and the MySQL native error code (mysql/grid_edit.rs server); only PostgreSQL supplies a SQLSTATE, so 'SQLSTATE' is wrong for two of three engines. | /// SQLSTATE, when the session supplied it. |
| D1042 | `crates/engine/src/grid_edit.rs`:39 | keep | kept |  |
| D1043 | `crates/engine/src/grid_edit.rs`:42 | keep | kept |  |
| D1044 | `crates/engine/src/grid_edit.rs`:45 | keep | kept |  |
| D1045 | `crates/engine/src/grid_edit.rs`:48 | keep | kept |  |
| D1046 | `crates/engine/src/grid_edit.rs`:50 | keep | kept |  |
| D1047 | `crates/engine/src/grid_edit.rs`:55 | keep | kept |  |
| D1048 | `crates/engine/src/grid_edit.rs`:58 | keep | kept |  |
| D1049 | `crates/engine/src/grid_edit.rs`:60 | keep | kept |  |
| D1050 | `crates/engine/src/grid_edit.rs`:64 | keep | kept |  |
| D1051 | `crates/engine/src/grid_edit.rs`:67 | keep | kept |  |
| D1052 | `crates/engine/src/grid_edit.rs`:69 | keep | kept |  |
| D1053 | `crates/engine/src/grid_edit.rs`:71-72 | keep | kept |  |
| D1054 | `crates/engine/src/grid_edit.rs`:76 | keep | kept |  |
| D1055 | `crates/engine/src/grid_edit.rs`:87 | keep | kept |  |
| D1056 | `crates/engine/src/grid_edit.rs`:90 | keep | kept |  |
| D1057 | `crates/engine/src/grid_edit.rs`:92 | keep | kept |  |
| D1058 | `crates/engine/src/grid_edit.rs`:96 | keep | kept |  |
| D1059 | `crates/engine/src/grid_edit.rs`:99 | keep | kept |  |
| D1060 | `crates/engine/src/grid_edit.rs`:101 | keep | kept |  |
| D1061 | `crates/engine/src/grid_edit.rs`:103 | keep | kept |  |
| D1062 | `crates/engine/src/grid_edit.rs`:106 | keep | kept |  |
| D1063 | `crates/engine/src/grid_edit.rs`:108 | keep | kept |  |
| D1064 | `crates/engine/src/grid_edit.rs`:111 | keep | kept |  |
| D1065 | `crates/engine/src/grid_edit.rs`:113 | keep | kept |  |
| D1066 | `crates/engine/src/grid_edit.rs`:118 | keep | kept |  |
| D1067 | `crates/engine/src/grid_edit.rs`:121 | tautology | deleted | /// One existing row was edited. |
| D1068 | `crates/engine/src/grid_edit.rs`:123 | tautology | deleted | /// One new row was added. |
| D1069 | `crates/engine/src/grid_edit.rs`:125 | tautology | deleted | /// One existing row was deleted. |
| D1070 | `crates/engine/src/grid_edit.rs`:129 | keep | kept |  |
| D1071 | `crates/engine/src/grid_edit.rs`:137 | keep | kept |  |
| D1072 | `crates/engine/src/grid_edit.rs`:142 | keep | kept |  |
| D1073 | `crates/engine/src/grid_edit.rs`:148 | keep | kept |  |
| D1074 | `crates/engine/src/grid_edit.rs`:157-158 | keep | kept |  |
| D1075 | `crates/engine/src/grid_edit.rs`:163 | keep | kept |  |
| D1076 | `crates/engine/src/grid_edit.rs`:169 | keep | kept |  |
| D1077 | `crates/engine/src/grid_edit.rs`:172 | tautology | deleted | /// Rows updated. |
| D1078 | `crates/engine/src/grid_edit.rs`:174 | tautology | deleted | /// Rows inserted. |
| D1079 | `crates/engine/src/grid_edit.rs`:176 | tautology | deleted | /// Rows deleted. |
| D1080 | `crates/engine/src/grid_edit.rs`:180 | keep | kept |  |
| D1081 | `crates/engine/src/grid_edit.rs`:183 | keep | kept |  |
| D1082 | `crates/engine/src/grid_edit.rs`:185 | keep | kept |  |
| D1083 | `crates/engine/src/grid_edit.rs`:189 | keep | kept |  |
| D1084 | `crates/engine/src/grid_edit.rs`:192 | keep | kept |  |
| D1085 | `crates/engine/src/grid_edit.rs`:194 | keep | kept |  |
| D1086 | `crates/engine/src/grid_edit.rs`:196 | keep | kept |  |
| D1087 | `crates/engine/src/grid_edit.rs`:200-202 | keep | kept |  |
| D1088 | `crates/engine/src/grid_edit.rs`:267 | keep | kept |  |
| D1089 | `crates/engine/src/grid_edit.rs`:272 | keep | kept |  |
| D1090 | `crates/engine/src/grid_edit.rs`:277-278 | keep | kept |  |
| D1091 | `crates/engine/src/grid_edit/mssql.rs`:1 | keep | kept |  |
| D1092 | `crates/engine/src/grid_edit/mssql.rs`:15 | keep | kept |  |
| D1093 | `crates/engine/src/grid_edit/mysql.rs`:1 | keep | kept |  |
| D1094 | `crates/engine/src/grid_edit/mysql.rs`:32-33 | keep | kept |  |
| D1095 | `crates/engine/src/grid_edit/postgres.rs`:1 | keep | kept |  |
| D1096 | `crates/engine/src/grid_edit/postgres.rs`:25 | keep | kept |  |
| D1097 | `crates/engine/src/grid_edit/postgres.rs`:110-111 | keep | kept; converted from plain comment B174 in the first audit |  |
| D1098 | `crates/engine/src/lib.rs`:1-2 | keep | kept |  |
| D1099 | `crates/engine/src/mssql.rs`:1 | keep | kept |  |
| D1100 | `crates/engine/src/mssql.rs`:26 | keep | kept |  |
| D1101 | `crates/engine/src/mssql.rs`:29 | keep | kept |  |
| D1102 | `crates/engine/src/mssql.rs`:34 | keep | kept |  |
| D1103 | `crates/engine/src/mssql.rs`:39 | keep | kept |  |
| D1104 | `crates/engine/src/mssql.rs`:70-71 | keep | kept |  |
| D1105 | `crates/engine/src/mssql.rs`:235-238 | keep | kept |  |
| D1106 | `crates/engine/src/mssql.rs`:276 | keep | kept |  |
| D1107 | `crates/engine/src/mssql/batches.rs`:1 | keep | kept |  |
| D1108 | `crates/engine/src/mssql/batches.rs`:3 | keep | kept |  |
| D1109 | `crates/engine/src/mssql/batches.rs`:6 | keep | kept |  |
| D1110 | `crates/engine/src/mssql/batches.rs`:8 | keep | kept |  |
| D1111 | `crates/engine/src/mssql/batches.rs`:10 | keep | kept |  |
| D1112 | `crates/engine/src/mssql/batches.rs`:14 | keep | kept |  |
| D1113 | `crates/engine/src/mssql/batches.rs`:19 | keep | kept |  |
| D1114 | `crates/engine/src/mssql/execution.rs`:1 | keep | kept |  |
| D1115 | `crates/engine/src/mssql/execution.rs`:13 | keep | kept |  |
| D1116 | `crates/engine/src/mssql/execution.rs`:204 | keep | kept |  |
| D1117 | `crates/engine/src/mssql/execution.rs`:259 | keep | kept |  |
| D1118 | `crates/engine/src/mssql/grid_edit.rs`:1 | keep | kept |  |
| D1119 | `crates/engine/src/mssql/grid_edit.rs`:10 | keep | kept |  |
| D1120 | `crates/engine/src/mssql/grid_edit.rs`:34 | keep | kept |  |
| D1121 | `crates/engine/src/mssql/values.rs`:1 | keep | kept |  |
| D1122 | `crates/engine/src/mssql/values.rs`:9 | keep | kept |  |
| D1123 | `crates/engine/src/mssql/values.rs`:84 | keep | kept |  |
| D1124 | `crates/engine/src/mssql/values.rs`:186 | keep | kept; converted from plain comment B188 in the first audit |  |
| D1125 | `crates/engine/src/mysql.rs`:1 | keep | kept |  |
| D1126 | `crates/engine/src/mysql.rs`:23 | keep | kept |  |
| D1127 | `crates/engine/src/mysql.rs`:26 | keep | kept |  |
| D1128 | `crates/engine/src/mysql.rs`:29 | keep | kept |  |
| D1129 | `crates/engine/src/mysql.rs`:32 | keep | kept |  |
| D1130 | `crates/engine/src/mysql.rs`:35 | keep | kept |  |
| D1131 | `crates/engine/src/mysql.rs`:40-41 | keep | kept |  |
| D1132 | `crates/engine/src/mysql.rs`:76 | keep | kept; converted from plain comment B190 in the first audit |  |
| D1133 | `crates/engine/src/mysql.rs`:81-83 | keep | kept |  |
| D1134 | `crates/engine/src/mysql.rs`:174-177 | keep | kept |  |
| D1135 | `crates/engine/src/mysql/diagnostics.rs`:1 | keep | kept |  |
| D1136 | `crates/engine/src/mysql/diagnostics.rs`:12 | keep | kept |  |
| D1137 | `crates/engine/src/mysql/diagnostics.rs`:20 | keep | kept |  |
| D1138 | `crates/engine/src/mysql/diagnostics.rs`:96 | keep | kept |  |
| D1139 | `crates/engine/src/mysql/diagnostics.rs`:123 | keep | kept |  |
| D1140 | `crates/engine/src/mysql/execution.rs`:1 | keep | kept |  |
| D1141 | `crates/engine/src/mysql/execution.rs`:9 | keep | kept |  |
| D1142 | `crates/engine/src/mysql/execution.rs`:19 | keep | kept |  |
| D1143 | `crates/engine/src/mysql/grid_edit.rs`:1 | keep | kept |  |
| D1144 | `crates/engine/src/mysql/grid_edit.rs`:10 | keep | kept |  |
| D1145 | `crates/engine/src/mysql/grid_edit.rs`:31 | keep | kept |  |
| D1146 | `crates/engine/src/mysql/plans.rs`:1 | keep | kept |  |
| D1147 | `crates/engine/src/mysql/plans.rs`:64 | keep | kept |  |
| D1148 | `crates/engine/src/mysql/values.rs`:1 | keep | kept |  |
| D1149 | `crates/engine/src/mysql/values.rs`:7 | keep | kept |  |
| D1150 | `crates/engine/src/mysql/values.rs`:73 | keep | kept |  |
| D1151 | `crates/engine/src/objects.rs`:1 | keep | kept |  |
| D1152 | `crates/engine/src/objects.rs`:7 | keep | kept |  |
| D1153 | `crates/engine/src/objects.rs`:10 | keep | kept |  |
| D1154 | `crates/engine/src/objects.rs`:13 | keep | kept |  |
| D1155 | `crates/engine/src/objects.rs`:16 | keep | kept |  |
| D1156 | `crates/engine/src/objects.rs`:20 | tautology | deleted | /// A database on the connected server. |
| D1157 | `crates/engine/src/objects.rs`:22 | tautology | deleted | /// A namespace in one database. |
| D1158 | `crates/engine/src/objects.rs`:24 | keep | kept |  |
| D1159 | `crates/engine/src/objects.rs`:26 | tautology | deleted | /// A query-backed view. |
| D1160 | `crates/engine/src/objects.rs`:28 | tautology | deleted | /// A stored view result. |
| D1161 | `crates/engine/src/objects.rs`:30 | keep | kept |  |
| D1162 | `crates/engine/src/objects.rs`:32 | keep | kept |  |
| D1163 | `crates/engine/src/objects.rs`:34 | tautology | deleted | /// A number generator. |
| D1164 | `crates/engine/src/objects.rs`:36 | tautology | deleted | /// An index belonging to a relation. |
| D1165 | `crates/engine/src/objects.rs`:40 | keep | kept |  |
| D1166 | `crates/engine/src/objects.rs`:43 | keep | kept |  |
| D1167 | `crates/engine/src/objects.rs`:45 | keep | kept |  |
| D1168 | `crates/engine/src/objects.rs`:49 | keep | kept |  |
| D1169 | `crates/engine/src/objects.rs`:52 | keep | kept |  |
| D1170 | `crates/engine/src/objects.rs`:54 | keep | kept |  |
| D1171 | `crates/engine/src/objects.rs`:56 | keep | kept |  |
| D1172 | `crates/engine/src/objects.rs`:58 | keep | kept |  |
| D1173 | `crates/engine/src/objects.rs`:60 | keep | kept |  |
| D1174 | `crates/engine/src/objects.rs`:62 | keep | kept |  |
| D1175 | `crates/engine/src/objects.rs`:66 | keep | kept |  |
| D1176 | `crates/engine/src/objects.rs`:70 | keep | kept |  |
| D1177 | `crates/engine/src/objects.rs`:72 | keep | kept |  |
| D1178 | `crates/engine/src/objects.rs`:76 | tautology | deleted | /// A computed column's expression and persistence. |
| D1179 | `crates/engine/src/objects.rs`:79 | keep | kept |  |
| D1180 | `crates/engine/src/objects.rs`:81 | keep | kept |  |
| D1181 | `crates/engine/src/objects.rs`:85 | keep | kept |  |
| D1182 | `crates/engine/src/objects.rs`:88 | keep | kept |  |
| D1183 | `crates/engine/src/objects.rs`:90 | keep | kept |  |
| D1184 | `crates/engine/src/objects.rs`:92 | tautology | deleted | /// Whether the declaration permits NULL. |
| D1185 | `crates/engine/src/objects.rs`:94 | keep | kept |  |
| D1186 | `crates/engine/src/objects.rs`:96 | keep | kept |  |
| D1187 | `crates/engine/src/objects.rs`:98 | keep | kept |  |
| D1188 | `crates/engine/src/objects.rs`:102-103 | keep | kept |  |
| D1189 | `crates/engine/src/objects.rs`:106 | keep | kept |  |
| D1190 | `crates/engine/src/objects.rs`:108 | keep | kept |  |
| D1191 | `crates/engine/src/objects.rs`:112 | keep | kept |  |
| D1192 | `crates/engine/src/objects.rs`:115 | keep | kept |  |
| D1193 | `crates/engine/src/objects.rs`:117 | keep | kept |  |
| D1194 | `crates/engine/src/objects.rs`:121 | keep | kept |  |
| D1195 | `crates/engine/src/objects.rs`:130 | keep | kept |  |
| D1196 | `crates/engine/src/objects.rs`:154 | keep | kept |  |
| D1197 | `crates/engine/src/objects.rs`:158 | tautology | deleted | /// The row's primary identity. |
| D1198 | `crates/engine/src/objects.rs`:160 | keep | kept |  |
| D1199 | `crates/engine/src/objects.rs`:162 | tautology | deleted | /// A reference to another table's key. |
| D1200 | `crates/engine/src/objects.rs`:164 | tautology | deleted | /// A boolean rule checked for each row. |
| D1201 | `crates/engine/src/objects.rs`:166 | tautology | deleted | /// A rule excluding conflicting index entries. |
| D1202 | `crates/engine/src/objects.rs`:170 | keep | kept |  |
| D1203 | `crates/engine/src/objects.rs`:173 | keep | kept |  |
| D1204 | `crates/engine/src/objects.rs`:175 | tautology | deleted | /// Rule category for the explorer. |
| D1205 | `crates/engine/src/objects.rs`:177 | keep | kept |  |
| D1206 | `crates/engine/src/objects.rs`:181 | keep | kept |  |
| D1207 | `crates/engine/src/objects.rs`:184 | keep | kept |  |
| D1208 | `crates/engine/src/objects.rs`:186 | keep | kept |  |
| D1209 | `crates/engine/src/objects.rs`:188 | tautology | deleted | /// Whether key values must be unique. |
| D1210 | `crates/engine/src/objects.rs`:190 | keep | kept |  |
| D1211 | `crates/engine/src/objects.rs`:192 | keep | kept |  |
| D1212 | `crates/engine/src/objects.rs`:194 | keep | kept |  |
| D1213 | `crates/engine/src/objects.rs`:198 | keep | kept |  |
| D1214 | `crates/engine/src/objects.rs`:201 | keep | kept |  |
| D1215 | `crates/engine/src/objects.rs`:203 | keep | kept |  |
| D1216 | `crates/engine/src/objects.rs`:205 | keep | kept |  |
| D1217 | `crates/engine/src/objects.rs`:209 | keep | kept |  |
| D1218 | `crates/engine/src/objects.rs`:212 | keep | kept |  |
| D1219 | `crates/engine/src/objects.rs`:214 | keep | kept |  |
| D1220 | `crates/engine/src/objects.rs`:216 | keep | kept |  |
| D1221 | `crates/engine/src/objects.rs`:220 | keep | kept |  |
| D1222 | `crates/engine/src/objects.rs`:223 | tautology | deleted | /// Database that could not be searched. |
| D1223 | `crates/engine/src/objects.rs`:225 | keep | kept |  |
| D1224 | `crates/engine/src/objects.rs`:229 | keep | kept |  |
| D1225 | `crates/engine/src/objects.rs`:232 | keep | kept |  |
| D1226 | `crates/engine/src/objects.rs`:234 | keep | kept |  |
| D1227 | `crates/engine/src/objects/mssql.rs`:1-2 | keep | kept |  |
| D1228 | `crates/engine/src/objects/mssql.rs`:20 | keep | kept |  |
| D1229 | `crates/engine/src/objects/mssql.rs`:23 | keep | kept |  |
| D1230 | `crates/engine/src/objects/mssql.rs`:26 | tautology | deleted | /// Displayable diagnostic. |
| D1231 | `crates/engine/src/objects/mssql.rs`:28 | keep | kept |  |
| D1232 | `crates/engine/src/objects/mssql.rs`:30 | keep | kept |  |
| D1233 | `crates/engine/src/objects/mssql.rs`:33 | keep | kept |  |
| D1234 | `crates/engine/src/objects/mssql.rs`:36 | keep | kept |  |
| D1235 | `crates/engine/src/objects/mssql.rs`:39 | keep | kept |  |
| D1236 | `crates/engine/src/objects/mssql.rs`:42 | keep | kept |  |
| D1237 | `crates/engine/src/objects/mssql.rs`:45 | keep | kept |  |
| D1238 | `crates/engine/src/objects/mssql.rs`:48 | tautology | deleted | /// Requested operation. |
| D1239 | `crates/engine/src/objects/mssql.rs`:50 | tautology | deleted | /// Supplied object kind. |
| D1240 | `crates/engine/src/objects/mssql.rs`:55 | tautology | deleted | /// SQL Server column details supplement the common explorer column without changing its contract. |
| D1241 | `crates/engine/src/objects/mssql.rs`:58 | tautology | deleted | /// Common type, nullability, expression and identity policy in declaration order. |
| D1242 | `crates/engine/src/objects/mssql.rs`:61 | keep | kept |  |
| D1243 | `crates/engine/src/objects/mssql.rs`:63 | keep | kept |  |
| D1244 | `crates/engine/src/objects/mssql.rs`:65 | keep | kept |  |
| D1245 | `crates/engine/src/objects/mssql.rs`:67 | tautology | deleted | /// Named default constraint, absent when there is no default. |
| D1246 | `crates/engine/src/objects/mssql.rs`:69 | keep | kept |  |
| D1247 | `crates/engine/src/objects/mssql.rs`:71 | tautology | deleted | /// Whether SQL Server stores this column sparsely. |
| D1248 | `crates/engine/src/objects/mssql.rs`:73 | tautology | deleted | /// Whether this uniqueidentifier column is the table's ROWGUIDCOL. |
| D1249 | `crates/engine/src/objects/mssql.rs`:79 | keep | kept |  |
| D1250 | `crates/engine/src/objects/mssql.rs`:91 | keep | kept |  |
| D1251 | `crates/engine/src/objects/mssql.rs`:96-99 | keep | kept |  |
| D1252 | `crates/engine/src/objects/mssql.rs`:120 | keep | kept |  |
| D1253 | `crates/engine/src/objects/mssql.rs`:130 | keep | kept |  |
| D1254 | `crates/engine/src/objects/mssql.rs`:139 | keep | kept |  |
| D1255 | `crates/engine/src/objects/mssql.rs`:156-157 | keep | kept |  |
| D1256 | `crates/engine/src/objects/mssql.rs`:171-172 | keep | kept |  |
| D1257 | `crates/engine/src/objects/mssql.rs`:183 | keep | kept |  |
| D1258 | `crates/engine/src/objects/mssql.rs`:204-206 | keep | kept |  |
| D1259 | `crates/engine/src/objects/mssql.rs`:257 | keep | kept |  |
| D1260 | `crates/engine/src/objects/mssql.rs`:277-280 | keep | kept |  |
| D1261 | `crates/engine/src/objects/mssql/queries.rs`:1 | keep | kept |  |
| D1262 | `crates/engine/src/objects/mssql/queries.rs`:3 | keep | kept |  |
| D1263 | `crates/engine/src/objects/mssql/queries.rs`:21 | stale | deleted; crates/engine/src/objects/mssql/queries.rs COLUMNS: the projection has no ORDER BY; its callers (column_details, autocomplete_catalog in mssql.rs) append ORDER BY c.column_id, so 'Declaration-order' is not true of the constant. | /// Declaration-order columns, including SQL Server details absent from the common column type. |
| D1264 | `crates/engine/src/objects/mssql/queries.rs`:54 | keep | kept |  |
| D1265 | `crates/engine/src/objects/mssql/queries.rs`:95 | tautology | deleted | /// All index metadata used by the explorer and rowstore CREATE INDEX scripts. |
| D1266 | `crates/engine/src/objects/mssql/queries.rs`:109 | keep | kept |  |
| D1267 | `crates/engine/src/objects/mssql/scripting.rs`:1 | keep | kept |  |
| D1268 | `crates/engine/src/objects/mssql/scripting.rs`:14 | tautology | deleted | /// Produces SQL only after re-resolving the catalog identity and checking the requested form. |
| D1269 | `crates/engine/src/objects/mssql/scripting.rs`:266 | keep | kept; converted from plain comment B208 in the first audit |  |
| D1270 | `crates/engine/src/objects/mysql.rs`:1-5 | keep | kept |  |
| D1271 | `crates/engine/src/objects/mysql.rs`:23 | tautology | deleted | /// Catalog, session and unsupported operation failures, ready for display. |
| D1272 | `crates/engine/src/objects/mysql.rs`:26 | tautology | deleted | /// A failed run, retaining the native MySQL code and statement line. |
| D1273 | `crates/engine/src/objects/mysql.rs`:29 | keep | kept |  |
| D1274 | `crates/engine/src/objects/mysql.rs`:31 | keep | kept |  |
| D1275 | `crates/engine/src/objects/mysql.rs`:33 | keep | kept |  |
| D1276 | `crates/engine/src/objects/mysql.rs`:36 | keep | kept |  |
| D1277 | `crates/engine/src/objects/mysql.rs`:39 | keep | kept |  |
| D1278 | `crates/engine/src/objects/mysql.rs`:42 | keep | kept |  |
| D1279 | `crates/engine/src/objects/mysql.rs`:45 | keep | kept |  |
| D1280 | `crates/engine/src/objects/mysql.rs`:48 | keep | kept |  |
| D1281 | `crates/engine/src/objects/mysql.rs`:51 | keep | kept |  |
| D1282 | `crates/engine/src/objects/mysql.rs`:54 | tautology | deleted | /// This kind does not offer the requested operation. |
| D1283 | `crates/engine/src/objects/mysql.rs`:57 | keep | kept |  |
| D1284 | `crates/engine/src/objects/mysql.rs`:59 | tautology | deleted | /// Object kind without this operation. |
| D1285 | `crates/engine/src/objects/mysql.rs`:62 | keep | kept |  |
| D1286 | `crates/engine/src/objects/mysql.rs`:65 | tautology | deleted | /// Database requested from the connector. |
| D1287 | `crates/engine/src/objects/mysql.rs`:67 | tautology | deleted | /// Database actually opened. |
| D1288 | `crates/engine/src/objects/mysql.rs`:72 | keep | kept |  |
| D1289 | `crates/engine/src/objects/mysql.rs`:77 | keep | kept |  |
| D1290 | `crates/engine/src/objects/mysql.rs`:82-85 | keep | kept |  |
| D1291 | `crates/engine/src/objects/mysql.rs`:105-106 | keep | kept |  |
| D1292 | `crates/engine/src/objects/mysql.rs`:116-117 | keep | kept |  |
| D1293 | `crates/engine/src/objects/mysql.rs`:124-125 | keep | kept |  |
| D1294 | `crates/engine/src/objects/mysql.rs`:135 | keep | kept |  |
| D1295 | `crates/engine/src/objects/mysql.rs`:142-143 | keep | kept |  |
| D1296 | `crates/engine/src/objects/mysql.rs`:161-163 | keep | kept |  |
| D1297 | `crates/engine/src/objects/mysql.rs`:217-219 | keep | kept; trimmed, rule in ADR 0004 | Routine bodies cannot be replaced by MySQL ALTER, so no destructive drop/recreate is offered. |
| D1298 | `crates/engine/src/objects/mysql.rs`:230-239 | keep | kept |  |
| D1299 | `crates/engine/src/objects/mysql.rs`:255 | keep | kept |  |
| D1300 | `crates/engine/src/objects/mysql.rs`:303 | keep | kept |  |
| D1301 | `crates/engine/src/objects/mysql.rs`:323 | keep | kept |  |
| D1302 | `crates/engine/src/objects/mysql.rs`:340 | keep | kept |  |
| D1303 | `crates/engine/src/objects/mysql.rs`:348 | keep | kept |  |
| D1304 | `crates/engine/src/objects/mysql.rs`:358 | keep | kept |  |
| D1305 | `crates/engine/src/objects/mysql/metadata.rs`:1 | keep | kept |  |
| D1306 | `crates/engine/src/objects/mysql/metadata.rs`:13 | keep | kept |  |
| D1307 | `crates/engine/src/objects/mysql/metadata.rs`:64 | keep | kept |  |
| D1308 | `crates/engine/src/objects/mysql/metadata.rs`:141 | keep | kept |  |
| D1309 | `crates/engine/src/objects/mysql/metadata.rs`:198 | tautology | deleted | /// Builds primary and unique constraints from indexes, then foreign keys and check clauses. |
| D1310 | `crates/engine/src/objects/mysql/queries.rs`:1-2 | keep | kept; trimmed, already in ADR 0004 | Name predicates convert utf8mb3 catalog text before comparing it with UTF8 literals. |
| D1311 | `crates/engine/src/objects/mysql/queries.rs`:4 | tautology | deleted | /// Visible user databases; enumeration opens no additional connections. |
| D1312 | `crates/engine/src/objects/mysql/queries.rs`:14 | keep | kept |  |
| D1313 | `crates/engine/src/objects/mysql/queries.rs`:31 | tautology | deleted | /// Common object shape, including the synthetic database-as-schema node. |
| D1314 | `crates/engine/src/objects/mysql/queries.rs`:37 | keep | kept |  |
| D1315 | `crates/engine/src/objects/mysql/queries.rs`:55 | decision | deleted; rule in ADR 0004 | /// One row per index key part, retaining order without GROUP_CONCAT's length limit. |
| D1316 | `crates/engine/src/objects/mysql/queries.rs`:66 | tautology | deleted | /// Ordered foreign key parts with their target identity and referential actions. |
| D1317 | `crates/engine/src/objects/mysql/queries.rs`:80 | keep | kept |  |
| D1318 | `crates/engine/src/objects/mysql/scripts.rs`:1 | keep | kept |  |
| D1319 | `crates/engine/src/objects/mysql/scripts.rs`:10 | keep | kept |  |
| D1320 | `crates/engine/src/objects/mysql/scripts.rs`:111 | keep | kept |  |
| D1321 | `crates/engine/src/objects/mysql/scripts.rs`:202 | keep | kept |  |
| D1322 | `crates/engine/src/objects/mysql/scripts.rs`:204 | keep | kept |  |
| D1323 | `crates/engine/src/objects/mysql/scripts.rs`:206 | keep | kept |  |
| D1324 | `crates/engine/src/objects/mysql/scripts.rs`:208 | keep | kept |  |
| D1325 | `crates/engine/src/objects/mysql/scripts.rs`:212 | tautology | deleted | /// Finds a string type at `start` that inherits the database charset, if there is one. |
| D1326 | `crates/engine/src/objects/mysql/scripts.rs`:294 | tautology | deleted | /// Skips a parenthesized type length, value list or routine parameter list. |
| D1327 | `crates/engine/src/objects/mysql/scripts.rs`:319 | keep | kept |  |
| D1328 | `crates/engine/src/objects/mysql/scripts.rs`:353 | keep | kept |  |
| D1329 | `crates/engine/src/objects/postgres.rs`:1-5 | keep | kept |  |
| D1330 | `crates/engine/src/objects/postgres.rs`:24 | tautology | deleted | /// Catalog, session and unsupported Script as failures, ready for display. |
| D1331 | `crates/engine/src/objects/postgres.rs`:27 | tautology | deleted | /// A catalog run failed; preserves SQLSTATE and line information from Session. |
| D1332 | `crates/engine/src/objects/postgres.rs`:30 | keep | kept |  |
| D1333 | `crates/engine/src/objects/postgres.rs`:32 | keep | kept |  |
| D1334 | `crates/engine/src/objects/postgres.rs`:34 | keep | kept |  |
| D1335 | `crates/engine/src/objects/postgres.rs`:37 | stale | deleted; crates/engine/src/objects/postgres.rs Error::Catalog: also raised for problems other than JSON row shape, such as portable_literals tokenizer failures and 'Missing object definition' in script. | /// The session did not return the expected JSON row shape. |
| D1336 | `crates/engine/src/objects/postgres.rs`:40 | keep | kept |  |
| D1337 | `crates/engine/src/objects/postgres.rs`:43 | keep | kept |  |
| D1338 | `crates/engine/src/objects/postgres.rs`:46 | keep | kept |  |
| D1339 | `crates/engine/src/objects/postgres.rs`:49 | keep | kept |  |
| D1340 | `crates/engine/src/objects/postgres.rs`:52 | tautology | deleted | /// Requested operation. |
| D1341 | `crates/engine/src/objects/postgres.rs`:54 | tautology | deleted | /// Object kind whose operation was unavailable. |
| D1342 | `crates/engine/src/objects/postgres.rs`:57 | keep | kept |  |
| D1343 | `crates/engine/src/objects/postgres.rs`:60 | keep | kept |  |
| D1344 | `crates/engine/src/objects/postgres.rs`:63 | keep | kept |  |
| D1345 | `crates/engine/src/objects/postgres.rs`:66 | tautology | deleted | /// Database requested from the connector. |
| D1346 | `crates/engine/src/objects/postgres.rs`:68 | tautology | deleted | /// Database actually opened. |
| D1347 | `crates/engine/src/objects/postgres.rs`:73-74 | keep | kept |  |
| D1348 | `crates/engine/src/objects/postgres.rs`:82-83 | keep | kept |  |
| D1349 | `crates/engine/src/objects/postgres.rs`:88-91 | keep | kept |  |
| D1350 | `crates/engine/src/objects/postgres.rs`:112-113 | keep | kept |  |
| D1351 | `crates/engine/src/objects/postgres.rs`:123-124 | keep | kept |  |
| D1352 | `crates/engine/src/objects/postgres.rs`:138-139 | keep | kept |  |
| D1353 | `crates/engine/src/objects/postgres.rs`:149 | keep | kept |  |
| D1354 | `crates/engine/src/objects/postgres.rs`:163-164 | keep | kept |  |
| D1355 | `crates/engine/src/objects/postgres.rs`:182-184 | keep | kept |  |
| D1356 | `crates/engine/src/objects/postgres.rs`:238-239 | keep | kept |  |
| D1357 | `crates/engine/src/objects/postgres.rs`:251-258 | keep | kept |  |
| D1358 | `crates/engine/src/objects/postgres.rs`:386 | keep | kept; converted from plain comment B224 in the first audit |  |
| D1359 | `crates/engine/src/objects/postgres.rs`:561 | keep | kept; converted from plain comment B226 in the first audit |  |
| D1360 | `crates/engine/src/objects/postgres/queries.rs`:1 | keep | kept |  |
| D1361 | `crates/engine/src/plan.rs`:1 | keep | kept |  |
| D1362 | `crates/engine/src/plan.rs`:12 | keep | kept |  |
| D1363 | `crates/engine/src/plan.rs`:15 | keep | kept |  |
| D1364 | `crates/engine/src/plan.rs`:17 | keep | kept |  |
| D1365 | `crates/engine/src/plan.rs`:21 | keep | kept |  |
| D1366 | `crates/engine/src/plan.rs`:24 | tautology | deleted | /// Database name when supplied. |
| D1367 | `crates/engine/src/plan.rs`:26 | tautology | deleted | /// Schema name when supplied. |
| D1368 | `crates/engine/src/plan.rs`:28 | tautology | deleted | /// Table or relation name when supplied. |
| D1369 | `crates/engine/src/plan.rs`:30 | tautology | deleted | /// Index name when supplied. |
| D1370 | `crates/engine/src/plan.rs`:34 | keep | kept |  |
| D1371 | `crates/engine/src/plan.rs`:37 | keep | kept |  |
| D1372 | `crates/engine/src/plan.rs`:39 | keep | kept |  |
| D1373 | `crates/engine/src/plan.rs`:41 | keep | kept |  |
| D1374 | `crates/engine/src/plan.rs`:43 | keep | kept |  |
| D1375 | `crates/engine/src/plan.rs`:45 | keep | kept |  |
| D1376 | `crates/engine/src/plan.rs`:47 | keep | kept |  |
| D1377 | `crates/engine/src/plan.rs`:49 | keep | kept |  |
| D1378 | `crates/engine/src/plan.rs`:51 | keep | kept |  |
| D1379 | `crates/engine/src/plan.rs`:53 | keep | kept |  |
| D1380 | `crates/engine/src/plan.rs`:55 | keep | kept |  |
| D1381 | `crates/engine/src/plan.rs`:57 | keep | kept |  |
| D1382 | `crates/engine/src/plan.rs`:59 | keep | kept |  |
| D1383 | `crates/engine/src/plan.rs`:61 | keep | kept |  |
| D1384 | `crates/engine/src/plan.rs`:63 | keep | kept |  |
| D1385 | `crates/engine/src/plan.rs`:65 | keep | kept |  |
| D1386 | `crates/engine/src/plan.rs`:67 | keep | kept |  |
| D1387 | `crates/engine/src/plan.rs`:69 | keep | kept |  |
| D1388 | `crates/engine/src/plan.rs`:74-75 | keep | kept; trimmed, repeated the code | A value of at least 10 flags either direction. |
| D1389 | `crates/engine/src/plan.rs`:88 | keep | kept |  |
| D1390 | `crates/engine/src/plan.rs`:91 | keep | kept |  |
| D1391 | `crates/engine/src/plan.rs`:93 | tautology | deleted | /// Statement root and its ordered inputs. |
| D1392 | `crates/engine/src/plan.rs`:97 | keep | kept |  |
| D1393 | `crates/engine/src/plan.rs`:102 | keep | kept |  |
| D1394 | `crates/engine/src/plan.rs`:104 | keep | kept |  |
| D1395 | `crates/engine/src/plan.rs`:109 | keep | kept |  |
| D1396 | `crates/engine/src/plan.rs`:115 | keep | kept |  |
| D1397 | `crates/engine/src/plan.rs`:118 | tautology | deleted | /// SQL Server XML could not be decoded or interpreted. |
| D1398 | `crates/engine/src/plan.rs`:121 | tautology | deleted | /// PostgreSQL JSON could not be decoded or interpreted. |
| D1399 | `crates/engine/src/plan.rs`:124 | tautology | deleted | /// MySQL iterator JSON could not be decoded or interpreted. |
| D1400 | `crates/engine/src/plan.rs`:129 | keep | kept |  |
| D1401 | `crates/engine/src/plan/explain.rs`:1 | keep | kept |  |
| D1402 | `crates/engine/src/plan/explain.rs`:8 | tautology | deleted | /// JSON syntax and required plan-shape failures. |
| D1403 | `crates/engine/src/plan/explain.rs`:11 | keep | kept |  |
| D1404 | `crates/engine/src/plan/explain.rs`:14 | keep | kept |  |
| D1405 | `crates/engine/src/plan/explain.rs`:19-20 | keep | kept |  |
| D1406 | `crates/engine/src/plan/mysql.rs`:1 | keep | kept |  |
| D1407 | `crates/engine/src/plan/mysql.rs`:8 | tautology | deleted | /// Malformed JSON or invalid known operator fields. |
| D1408 | `crates/engine/src/plan/mysql.rs`:11 | keep | kept |  |
| D1409 | `crates/engine/src/plan/mysql.rs`:14 | keep | kept |  |
| D1410 | `crates/engine/src/plan/mysql.rs`:19-20 | keep | kept |  |
| D1411 | `crates/engine/src/plan/showplan.rs`:1 | keep | kept |  |
| D1412 | `crates/engine/src/plan/showplan.rs`:10 | tautology | deleted | /// XML, encoding, filesystem and required plan-shape failures. |
| D1413 | `crates/engine/src/plan/showplan.rs`:13 | tautology | deleted | /// A plan file could not be read or written. |
| D1414 | `crates/engine/src/plan/showplan.rs`:16 | tautology | deleted | /// XML syntax was malformed. |
| D1415 | `crates/engine/src/plan/showplan.rs`:19 | keep | kept |  |
| D1416 | `crates/engine/src/plan/showplan.rs`:22 | keep | kept |  |
| D1417 | `crates/engine/src/plan/showplan.rs`:27 | keep | kept |  |
| D1418 | `crates/engine/src/plan/showplan.rs`:32-33 | keep | kept |  |
| D1419 | `crates/engine/src/plan/showplan.rs`:53-54 | keep | kept |  |
| D1420 | `crates/engine/src/postgres.rs`:1 | keep | kept |  |
| D1421 | `crates/engine/src/postgres.rs`:25 | keep | kept |  |
| D1422 | `crates/engine/src/postgres.rs`:28 | keep | kept |  |
| D1423 | `crates/engine/src/postgres.rs`:31 | keep | kept |  |
| D1424 | `crates/engine/src/postgres.rs`:34 | keep | kept |  |
| D1425 | `crates/engine/src/postgres.rs`:37 | keep | kept |  |
| D1426 | `crates/engine/src/postgres.rs`:40 | keep | kept |  |
| D1427 | `crates/engine/src/postgres.rs`:43 | keep | kept |  |
| D1428 | `crates/engine/src/postgres.rs`:46 | keep | kept |  |
| D1429 | `crates/engine/src/postgres.rs`:49 | keep | kept |  |
| D1430 | `crates/engine/src/postgres.rs`:67-68 | keep | kept |  |
| D1431 | `crates/engine/src/postgres.rs`:96-97 | keep | kept |  |
| D1432 | `crates/engine/src/postgres.rs`:114-116 | keep | kept |  |
| D1433 | `crates/engine/src/postgres.rs`:354-357 | keep | kept |  |
| D1434 | `crates/engine/src/postgres.rs`:454 | tautology | deleted | /// The error a run reports when the session's connection is gone. |
| D1435 | `crates/engine/src/postgres.rs`:463 | keep | kept; converted from plain comment B241 in the first audit |  |
| D1436 | `crates/engine/src/postgres/cancel.rs`:1 | keep | kept |  |
| D1437 | `crates/engine/src/postgres/cancel.rs`:15 | keep | kept |  |
| D1438 | `crates/engine/src/postgres/cancel.rs`:30 | decision | deleted; already in ADR 0003 | /// Uses the session's resolved endpoint and TLS policy, with no DNS race on cancellation. |
| D1439 | `crates/engine/src/postgres/cancel.rs`:45 | keep | kept |  |
| D1440 | `crates/engine/src/postgres/execution.rs`:1 | keep | kept |  |
| D1441 | `crates/engine/src/postgres/execution.rs`:13 | keep | kept |  |
| D1442 | `crates/engine/src/postgres/execution.rs`:22 | keep | kept |  |
| D1443 | `crates/engine/src/postgres/execution.rs`:46 | keep | kept |  |
| D1444 | `crates/engine/src/postgres/grid_edit.rs`:1 | keep | kept |  |
| D1445 | `crates/engine/src/postgres/grid_edit.rs`:10 | keep | kept |  |
| D1446 | `crates/engine/src/postgres/grid_edit.rs`:29 | keep | kept |  |
| D1447 | `crates/engine/src/postgres/metadata.rs`:1-4 | keep | kept |  |
| D1448 | `crates/engine/src/postgres/metadata.rs`:20 | keep | kept |  |
| D1449 | `crates/engine/src/postgres/metadata.rs`:34 | keep | kept |  |
| D1450 | `crates/engine/src/postgres/metadata.rs`:43-45 | keep | kept; trimmed, rule in ADR 0003 | Looked up per result set, never cached: a rename keeps the table OID and column number, so cached names would go stale. |
| D1451 | `crates/engine/src/postgres/plans.rs`:1 | keep | kept |  |
| D1452 | `crates/engine/src/postgres/plans.rs`:59 | keep | kept |  |
| D1453 | `crates/engine/src/postgres/values.rs`:1 | keep | kept |  |
| D1454 | `crates/engine/src/postgres/values.rs`:7 | keep | kept |  |
| D1455 | `crates/engine/src/postgres/values.rs`:37 | keep | kept |  |
| D1456 | `crates/engine/src/session.rs`:1-6 | keep | kept |  |
| D1457 | `crates/engine/src/session.rs`:21 | excuse | deleted; ticket DAT-87 (#71) | /// Text representations validated without introducing a date/time dependency. |
| D1458 | `crates/engine/src/session.rs`:24 | keep | kept |  |
| D1459 | `crates/engine/src/session.rs`:27 | keep | kept |  |
| D1460 | `crates/engine/src/session.rs`:29 | tautology | deleted | /// The current Windows account could not sign in. |
| D1461 | `crates/engine/src/session.rs`:31 | keep | kept |  |
| D1462 | `crates/engine/src/session.rs`:33 | keep | kept |  |
| D1463 | `crates/engine/src/session.rs`:35 | keep | kept |  |
| D1464 | `crates/engine/src/session.rs`:37-40 | keep | kept |  |
| D1465 | `crates/engine/src/session.rs`:42 | keep | kept |  |
| D1466 | `crates/engine/src/session.rs`:44 | keep | kept |  |
| D1467 | `crates/engine/src/session.rs`:48 | keep | kept |  |
| D1468 | `crates/engine/src/session.rs`:52 | keep | kept |  |
| D1469 | `crates/engine/src/session.rs`:54 | keep | kept |  |
| D1470 | `crates/engine/src/session.rs`:133-134 | keep | kept; converted from plain comment B256 in the first audit |  |
| D1471 | `crates/engine/src/session.rs`:178-179 | keep | kept |  |
| D1472 | `crates/engine/src/session.rs`:197 | keep | kept |  |
| D1473 | `crates/engine/src/session.rs`:200 | tautology | deleted | /// Boolean values. |
| D1474 | `crates/engine/src/session.rs`:202 | keep | kept |  |
| D1475 | `crates/engine/src/session.rs`:204 | keep | kept |  |
| D1476 | `crates/engine/src/session.rs`:206 | tautology | deleted | /// Approximate floating-point numbers. |
| D1477 | `crates/engine/src/session.rs`:208 | tautology | deleted | /// Character strings. |
| D1478 | `crates/engine/src/session.rs`:210 | tautology | deleted | /// Binary strings. |
| D1479 | `crates/engine/src/session.rs`:212 | tautology | deleted | /// Calendar dates. |
| D1480 | `crates/engine/src/session.rs`:214 | keep | kept |  |
| D1481 | `crates/engine/src/session.rs`:216 | keep | kept |  |
| D1482 | `crates/engine/src/session.rs`:218 | tautology | deleted | /// UUIDs. |
| D1483 | `crates/engine/src/session.rs`:220 | tautology | deleted | /// JSON documents. |
| D1484 | `crates/engine/src/session.rs`:222 | keep | kept |  |
| D1485 | `crates/engine/src/session.rs`:226 | keep | kept |  |
| D1486 | `crates/engine/src/session.rs`:229 | keep | kept |  |
| D1487 | `crates/engine/src/session.rs`:231 | keep | kept |  |
| D1488 | `crates/engine/src/session.rs`:233 | tautology | deleted | /// The UI's engine-neutral formatting hint. |
| D1489 | `crates/engine/src/session.rs`:235 | keep | kept |  |
| D1490 | `crates/engine/src/session.rs`:237 | keep | kept |  |
| D1491 | `crates/engine/src/session.rs`:239 | keep | kept |  |
| D1492 | `crates/engine/src/session.rs`:243 | keep | kept |  |
| D1493 | `crates/engine/src/session.rs`:246 | keep | kept |  |
| D1494 | `crates/engine/src/session.rs`:248 | tautology | deleted | /// A logical value. |
| D1495 | `crates/engine/src/session.rs`:250 | keep | kept |  |
| D1496 | `crates/engine/src/session.rs`:252 | keep | kept |  |
| D1497 | `crates/engine/src/session.rs`:254 | keep | kept |  |
| D1498 | `crates/engine/src/session.rs`:256 | keep | kept |  |
| D1499 | `crates/engine/src/session.rs`:258 | keep | kept |  |
| D1500 | `crates/engine/src/session.rs`:260 | keep | kept |  |
| D1501 | `crates/engine/src/session.rs`:262 | keep | kept |  |
| D1502 | `crates/engine/src/session.rs`:264 | keep | kept |  |
| D1503 | `crates/engine/src/session.rs`:266 | keep | kept |  |
| D1504 | `crates/engine/src/session.rs`:268 | keep | kept |  |
| D1505 | `crates/engine/src/session.rs`:270 | keep | kept |  |
| D1506 | `crates/engine/src/session.rs`:272 | keep | kept |  |
| D1507 | `crates/engine/src/session.rs`:274 | keep | kept |  |
| D1508 | `crates/engine/src/session.rs`:276 | keep | kept |  |
| D1509 | `crates/engine/src/session.rs`:280 | keep | kept |  |
| D1510 | `crates/engine/src/session.rs`:283 | keep | kept |  |
| D1511 | `crates/engine/src/session.rs`:285 | keep | kept |  |
| D1512 | `crates/engine/src/session.rs`:287 | keep | kept |  |
| D1513 | `crates/engine/src/session.rs`:291 | keep | kept |  |
| D1514 | `crates/engine/src/session.rs`:294 | tautology | deleted | /// SQL Server showplan XML. |
| D1515 | `crates/engine/src/session.rs`:296 | keep | kept |  |
| D1516 | `crates/engine/src/session.rs`:298 | stale | deleted; mysql/plans.rs explain sets explain_json_format_version=1 for estimated single-table UPDATE/DELETE and still tags the payload PlanFormat::MySqlJson, and plan/mysql.rs parse accepts version 1, so 'explain_json_format_version=2' is wrong for those plans. | /// MySQL iterator EXPLAIN JSON (explain_json_format_version=2), with optional ANALYZE. |
| D1517 | `crates/engine/src/session.rs`:302-303 | keep | kept |  |
| D1518 | `crates/engine/src/session.rs`:306 | keep | kept |  |
| D1519 | `crates/engine/src/session.rs`:308 | tautology | deleted | /// Column metadata in result order. |
| D1520 | `crates/engine/src/session.rs`:311 | keep | kept |  |
| D1521 | `crates/engine/src/session.rs`:313 | keep | kept |  |
| D1522 | `crates/engine/src/session.rs`:315 | keep | kept |  |
| D1523 | `crates/engine/src/session.rs`:317 | tautology | deleted | /// Display severity or the server's numeric severity. |
| D1524 | `crates/engine/src/session.rs`:319 | keep | kept |  |
| D1525 | `crates/engine/src/session.rs`:322 | keep | kept |  |
| D1526 | `crates/engine/src/session.rs`:324 | keep | kept |  |
| D1527 | `crates/engine/src/session.rs`:326 | keep | kept |  |
| D1528 | `crates/engine/src/session.rs`:328 | tautology | deleted | /// Encoding used by the payload. |
| D1529 | `crates/engine/src/session.rs`:331 | keep | kept |  |
| D1530 | `crates/engine/src/session.rs`:333 | keep | kept |  |
| D1531 | `crates/engine/src/session.rs`:335 | keep | kept |  |
| D1532 | `crates/engine/src/session.rs`:337 | keep | kept |  |
| D1533 | `crates/engine/src/session.rs`:340 | keep | kept |  |
| D1534 | `crates/engine/src/session.rs`:342 | keep | kept |  |
| D1535 | `crates/engine/src/session.rs`:347 | keep | kept |  |
| D1536 | `crates/engine/src/session.rs`:350 | keep | kept |  |
| D1537 | `crates/engine/src/session.rs`:352 | stale | deleted; SQL Server actual plans in mssql/execution.rs use SET STATISTICS XML with no rollback, and mssql.rs states actual plans execute data changes as in SSMS, so 'engines roll back statements that can change data' is false for SQL Server. | /// Execute for runtime counters; engines roll back statements that can change data. |
| D1538 | `crates/engine/src/session.rs`:356 | keep | kept |  |
| D1539 | `crates/engine/src/session.rs`:359 | keep | kept |  |
| D1540 | `crates/engine/src/session.rs`:362 | keep | kept |  |
| D1541 | `crates/engine/src/session.rs`:364 | keep | kept |  |
| D1542 | `crates/engine/src/session.rs`:369 | keep | kept |  |
| D1543 | `crates/engine/src/session.rs`:371 | keep | kept |  |
| D1544 | `crates/engine/src/session.rs`:374-377 | keep | kept |  |
| D1545 | `crates/engine/src/session.rs`:384-396 | protected | kept (doctest or code example) |  |
| D1546 | `crates/engine/src/session.rs`:399-400 | keep | kept |  |
| D1547 | `crates/engine/src/session.rs`:426-427 | keep | kept |  |
| D1548 | `crates/engine/src/session.rs`:435-436 | keep | kept |  |
| D1549 | `crates/engine/src/session.rs`:448-450 | keep | kept |  |
| D1550 | `crates/engine/src/session.rs`:467-471 | keep | kept |  |
| D1551 | `crates/engine/src/session.rs`:484 | keep | kept |  |
| D1552 | `crates/engine/src/session/temporal.rs`:1-5 | keep | kept; trimmed, ticket DAT-87 (#71) | shortcut: four-digit years and ordinary clock times only, replace with date/time types when temporal arithmetic is needed; engines preserve infinity, BC dates, leap seconds, MySQL zero dates and duration-valued TIME as Value::Other instead of losing them. |
| D1553 | `crates/engine/src/session/temporal.rs`:7 | keep | kept |  |
| D1554 | `crates/engine/src/session/temporal.rs`:10 | keep | kept |  |
| D1555 | `crates/engine/src/session/temporal.rs`:22-23 | keep | kept |  |
| D1556 | `crates/engine/src/session/temporal.rs`:32 | keep | kept |  |
| D1557 | `crates/engine/src/spill.rs`:1-7 | keep | kept |  |
| D1558 | `crates/engine/src/spill.rs`:24 | keep | kept |  |
| D1559 | `crates/engine/src/spill.rs`:27 | keep | kept |  |
| D1560 | `crates/engine/src/spill.rs`:30 | keep | kept |  |
| D1561 | `crates/engine/src/spill.rs`:33 | tautology | deleted | /// Number of result columns. |
| D1562 | `crates/engine/src/spill.rs`:35 | tautology | deleted | /// Number of cells in the rejected row. |
| D1563 | `crates/engine/src/spill.rs`:38 | keep | kept |  |
| D1564 | `crates/engine/src/spill.rs`:41 | keep | kept |  |
| D1565 | `crates/engine/src/spill.rs`:44 | keep | kept |  |
| D1566 | `crates/engine/src/spill.rs`:47 | keep | kept |  |
| D1567 | `crates/engine/src/spill.rs`:81 | keep | kept |  |
| D1568 | `crates/engine/src/spill.rs`:88-89 | keep | kept |  |
| D1569 | `crates/engine/src/spill.rs`:110 | keep | kept |  |
| D1570 | `crates/engine/src/spill.rs`:117-119 | keep | kept |  |
| D1571 | `crates/engine/src/spill.rs`:175-176 | keep | kept |  |
| D1572 | `crates/engine/src/spill.rs`:182-183 | keep | kept |  |
| D1573 | `crates/engine/src/spill.rs`:196-198 | keep | kept |  |
| D1574 | `crates/engine/src/spill.rs`:220 | keep | kept |  |
| D1575 | `crates/engine/src/spill.rs`:227 | keep | kept |  |
| D1576 | `crates/engine/src/spill.rs`:232-233 | keep | kept |  |
| D1577 | `crates/engine/src/spill.rs`:239-241 | keep | kept |  |
| D1578 | `crates/engine/src/spill.rs`:247-248 | keep | kept |  |
| D1579 | `crates/engine/src/spill.rs`:253-254 | keep | kept |  |
| D1580 | `crates/engine/src/spill.rs`:259-261 | keep | kept |  |
| D1581 | `crates/engine/src/spill/encoding.rs`:1 | keep | kept |  |
| D1582 | `crates/engine/src/spill/encoding.rs`:8 | keep | kept |  |
| D1583 | `crates/engine/src/spill/encoding.rs`:77 | keep | kept |  |
| D1584 | `crates/engine/src/sql.rs`:1 | stale | deleted; sql.rs identifier and literal are also used by completion.rs, objects/mssql/scripting.rs, postgres.rs and session.rs use_database, so 'shared by exports and grid Save scripts' no longer describes its users, and 'SQL quoting' only repeats the module name. | //! SQL quoting shared by exports and grid Save scripts. |
| D1585 | `crates/engine/src/sql.rs`:6 | keep | kept |  |
| D1586 | `crates/engine/src/sql.rs`:35-36 | keep | kept; trimmed, rule in ADR 0004 | COLLATE takes the name bare; a bracketed name is a syntax error. |
| D1587 | `crates/engine/src/sql.rs`:45 | keep | kept |  |
| D1588 | `crates/engine/src/sql.rs`:48 | keep | kept |  |
| D1589 | `crates/engine/src/sql.rs`:51 | keep | kept |  |
| D1590 | `crates/engine/src/sql.rs`:56 | keep | kept |  |
| D1591 | `crates/engine/src/sql.rs`:99 | keep | kept |  |
| D1592 | `crates/engine/src/sql.rs`:108 | keep | kept |  |
| D1593 | `crates/engine/tests/connect.rs`:5-6 | keep | kept |  |
| D1594 | `crates/engine/tests/danger.rs`:1 | keep | kept |  |
| D1595 | `crates/engine/tests/spill.rs`:393-394 | tautology | deleted | /// Reads no longer share one file handle under the lock, so overlapping reads on several /// threads must each still get exactly their own rows. |
| D1596 | `crates/test-servers/src/lib.rs`:1 | keep | kept |  |
| D1597 | `crates/test-servers/src/mssql.rs`:1-4 | keep | kept |  |
| D1598 | `crates/test-servers/src/mssql.rs`:26 | keep | kept; converted from plain comment B289 in the first audit |  |
| D1599 | `crates/test-servers/src/mssql.rs`:29 | keep | kept; converted from plain comment B291 in the first audit |  |
| D1600 | `crates/test-servers/src/mssql.rs`:32 | decision | deleted; rule in ADR 0005 | /// Allow TCP, TLS and SSPI/login to finish under load, without an unlimited connection attempt. |
| D1601 | `crates/test-servers/src/mssql.rs`:35 | keep | kept |  |
| D1602 | `crates/test-servers/src/mssql.rs`:38 | keep | kept |  |
| D1603 | `crates/test-servers/src/mssql.rs`:41 | tautology | deleted | /// DBIDE_MSSQL did not contain a valid host and TCP port. |
| D1604 | `crates/test-servers/src/mssql.rs`:44 | keep | kept |  |
| D1605 | `crates/test-servers/src/mssql.rs`:47 | stale | deleted; test-servers/src/mssql.rs Mssql::start converts the tokio Runtime builder's io::Error into Error::Io with ?, so Io is not only a script read failure. | /// Reading a SQL script failed. |
| D1606 | `crates/test-servers/src/mssql.rs`:50 | stale | deleted; test-servers/src/mssql.rs Mssql::start also returns Error::Lock for a lock timeout or 'name is already owned' while creating, not only when cleanup cannot proceed. | /// The server refused an application lock, so cleanup cannot safely proceed. |
| D1607 | `crates/test-servers/src/mssql.rs`:53 | keep | kept |  |
| D1608 | `crates/test-servers/src/mssql.rs`:56 | tautology | deleted | /// A SQL client lock was poisoned by a panic. |
| D1609 | `crates/test-servers/src/mssql.rs`:61-65 | keep | kept |  |
| D1610 | `crates/test-servers/src/mssql.rs`:89-90 | keep | kept |  |
| D1611 | `crates/test-servers/src/mssql.rs`:172 | tautology | deleted | /// Configured SQL Server host. |
| D1612 | `crates/test-servers/src/mssql.rs`:177 | tautology | deleted | /// Configured SQL Server TCP port. |
| D1613 | `crates/test-servers/src/mssql.rs`:182 | keep | kept |  |
| D1614 | `crates/test-servers/src/mssql.rs`:187 | keep | kept |  |
| D1615 | `crates/test-servers/src/mssql.rs`:192 | keep | kept |  |
| D1616 | `crates/test-servers/src/mssql.rs`:197-200 | keep | kept |  |
| D1617 | `crates/test-servers/src/mssql.rs`:214 | keep | kept |  |
| D1618 | `crates/test-servers/src/mssql.rs`:327 | decision | deleted; rule in ADR 0005 | /// The DDL lock serializes harness creators; other clients may still lock model. |
| D1619 | `crates/test-servers/src/mssql.rs`:337 | keep | kept |  |
| D1620 | `crates/test-servers/src/mssql.rs`:492 | keep | kept |  |
| D1621 | `crates/test-servers/src/mssql.rs`:535 | keep | kept |  |
| D1622 | `crates/test-servers/src/mssql/wait.rs`:1 | keep | kept |  |
| D1623 | `crates/test-servers/src/mssql/wait.rs`:8 | decision | deleted; rule in ADR 0005 | /// DDL can exceed 30 seconds under concurrent load; allow two minutes per query and drain. |
| D1624 | `crates/test-servers/src/mssql/wait.rs`:10 | keep | kept; converted from plain comment B300 in the first audit |  |
| D1625 | `crates/test-servers/src/mssql/wait.rs`:12 | keep | kept; converted from plain comment B301 in the first audit |  |
| D1626 | `crates/test-servers/src/mssql/wait.rs`:15 | keep | kept |  |
| D1627 | `crates/test-servers/src/mssql/wait.rs`:37 | keep | kept |  |
| D1628 | `crates/test-servers/src/mssql/wait.rs`:46 | decision | deleted; rule in ADR 0005 | /// Application lock waits have a separate server budget; allow that result to arrive first. |
| D1629 | `crates/test-servers/src/mssql/wait.rs`:78 | decision | deleted; rule in ADR 0005 | /// Closing TLS must not retain the session-owned DDL lock indefinitely. |
| D1630 | `crates/test-servers/src/mysql.rs`:1-4 | keep | kept |  |
| D1631 | `crates/test-servers/src/mysql.rs`:21 | keep | kept |  |
| D1632 | `crates/test-servers/src/mysql.rs`:24 | keep | kept |  |
| D1633 | `crates/test-servers/src/mysql.rs`:27 | keep | kept |  |
| D1634 | `crates/test-servers/src/mysql.rs`:30 | keep | kept |  |
| D1635 | `crates/test-servers/src/mysql.rs`:33 | keep | kept |  |
| D1636 | `crates/test-servers/src/mysql.rs`:36 | tautology | deleted | /// Program whose exit status was unsuccessful. |
| D1637 | `crates/test-servers/src/mysql.rs`:38 | keep | kept |  |
| D1638 | `crates/test-servers/src/mysql.rs`:41 | keep | kept |  |
| D1639 | `crates/test-servers/src/mysql.rs`:63-64 | keep | kept |  |
| D1640 | `crates/test-servers/src/mysql.rs`:72-73 | keep | kept |  |
| D1641 | `crates/test-servers/src/mysql.rs`:98 | keep | kept |  |
| D1642 | `crates/test-servers/src/mysql.rs`:103 | keep | kept |  |
| D1643 | `crates/test-servers/src/mysql.rs`:108 | keep | kept |  |
| D1644 | `crates/test-servers/src/mysql.rs`:113 | keep | kept |  |
| D1645 | `crates/test-servers/src/mysql.rs`:118 | keep | kept |  |
| D1646 | `crates/test-servers/src/mysql.rs`:123 | keep | kept |  |
| D1647 | `crates/test-servers/src/mysql.rs`:128-129 | keep | kept |  |
| D1648 | `crates/test-servers/src/mysql.rs`:135-136 | keep | kept |  |
| D1649 | `crates/test-servers/src/postgres.rs`:1-4 | keep | kept |  |
| D1650 | `crates/test-servers/src/postgres.rs`:19 | keep | kept |  |
| D1651 | `crates/test-servers/src/postgres.rs`:22 | keep | kept |  |
| D1652 | `crates/test-servers/src/postgres.rs`:25 | keep | kept |  |
| D1653 | `crates/test-servers/src/postgres.rs`:28 | keep | kept |  |
| D1654 | `crates/test-servers/src/postgres.rs`:31 | keep | kept |  |
| D1655 | `crates/test-servers/src/postgres.rs`:34 | tautology | deleted | /// Program whose exit status was unsuccessful. |
| D1656 | `crates/test-servers/src/postgres.rs`:36 | keep | kept |  |
| D1657 | `crates/test-servers/src/postgres.rs`:39 | keep | kept |  |
| D1658 | `crates/test-servers/src/postgres.rs`:46 | keep | kept; converted from plain comment B310 in the first audit |  |
| D1659 | `crates/test-servers/src/postgres.rs`:49 | keep | kept; converted from plain comment B312 in the first audit |  |
| D1660 | `crates/test-servers/src/postgres.rs`:62-63 | keep | kept |  |
| D1661 | `crates/test-servers/src/postgres.rs`:71-72 | keep | kept |  |
| D1662 | `crates/test-servers/src/postgres.rs`:86-87 | keep | kept |  |
| D1663 | `crates/test-servers/src/postgres.rs`:111 | keep | kept |  |
| D1664 | `crates/test-servers/src/postgres.rs`:116 | keep | kept |  |
| D1665 | `crates/test-servers/src/postgres.rs`:121 | keep | kept |  |
| D1666 | `crates/test-servers/src/postgres.rs`:126 | keep | kept |  |
| D1667 | `crates/test-servers/src/postgres.rs`:131 | keep | kept |  |
| D1668 | `crates/test-servers/src/postgres.rs`:136 | keep | kept |  |
| D1669 | `crates/test-servers/src/postgres.rs`:141-142 | keep | kept |  |
| D1670 | `crates/test-servers/src/postgres.rs`:148-149 | keep | kept |  |
| D1671 | `crates/test-servers/src/postgres.rs`:180 | keep | kept; converted from plain comment B317 in the first audit |  |
| D1672 | `crates/test-servers/src/postgres.rs`:273 | keep | kept; converted from plain comment B319 in the first audit |  |
| D1673 | `crates/test-servers/src/postgres.rs`:335 | keep | kept; converted from plain comment B323 in the first audit |  |
| D1674 | `crates/test-servers/tests/mssql.rs`:11 | keep | kept; converted from plain comment B325 in the first audit |  |
| D1675 | `crates/test-servers/tests/mssql.rs`:13 | keep | kept; converted from plain comment B326 in the first audit |  |
| D1676 | `crates/test-servers/tests/mssql.rs`:15 | keep | kept; converted from plain comment B327 in the first audit |  |
