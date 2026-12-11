# Usage

Every action in full. The rule behind each key is in [`shortcuts.md`](shortcuts.md); `?` shows the same list in the app.

| Key | Action |
|-----|--------|
| `j` / `k` (or arrows) | move selection |
| `g` / `G`, `Home` / `End` | first / last item |
| `PgUp` / `PgDn`, `ctrl-u` / `ctrl-d` | half page up / down |
| `ctrl-f` / `ctrl-b` | full page up / down |
| `h` | collapse / jump to parent |
| `/` | **fuzzy-search** the rows on screen by name (repositories, worktrees, shells; smartcase): space-separated terms, all required in any order, each a word or its letters in order — `kube iot` finds `kubectl -n iot-geodata`. The cursor follows the best match as you type, `Enter` keeps it, `Esc` returns to where you were. An empty `/` + `Enter` repeats the last search |
| `n` / `N` | after a search: next / previous match, wrapping. `Esc` ends the search |
| `y` | **copy the path** of the selected repository or worktree (a shell row gives its worktree's) into the tmux buffer and, through tmux (3.2+), the terminal clipboard, plus a clipboard helper (`pbcopy`, `clip.exe`, `wl-copy`, `xclip`) — for handing a path to an agent. After `v`, every selected row's path, one per line. The taken rows flash |
| `l` / `Enter` | expand, or **enter** the selected shell's docked pane (a one-shell worktree goes straight in — see [the folded row](ui.md)). Simply moving onto a shell already docks it; `Enter` is what puts the cursor there. On a **repository** row it only expands or collapses |
| `w` | new worktree (git worktree + branch + agent shell) — a prompt asks for the name and shows the **base branch** it will be cut from: the branch the repository's main checkout is on, unless `worktrees.base_branch` (or a per-repository override) names one. A second field says which **agent** the worktree's shells run, prefilled with the repository's own (`[defaults].agent`, unless the repository overrides it): `Tab` moves onto it, `↑`/`↓` walk the configured `[[agents]]` presets, and anything else typed there is taken as the command itself. So a name and `Enter` is still the whole flow, and `codex` beside a `claude` repository costs one `Tab` |
| `a` | add a shell to the selected worktree — a picker asks what it runs: the worktree's own agent command first (the one it was created with, else the repository's; `Enter` takes it), then the other configured `[[agents]]` presets, then a **plain shell** that just drops you at your own `$SHELL` prompt with nothing sent to it (`j`/`k` moves, `1`-`9` pick directly, `Esc` closes). Anything else you want to run, you type in that plain shell. On a **repository** row, `a` starts (or enters) the repository's own inline shell — no picker |
| `p` | **pull** the selected repository's checkout from its upstream (`git pull --rebase`; any row of it); the sync spinner turns while it runs and the result is a toast. Offered in the bar only when the checkout is behind; the key always pulls |
| `P` | **push** the selected repository's checkout to its upstream (any row of it); same spinner and toast. Offered in the bar only when there are commits to push; the key always pushes |
| `m` | **predefined messages** for the selected shell (or a one-shell worktree's row) — a modal of configured presets, each listed in full with its `<base_branch>`-style tokens already resolved (`j`/`k` moves, `Enter` sends, `1`-`9` send directly, `Esc` closes) |
| `t` | **repository todo pad** — a scratch pad for the next steps you cannot start yet ("rebase the API worktree once the schema lands"). One per repository, shared by its worktrees: on any row of a repository, `t` opens that repository's pad. It splits off the bottom of the tree's column and takes half of it while you type, so neither the tree above nor the preview — or the docked agent — beside it is covered. `Esc` saves and hands the keyboard back to the tree, leaving the note on screen collapsed to its own height (five lines of text, a five-line panel; never more than the open half) and following the selection from repository to repository; an emptied pad takes the panel away with it. `ctrl-s` saves without leaving, and `ctrl-e` hands the file to your `$EDITOR` in a tmux window of its own — closing the editor reads it back in. Parked as plain text in `$XDG_STATE_HOME/wingmux/todos/<escaped repository path>.md` (yours to edit with `$EDITOR` too) |
| `T` | **global todo pad** — the same panel, one pad for the whole machine, for notes written about one repository and needed while looking at another. Stored in `$XDG_STATE_HOME/wingmux/todo.md`. The parked panel shows whichever pad was opened last |
| `d` | on a worktree: delete it (kills windows, removes worktree; `f` = force when dirty or locked). On a shell row: close that shell (kills its window only — the worktree and its other shells stay). On a repository row: close its inline shell |
| `x` | mark the worktree **obsolete** (a shell row marks its worktree): a dead end you keep for reading until you delete it. The row draws the obsolete glyph, its name is dimmed and struck through, its status is dropped and it sinks below the repository's other worktrees. Nothing changes in git. `x` again revives it; over a `v` selection it marks every worktree in it |
| `r` | refresh — reconcile state against reality |
| `f` | **fetch** the selected repository's upstream, from any of its rows. The repository row shows `↑ahead ↓behind` against it; each repository is also fetched once at startup (`[sync].fetch_on_startup`) and again when one of its worktrees is created or deleted |
| `.` | **hide** the selected repository: it folds, with its worktrees and shells, into a muted `N hidden` row at the bottom of the tree. `Enter` on that row lists them; `.` on one unhides it. While folded the row names the most urgent status it hides (`1 waiting`). `v` on a repository row starts a selection of repositories only, and `.` hides them all. Hidden repositories are not fetched at startup; the repository you started inside cannot be hidden. Kept in the state file by path. In the folder view `.` on a folder hides every repository in it, including ones that appear later |
| `` ` `` | **folder view** — switch between the flat list and the repositories grouped by folder. Folders without repositories have no row, and a folder holding only one folder is merged with it (`a/b/c`). Hides carry over between the views; the choice is kept in the state file |
| `R` | **reset the layout** — the dashboard's strip, every agent window and every holder back to their default proportions, after a stray drag or `resize-pane` pulled them out of shape. Nothing is undocked |
| `?` | help overlay (grouped, scrollable: `j`/`k`, `PgUp`/`PgDn`) |
| `q` / `ctrl-c` | quit (ctrl-c works from any state); `Esc` never quits |
| `Esc` / `q` / `Enter` (startup) | dismiss the startup diagnostics overlay (shown when config problems were dropped at load) |

Mouse: click a row selects, double-click opens (same as `Enter`), the wheel
scrolls the **preview** (never the tree), statusbar entries are clickable, and
clicking outside an overlay dismisses it.

**Docking**: the pane beside the tree is the agent's own tmux pane, swapped
in — not a rendering of it. Moving the cursor onto a shell docks it without
taking your keyboard along, so the next `j` is still a `j`; `Enter` puts the
cursor *in* the pane. A new worktree is entered for you once its agent
launches, unless you pressed a key or clicked in the meantime. From there everything is tmux's own binding and
deliberately unbound here: moving between the panes (`<prefix> + ←` / `→` /
`o` / `;`), scrolling and searching the scrollback, selecting and copying,
zooming (`<prefix> + z`) and resizing. None of the agent's own keys —
`1`/`2`/`3`, typing, image paste — is intercepted on the way in.

Run a second dashboard in another folder and the two share the tmux server:
a shell one has docked shows in the other as `leased` and previews instead,
and `Enter` takes it, telling both sides.
