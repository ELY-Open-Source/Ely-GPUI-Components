# Review log

| Item | Round | Verdict | Notes |
|------|-------|---------|-------|
| T00 | 1 | FAIL | capture swallowed errors; root not focused; raw px sizes; gallery copy; tag conflict |
| T00 | 2 | FAIL | AGENTS.md called `border_1` a rem helper |
| T00 | 3 | PASS | |
| T01 | 1 | FAIL | img loading needs an id; radii lost; focus loop cap; tooltip geometry literals |
| T01 | 2 | FAIL | Cover painted outside the box once the clip was removed |
| T01 | 3 | FAIL | two-line doc comment; fixed after the cap, verified by scan, no fourth review |
| T02 | 1 | FAIL | stale selection; strftime and zone fallbacks; \\text flattening; probes missed targets; ellipsis overflow; u64 precision; caret sizes; LineClamp copy; 500-line wording |
| T02 | 2 | PASS | |
| T03 | 1 | FAIL | restore kept cached split and float state; drags lacked an owner; weights unchecked; pane id overflow broke atomic restore; sticky copy escaped the clip; wheel propagated past the viewport; drawer pull lost the pointer; no top dock; grip sizes raw |
| T03 | 2 | FAIL | closing a pane made NaN or infinite weights; drag ghost text black in dark |
| T03 | 3 | FAIL | even split of a denormal weight underflowed; fixed after the cap by normalizing on close and split, verified by tests and capture, no fourth review |
| T04 | 1 | FAIL | system close skipped TitleBar::on_close; hosted windows had no Tab scope; switcher lost Tab to an ancestor, dropped focus on close, kept a stale index |
| T04 | 2 | FAIL | a removed on_close kept blocking the system close; switcher keys bubbled past it |
| T04 | 3 | PASS | |
| T05 | 1 | FAIL | hold task kept its state alive; a third click wedged the done state; border_1 undid the group seam |
| T05 | 2 | FAIL | AGENTS.md said no window is found by scanning; popups are |
| T05 | 3 | PASS | |
| T06a | 1 | FAIL | twin ids in clear and eye buttons; text fields not Tab stops; IME undo; stepping from a stale value; mask literals re-read as input; undo while disabled; Down past the last line; clamp before rounding; stuck mention dismissal; NaN swallowed by min and max |
| T06a | 2 | FAIL | float error in rounded bounds; composition commit skipped filter and length; a typed leading literal was eaten; PIN select-all collapsed; stepper state read the old value |
| T06a | 3 | FAIL | a mask diff misread a select-all replacement; grid tolerance too wide for large numbers; fixed after the cap by fitting masks inside `TextInput` with the exact edit, and a float-error tolerance; verified by tests and capture, no fourth review |
| T06b | 1 | FAIL | kept highlight and cascade trail went out of bounds; keyboard click reclosed MultiSelect and Cascader; disabled rows committed by keyboard; Combobox hid its owner's value; a disabled chosen radio left no Tab stop; a disabled Rating took arrows |
| T06b | 2 | FAIL | a free Combobox cleared the text it mounted with |
| T06b | 3 | PASS | |
| T06c | 1 | FAIL | range preview reseeded the month; disabled pickers still committed; month buttons left the cursor; hour column scrolled before layout; `*/1` day fields were not wildcards; next(0) ran on; clock fell back to UTC; zone offsets went stale; "never runs" overclaimed |
| T06c | 2 | FAIL | the description of an unstarred full day field ignored the OR rule |
| T06c | 3 | PASS | |
| T06d | 1 | FAIL | a zero-size checker hung the paint loop; a dragged stop lost its grip after passing another; `opacity(1.0)` kept alpha, so opaque pickers stayed see-through; inset thumbs drifted from the drawn gradients; swatch fills and checkers crossed rounded corners; the thumb ring was a literal white |
| T06d | 2 | PASS | |
| T06e | 1 | PASS | |
| T06f | 1 | FAIL | a stroke lost the move that started the drag and its release point; language codes were not searchable though the gallery said so; emoji search compared a lowercase query with mixed-case names |
| T06f | 2 | PASS | |
| T06g | 1 | FAIL | form errors shared one animation id, so a later error skipped its entrance; the demo left links out of its saved snapshot; the demo let a lone @ pass as an email |
| T06g | 2 | FAIL | a field's error still keyed its entrance by the label, so twin labels in one form shared it |
| T06g | 3 | PASS | |
| T07a | 1 | FAIL | editor tabs keyed their scroll on the count of changes: a far tab chosen at mount stayed off screen, and after one change every redraw pulled a manual scroll back |
| T07a | 2 | FAIL | in a hidden or zero-width strip the follow asked for a frame on every render, 126 redraws in 2 s |
| T07a | 3 | FAIL | AGENTS.md said the test platform gives text no width; it gives each character a fixed advance (fixed after the cap) |
| T07b | 1 | FAIL | an open navigation menu kept entry and link indexes past lists that shrank, and disabled links still fired by click or Enter |
| T07b | 2 | PASS | |
| T07c | 1 | FAIL | SearchPalette let a disabled result run on Enter, and the palette tests compiled without test-support |
| T07c | 2 | PASS | |
| T08a | 1 | FAIL | a marked row the owner removed panicked on Enter, the trigger's second click skipped give_back, Enter and Space reached parents on press, the harness never released keys so scripted picks failed, and the menus copy said key hints run rows |
| T08a | 2 | FAIL | Ctrl-Enter and Shift-Space reached keys() on press and picked at once |
| T08a | 3 | PASS | |
| T08b | 1 | FAIL | a shrinking pie kept a mark past its end, a hub press lost focus, pie confirm keys bubbled and modified releases picked, an open dropdown stayed put when its host moved, clearing the filter kept the old mark, and the ring sat half a slice off its hub |
| T08b | 2 | FAIL | the pie's opening right click let a root FocusScope take focus before take_focus recorded it |
| T08b | 3 | PASS | |
| T09a | 1 | FAIL | dialog buttons closed through the owner and skipped give_back, popover and hover panels let presses through, and the popover guessed its height |
| T09a | 2 | FAIL | the prompt's Enter release ran from anywhere in the dialog, so Enter on Cancel submitted and on Submit sent twice |
| T09a | 3 | PASS | |
| T09b | 1 | FAIL | the lightbox photo was cropped, the toolbar kept last frame's anchor, Escape missed a spotlight whose target held focus, a disabled Next dropped focus, and a dead arrow's press closed the lightbox |
| T09b | 2 | FAIL | Enter on a focused Back that returned the tour to its first step removed the button and lost focus, so the arrows stopped |
| T09b | 3 | FAIL | Left from a focused Back also removed it and lost focus; take_focus now takes focus back whenever the focused element leaves the tree (fixed after the cap) |
| T10a | 1 | FAIL | a second press on a leaving toast's Undo ran it again, EmptyState's prose width was a literal, and two gallery callouts described behavior the code lacks |
| T10a | 2 | FAIL | a gallery callout said reduced motion settles every animation, but the undo line keeps its real time |
| T10a | 3 | PASS | |
| T10b | 1 | FAIL | the state view's prose and detail widths were literals again, and pad put zeros ahead of a minus sign |
| T10b | 2 | FAIL | the error chain did not wrap inside its narrowed box, and ConnectionStatus's doc said OfflineIndicator shows only while offline |
| T10b | 3 | FAIL | a wrapped body did not push the actions down; the prose is now a plain block, and a test compares a short and a long body's height (fixed after the cap) |
| T11a | 1 | FAIL | the shimmer band crossed the container's rounded corners, and the skeleton card's picture height was a literal |
| T11a | 2 | FAIL | a rounded_full shimmer used the raw 9999px radius, so the band's path left the box |
| T11a | 3 | PASS | |
| T11b | 1 | FAIL | the sweeping bar grew in a tall flex column, the overlay's veil ignored rounded corners, the fail demo could not start a load, and two UploadList docs said more than the rows show |
| T11b | 2 | PASS | |
| T11c | 1 | FAIL | a drag kept a stale row index and panicked when the list shrank, a move changed each row's animation id and rebuilt its state, and repeated demo tags shared a key |
| T11c | 2 | FAIL | a row first seen hidden drew open and asked for no frame, so it lingered until something else redrew |
| T11c | 3 | PASS | |
| T11d | 1 | FAIL | the ripple drew inverted columns in a cut corner, motes crossed rounded corners, a narrow marquee jumped, confetti burst on a falling count, and the Lottie note misread velato |
| T11d | 2 | FAIL | Marquee's doc still said its content is drawn twice |
| T11d | 3 | PASS | |
| T12a | 1 | FAIL | the avatar upload took HEIC, which gpui cannot decode, an accent badge's dot matched its fill, and a square avatar's upload veil stayed round |
| T12a | 2 | PASS | |
| T12b | 1 | FAIL | the gpui test module compiled without test-support, and a long description value overflowed a narrow column |
| T12b | 2 | PASS | |
| T12c | 1 | FAIL | the gallery kept an open index past a shrunk list, and the lightbox asserted on it |
| T12c | 2 | FAIL | emptying the list removed the open lightbox without handing focus back |
| T12c | 3 | PASS | |
| T12d | 1 | FAIL | Code 128 took a set-switch character, a usage bar's float sum tripped its assert, and a dense QR floored its modules to nothing |
| T12d | 2 | PASS | |
| T13a | 1 | FAIL | Down and Cmd-A picked disabled rows, and Enter opened them |
| T13a | 2 | PASS | |
| T13b | 1 | FAIL | Down stuck on a loading row and never reached the nodes past it |
| T13b | 2 | PASS | |
| T13c | 1 | FAIL | the cursor kept its index through a re-sort, so Enter opened another file |
| T13c | 2 | PASS | |
| T14a | 1 | FAIL | numbers and words compared out of order in a mixed column, and the sort panicked |
| T14a | 2 | PASS | |
| T14b | 1 | FAIL | a removed filter rule left its typing to the next rule, and two sort rows could take one column |
| T14b | 2 | PASS | |
| T14c | 1 | FAIL | a shrunk grid kept its cursor outside, long column letters overflowed, presses landed in merged cells, Tab left the grid, and ranges counted text and blanks |
| T14c | 2 | FAIL | Tab stepped into a merge's hidden cells |
| T14c | 3 | PASS | |
| T15a | 1 | FAIL | an empty chart's SVG export panicked, and a huge flat domain looped forever making ticks |
| T15a | 2 | PASS | |
| T15b | 1 | FAIL | a pointed part outlived shrinking data, an empty heatmap made up a cell, a negative total flipped its bar, and a sunburst child filled its parent's arc |
| T15b | 2 | PASS | |
| T15c | 1 | FAIL | eight charts kept a pointed part past their data, and the Gantt today line ran past the timeline |
| T15c | 2 | PASS | |
| T16a | 1 | FAIL | an unknown system zone read as UTC, the view window kept its span when data shrank, and the volume profile dropped narrow and flat candles |
| T16a | 2 | FAIL | synced charts moved their shared window once per chart for one append |
| T16a | 3 | FAIL | a lagging synced chart moved the shared window again on every redraw; fixed after the cap by tracking each chart's own count, verified by a red-green test, no fourth review |
| T16b | 1 | FAIL | Fibonacci labels spilled out of their pane |
| T16b | 2 | FAIL | Fibonacci labels still ran past the price pane's top |
| T16b | 3 | PASS | |
| T16c | 1 | FAIL | the DOM ladder lost its tick's decimals, and the tape flashed only once |
| T16c | 2 | FAIL | ladder prices lost places their tick needed |
| T16c | 3 | FAIL | a step under 1e-10 showed no places; fixed after the cap by keeping places by magnitude, verified by a red-green test, no fourth review |
| T16d | 1 | FAIL | typed numbers reached the ticket only on blur, so a press sent the old value |
| T16d | 2 | PASS | |
| T16e | 1 | FAIL | a smaller loss than expected read as a miss |
| T16e | 2 | PASS | |
| T17a | 1 | FAIL | hidden numbers crashed the gutter; an edit with nothing to change tripped an assert; a read-only editor moved its caret and undid; a hint past a multi-line ghost fell off its row; the newest cursor lost the lead on merge; a slow composition left its pinyin in undo; gpui tests broke a featureless test build |
| T17a | 2 | FAIL | a selection touching the newest caret took the lead; a composition cleared to nothing stayed open and kept later edits out of undo |
| T17a | 3 | PASS | |
| T17b | 1 | FAIL | two calls of one name shared a tree key; references counted lines, not matches |
| T17b | 2 | PASS | |
| T17c | 1 | FAIL | a match on trailing spaces ran past its trimmed line; `**/` needed a folder |
| T17c | 2 | PASS | |
| T17d | 1 | FAIL | a path match marked a project name mid-character; pin and remove also opened the row; number settings showed no places |
| T17d | 2 | PASS | |
| T17e | 1 | PASS | |
| T18 | 1 | FAIL | a missing folder ran in the app's own; combining marks dropped; Tab skipped the terminal; its wheel scrolled the page too; clear kept find matches; New bash reused the old shell; the dark script typed into the replay |
| T18 | 2 | FAIL | a folder it could not enter still started the shell elsewhere; links read cluster cells as spaces |
| T18 | 3 | PASS | |
| T19 | 1 | FAIL | a merge rewrote line endings and added a last newline; the split view numbered its right side from the old file; an empty side started its hunk a line late; the subject counter covered long subjects; clipped code rows had no line height |
| T19 | 2 | FAIL | a lone return split lines for similar but not for regions, so a change was lost; taking both sides added a newline to an empty side |
| T19 | 3 | PASS | |
| T20 | 1 | FAIL | the demo picked past memory's end; an empty gutter had no height to press; a breakpoint's box also opened it; zoomed ticks lost their places; docs promised bound keys and batch actions |
| T20 | 2 | PASS | |
| T21a | 1 | FAIL | Enter kept a selection; undo of a split left focus on a gone field; italic inside bold ate the bold; keys went into merged cells; undo kept a changed kind's highlighter |
| T21a | 2 | FAIL | undo of typing lost the selection it replaced; Up from below a table landed in a hidden merged cell |
| T21a | 3 | FAIL | undo after a delete or a paste lost the selection they replaced; fixed after the cap by recording the replaced selection where every TextInput edit passes, verified by a red-green test, no fourth review |
| T21b | 1 | FAIL | a page zoomed wider than the view sat past its left edge; a new hit at the same index kept the old page in view; a hit current from the first frame only scrolled its page to the top; the chapter list did not scroll; Escape could not leave zen turned on from a button |
| T21c | 1 | FAIL | the gallery's page properties dropped a new due date and tags |
| T21b | 2 | PASS | |
| T21c | 2 | PASS | |
| T22 | 1 | FAIL | a remote cursor scrolled out sideways still drew its flag; presence avatars showed no focus ring; the access list hid roles it could not change; status dots used a fixed size |
| T22 | 2 | PASS | |
| T23a | 1 | FAIL | a long message of yours overflowed a narrow column; pictures and video sized to the theme, not their column; a finished stream kept revealing; avatar pictures from the web were read as files; the list stayed away after it fit again; the reasoning toggle had no Tab stop; a link's thumbnail lost its corners |
| T23a | 2 | PASS | |
| T23b | 1 | FAIL | source cards and web results with a handler were no Tab stops; in a narrow column the sources row and a passage's header ran past their edge |
| T23b | 2 | FAIL | the gallery's narrow passage built a vec of one range, which clippy refuses, so the checks failed |
| T23b | 3 | PASS | |
| T23c | 1 | FAIL | suggestion arrows landed on disabled rows and left the cursor out of view; a dot ended a file mention; the drop veil never showed, since gpui styles a drag-over only on an element with a hitbox; a parameter's places came from its step alone; the gallery's prompt menu and Reset only logged |
| T23c | 2 | FAIL | a slash inside a path read as a new trigger, closing the file suggestions; a list whose first rows were disabled opened with its cursor out of view |
| T23c | 3 | PASS | |
| T23d | 1 | FAIL | the list grouped days in a silent UTC fallback when the system zone was unknown; Combobox and MultiSelect opened a long list at its top, away from the choice |
| T23d | 2 | PASS | |
| T23e | 1 | PASS | |
| T24a | 1 | FAIL | tall arguments pushed the approval dialog's title and buttons off screen; a long tool name in a narrow column pushed the time and chevron out of the card; the dark capture closed the card the light one opened |
| T24a | 2 | FAIL | a dialog body's children shrank to the capped column instead of scrolling: a 2000px body drew at 860px and a scroll moved nothing |
| T24a | 3 | PASS | |
| T24b | 1 | FAIL | a task of one step crashed at render: its bar asked for one segment, and a segmented bar needs two |
| T24b | 2 | PASS | |
| T24c | 1 | FAIL | at 280px the path vanished and Accept all drew outside the box; the diff's fold rows took presses but no Tab |
| T24c | 2 | PASS | |
| T24d | 1 | FAIL | at 280px eight thumbnails ran past the browser card; the artifact panel lost its title and its controls ran out of the box |
| T24d | 2 | FAIL | Tab to a later thumbnail left the strip where it was, the focused frame and its ring clipped |
| T24d | 3 | FAIL | reviewed by Claude Fable 5.1 max after codex ran out of quota: the shown thumbnail wore the focus color, so focus and choice looked alike; frames were forced to 16:10 and cropped, and a pointer's share missed its target. Fixed after the cap: the shown frame takes accent, and BrowserPreview and ComputerUseViewer take the host's ratio (test a_screen_takes_its_pictures_shape); no fourth review |
| T24e | 1 | FAIL | cpu() clamped a share past 1 in silence; the registry's grouping by source had no test |
| T24e | 2 | PASS | |
| T24f | 1 | FAIL | Tab to a sortable header past a narrow table's edge left it out of view; a virtualized table still drew past its box at 280px |
| T24f | 2 | PASS | |
| T25a | 1 | FAIL | Cmd-Enter generated only while a text field held focus; the form set no key context of its own |
| T25a | 2 | PASS | |
| T25b | 1 | FAIL | a done result with nothing to open still took focus on a press and drew a ring the keys could not reach |
| T25b | 2 | PASS | |
| T25c | 1 | FAIL | a canvas with no handlers still took Tab, the pen and the ring; strokes from the host went unchecked |
| T25c | 2 | PASS | |
| T25d | 1 | FAIL | the timeline's strip never scrolled, its child stretched to the box; a focused shot past the edge stayed hidden; many voice tags ran past a 280px row |
| T25d | 2 | PASS | |
| T25e | 1 | FAIL | a description row never wrapped, so a 280px model card broke its facts mid-word; the fine-tune bar's share had no test |
| T25e | 2 | PASS | |
| T25f | 1 | FAIL | a drag on the turned embedding froze past the plot's edge; which version a diff sets against, and its heading, had no test |
| T25f | 2 | PASS | |
| T26a | 1 | FAIL | the viewer's picture had no id, so an animated picture never left its first frame |
| T26a | 2 | PASS | |
| T26b | 1 | FAIL | a shaped crop's corner ignored the pointer's move up or down |
| T26b | 2 | PASS | |
| T26c | 1 | FAIL | the caption faded with the controls; Space on a focused bar button acted twice; Command letters fired the player and the strip; a long caption, cue words and the scrubber's tip ran past their boxes at 280px |
| T26c | 2 | FAIL | the bar's fade restarted an animation id per rest and wake, which rebuilt the scrubber's drag, hover and focus under it |
| T26c | 3 | PASS | |
| T26d | 1 | FAIL | the playlist's keys started from the first row, not the song under way; the waveform's bar fit sat untested in paint |
| T26d | 2 | PASS | |
| T26e | 1 | FAIL | an option list had no width limit, so a long device name ran it past the window |
| T26e | 2 | PASS | |
| T27a | 1 | FAIL | a tile's long name leaned on gpui's line_clamp, which cut its second line at both ends and lost the extension |
| T27a | 2 | PASS | |
| T27b | 1 | FAIL | the listing's fixed columns left no room for names at 280px; a column keyed by its depth handed its cursor to the next folder there |
| T27b | 2 | PASS | |
| T27c | 1 | FAIL | recent and found files were keyed by their place, so the cursor left a file an open moved |
| T27c | 2 | PASS | |
| T27d | 1 | FAIL | a press on a finished download's Show button also opened the file through its row |
| T27d | 2 | PASS | |
| T28a | 1 | PASS | |
| T28b | 1 | PASS | |
| T28c | 1 | PASS | |
| T28d | 1 | PASS | |
| T28e | 1 | FAIL | a GIF focused past the fold stayed out of view |
| T28e | 2 | PASS | |
| T29a | 1 | FAIL | Space on a focused star also toggled the list's selection |
| T29a | 2 | PASS | |
| T29b | 1 | FAIL | a folded message lost focus as it opened; a long name beside a long date ran past a 280px fold |
| T29b | 2 | PASS | |
| T29c | 1 | FAIL | a long chip ran past its tag field at 280px |
| T29c | 2 | PASS | |
| T29d | 1 | FAIL | the time dialog's rule for a time ahead of now had no test; its test found that a picker opened in a dialog panicked on a deferred draw inside another |
| T29d | 2 | FAIL | a raise inside a raise took its place in the queue as its namespace, so one appearing before it rebuilt its state and dropped its focus |
| T29d | 3 | PASS | |
| T30a | 1 | PASS | |
| T30b | 1 | FAIL | the week and day views froze the line at now and today: the moment read once went down as given and turned the ticker off |
| T30b | 2 | PASS | |
| T30c | 1 | PASS | |
| T30d | 1 | FAIL | a chosen day outlived the owner's days, and the next render panicked |
| T30d | 2 | PASS | |
| T31a | 1 | PASS | |
| T31b | 1 | FAIL | a focused card past the board's fold stayed out of view; left and right steps that keep a card's place went untested |
| T31b | 2 | PASS | |
| T31c | 1 | FAIL | a roadmap bar's end and the workload bar's cap went untested |
| T31c | 2 | PASS | |
| T31d | 1 | FAIL | a focused segment past the strip's fold stayed hidden; the tracker lost focus as Start and Stop swapped; Stop and Skip went untested; percent did not refuse content |
| T31d | 2 | PASS | |
| T32a | 1 | FAIL | the plain wheel panned against every scroll box; the handlers panned from the render's viewport, so events within a frame overwrote each other; the fit's cap at one went untested |
| T32a | 2 | PASS | |
| T32b | 1 | FAIL | handles drawn for a multi-selection fell through to a marquee; the palette ran past a 280px box; an open pen path outlived the tool |
| T32b | 2 | PASS | |
| T32c | 1 | PASS | |
| T32d | 1 | FAIL | Tab in a mind map's rename field added a topic; the replaced wire, the connector released on its own shape and a deleted shape's links went untested |
| T32d | 2 | FAIL | Enter or Escape in a canvas field handed focus nowhere, so the map's and the layer's keys went dead until the next press |
| T32d | 3 | PASS | |
| T33a | 1 | FAIL | the plan, the Redis browser and the structure editor drew past a 280px box; the form's rules and a row button's press went untested |
| T33a | 2 | FAIL | the structure editor's cells kept the narrow box's first measure, and its Tab stops past the sideways fold stayed out of view |
| T33a | 3 | PASS | |
| T33b | 1 | FAIL | YAML lists at their key's indent and quoted `#` misread; a long note hid the key at 280px; XML text paths counted from 0 and entities stayed raw; odd-key paths and Format at rest untested |
| T33b | 2 | FAIL | quoted YAML scalars kept their escapes and single-quoted keys their quotes; the comment scanner's escape and after-a-space rules untested |
| T33b | 3 | FAIL | five escape arms untested and a quoted key holding `: ` split inside its quotes; both fixed after the last round with tests that go red on each mutation, no fourth round |
| T33c | 1 | FAIL | the socket log stayed at its top; a revealed secret stayed open across environments; the collection drew drags it never moved; the builder's refill, Send's rest and Bearer, the indented body, the eye and a field's pick path untested |
| T33c | 2 | FAIL | where an Inside drop lands in a folder that holds something went untested |
| T33c | 3 | PASS | |
| T33d | 1 | FAIL | text fields never painted a highlight's wash; a tile's value ran past 280px; a stray + read as a hex digit; the WCAG thresholds, an exit's badge, a stopped row's load and the meter's clamp untested |
| T33d | 2 | PASS | |
| T34 | 1 | FAIL | a focused tile's Left and Right, and the guard that leaves arrows to a focused control inside a card, untested |
| T34 | 2 | PASS | |
| T35 | 1 | FAIL | a row's control kept its full width past a 280px box; a notice's name shrank to nothing; privacy, notices and startup dropped edits with no handler; Apply's and the reset's rest and a box turned off untested |
| T35 | 2 | FAIL | an accent picker of nine or more presets still ran past a 280px box |
| T35 | 3 | PASS | |
| T36a | 1 | FAIL | Sign in waiting for a password and resting while busy, Create account waiting for a name, the other providers resting, and Send again resting while busy untested |
| T36a | 2 | PASS | |
| T36b | 1 | FAIL | a long key name hid its ends at 280px; the secret and ends skipped typography::literal; this device's place first and the name clearing after Create untested |
| T36b | 2 | PASS | |
| T36c | 1 | FAIL | a long quota name pushed its count past 280px; a month past 12 read as passed; the Amex shape, the address clearing, the clamped share and the paywall's benefits untested |
| T36c | 2 | PASS | |
| T37a | 1 | FAIL | the wizard's Next and Back dropped focus as the flow turned; Got it stranded focus on a closed tip; the words read and the bar's share untested apart from their selectors |
| T37a | 2 | PASS | |
| T37b | 1 | FAIL | the help panel's rows were bare Tab stops, not a list the keyboard walks; a long support address drew past 280px |
| T37b | 2 | PASS | |
| T38a | 1 | FAIL | the resize grip and edge handles hung half outside the box; the edges' sides, a free turn and a band with Shift untested |
| T38a | 2 | PASS | |
| T38b | 1 | PASS | |
| T39a | 1 | FAIL | a larger text size cut the density strip at 280px; ten palette colors had no name; the density and sliders untested |
| T39a | 2 | FAIL | segments split the strip equally and cut a longer label; the thumb lost its padding's height |
| T39a | 3 | PASS | |
| T39b | 1 | FAIL | a long theme name pushed its badge past 280px; four-digit colors refused the theme |
| T39b | 2 | PASS | |
| T39c | 1 | FAIL | Windows caption buttons took their row's height; a long Windows title pushed the buttons past the bar |
| T39c | 2 | FAIL | an untitled Windows bar lost its spacer; a centered title ran under the Linux buttons; caption buttons ignored the window's rem |
| T39c | 3 | PASS | |
| T40a | 1 | FAIL | a wrapped right-to-left line came out garbled, since gpui wraps glyphs in drawn order; a Hebrew minus sat right of its digits; two dates claimed CLDR's short year; two catalog guards untested |
| T40a | 2 | FAIL | a Hebrew line that opened with a signed number laid out left to right, since gpui sets no paragraph direction |
| T40a | 3 | PASS | |
| T40b | 1 | FAIL | the gallery's blocked note could not wrap, so the a11y note ran past its column and lost its dot; a check between rounds failed on the reviewer's mutant left in the shared target, so reviewers now build in their own |
| T40b | 2 | PASS | |
| T41a | 1 | FAIL | off-view pins took Tab and Enter; closing the popup stranded focus at the root; a tile that failed to load logged nothing; a tall popup ran past the map and under the zoom buttons |
| T41a | 2 | FAIL | a focused pin that panned out of view lost its handle, so focus fell to the root; the popup's height cap and scrolling body untested |
| T41a | 3 | PASS | |
| T41b | 1 | FAIL | the code held, but four cluster claims had no test of the item's own: a pan keeping a group, an off-view cluster out of Tab, a folded pin's hand-off, members far apart shown whole |
| T41b | 2 | PASS | |
| T41c | 1 | FAIL | a choropleth's points and lines drew in the page color; the legend covered the attribution under 332px; WorldMap's keying, credit and XK untested; a key given twice kept the last |
| T41c | 2 | PASS | |
| T42a | 1 | FAIL | Enter on Reset disabled it and stranded focus at the root; the tickers' wakes and the lap rows had no test that could see them |
| T42a | 2 | PASS | |
| T42b | 1 | FAIL | a result went on as its twelve-digit text, so 1 ÷ 3 = × 3 = read 0.999999999999; a long reading hid digits at 280px; Equals on a dangling operator said the formula ended early; Control, the = key and a point after a result untested |
| T42b | 2 | PASS | |
| T42c | 1 | FAIL | a verdict or a new ask disabled Verify while it held focus, so focus fell to the root; Enter handed a second answer over during the check; a passed field kept its ring and caret |
| T42c | 2 | PASS | three claims untested; tests for focus after an answer and a resting pass added in the pass commit |
| T42d | 1 | FAIL | a pointer's untick disabled Submit while it held focus, so focus fell to the root; six claims untested; radio labels ran past a 280px box |
| T42d | 2 | PASS | the poll's mark and its selector now share one binding |
| T42e | 1 | FAIL | the code held, but seven claims had no test: Decline, the scrim, focus back after Accept, necessary cookies on and resting, the list's mark and its rows' lines |
| T42e | 2 | PASS | a Tab-path check for the resting Necessary switch added in the pass commit |
| T42f | 1 | FAIL | a press on the web view gave WebKit the keyboard for good, since gpui's view never takes the first responder back; in_view warned off macOS; a straddling box untested |
| T42f | 2 | PASS | off-macOS imports and fields tidied in the pass commit |
| T42g | 1 | FAIL | the unread CSV dialog cut its reason at the card's edge, since InlineMessage laid its words unwrapped; nine ways out untested; a warning logged every render; an unclosed quote named the last line |
| T42g | 2 | PASS | |
| T43a | 1 | FAIL | the knobs' starting values sat outside layout::seeded, so a new one was lost and a renamed knob failed; the redraw untested behind a refreshing helper; twin names and an out-of-range number taken |
| T43a | 2 | PASS | |
| T43b | 1 | FAIL | a stall past a second dropped out of the FPS meter; Tab stranded on the inspector's Pick, a second root out of the app's scope; the event logger missed every key a binding takes |
| T43b | 2 | PASS | |
| T43c | 1 | FAIL | the audit left fg_subtle on active and every syntax color unread, both under 4.5:1; the viewer left out avatar and container sizes while claiming every token |
| T43c | 2 | PASS | the AGENTS.md decision narrowed to the pairs the audit holds, in the pass commit |
| T44a | 1 | FAIL | twelve roots in nine components still said w_full: a root held in a variable, a match arm or an animation passed the sweep |
| T44a | 2 | FAIL | roots built in render(mut self), returned by shared helpers or passed through them still said w_full: fields, charts, state views, Steps, previews; five measured at content width in a padded card |
| T44a | 3 | PASS | the brief counted 43 components in the new tests; they hold 41 |
| T44b | 1 | FAIL | after a key, leaving the calendar grid kept a stale preview, since the guard swallowed the exit gpui records for the key; the shaped() doc grew to 40 words |
| T44b | 2 | PASS | |
| T44c | 1 | FAIL | 940 dark shots had no recorded verdict; AGENTS.md still said avatars take square pictures; two new harness comments ran long |
| T44c | 2 | FAIL | the comment at typography/fit.rs:114 ran 19 words |
| T44c | 3 | PASS | |
| T44d | 1 | FAIL | hidden sections kept their clocks; wide demos clipped in a narrow story; gutter numbers wrapped at DPR 1; native captions under the traffic lights; clipboard notes blamed the browser; long comments |
| T44d | 2 | FAIL | the hidden report and the terminal shell still started; browser grids ignored Ctrl+V; long docstrings |
| T44d | 3 | PASS | |
| T45a | 1 | FAIL | a reloaded example restarted in the first mode; storage denial lost the system's dark mode in silence; skipped view transitions rejected unhandled; docs denied the native captures; dead exports |
| T45a | 2 | FAIL | two doc comments ran 14 words |
| T45a | 3 | PASS | |
| T45b | 1 | FAIL | diagonal cells painted over the cells before them; the pointer struck cells not yet grown; reduced motion read once; replay by pointer only; the header ran 2px past 280 |
| T45b | 2 | PASS | |
| T45c | 1 | FAIL | a glide outlived its route; a wheel closed full screen; skip links shared one id |
| T45c | 2 | FAIL | full screen opened mid-glide unmounted as the glide ran on |
| T45c | 3 | FAIL | the same, with Enter 30 ms into the glide: Lenis stopped a frame late |
| T45c | fix | — | after the cap: full screen stops Lenis at once, the gallery frame no longer takes host focus at start, a focused frame stays mounted; round 3's own repro passes 20 of 20 at Enter delays 0 to 250 ms |
| T45d | 1 | FAIL | the rail revealed the chapter link, not the story; Shift arrows paged |
| T45d | 2 | PASS | reviewer now Claude Code, Fable 5.1 high; its note fixed after: Slash leaves a hidden field alone |
| T45e | 1 | PASS | |
| T46 | 1 | FAIL | the typing test passed without typing; two home tests passed with no frame mounted; full screen and window captures checked by class and srcset only |
| T46 | 2 | PASS | |
| T46a | 1 | PASS | notes fixed after: the hero title fits its column at every width, the icon comment, AGENTS.md's wording |
| T48a | 1 | FAIL | escaped entities in titles and the list; section links broke under the trailing slash; long inline code widened 280px; no guide list under 1024px |
| T48a | 2 | FAIL | the rail and list clipped the focus ring's left side |
| T48a | 3 | PASS | rendering moved to build time first: a bad guide fails the build; notes fixed after (an id-less heading fails, protocol-relative links stay native, dead padding rule gone) |
| T48b | 1 | PASS | note taken: durations shorten to a millisecond |
| T48c | 1 | FAIL | said Ely compiles the shaders when the app starts; a code span kept a trailing space |
| T48c | 2 | PASS | |
| T48d | 1 | PASS | note taken: the lead and the table both count four parts |
| T48e | 1 | PASS | notes taken: `mode()` in the read table, `platform` among update's fields |
| T48f | 1 | PASS | note taken: a button's own handle is built with tab_stop(true) |
| T48g | 1 | PASS | notes taken: NUDGE is the unit an entrance travels by; Shimmer is a sweeping band |
| T48h | 1 | PASS | note taken: init checks icons/check.svg |
| T48i | 1 | FAIL | said tooltips and toasts take focus; gave a centered dialog a close button |
| T48i | 2 | PASS | |
| T48j | 1 | PASS | note taken: the he-IL tag keeps its case |
| T48k | 1 | FAIL | table words split at phone width (a stylesheet flaw on every page); the assets address missed <out>/assets/; the HTTP client called the desktop's |
| T48k | 2 | PASS | note taken: one thread is the gallery's choice |
| T48l | 1 | PASS | |
| T48m | 1 | FAIL | the every-guide test never checked the title |
| T48m | 2 | FAIL | the in-place link test used a hash link, which survives without preventDefault |
| T48m | 3 | PASS | |
| G1 | 1 | PASS | PR #1 merged; CodeRabbit's opt-out declined: Launch is argv |
| G2 | 1 | PASS | |
| G3 | 1 | FAIL | RangeSlider thumbs reported the whole track, not the bounds the other thumb leaves |
| G3 | 2 | PASS | |
| T50a | 1 | PASS | codex gpt-6.1-sol max |
| T50b | 1 | PASS | |
| T50c | 1 | PASS | the gallery's missing non-macOS post_scroll stub added |
| T50d | 1 | PASS | the e2e test failed against a gallery whose surface never redraws |
| T50e | 1 | PASS | run 37175728059: seven jobs green; 21 tests typed cmd- where init binds secondary- |
| T50f | 1 | FAIL | AGENTS.md said a literal cmd- is no shortcut off macOS; gpui parses cmd- as the platform key everywhere |
| T50f | 2 | PASS | |
| T50g | 1 | FAIL | the platforms row said the gallery builds on all six; macOS arm64 checks it with clippy |
| T50g | 2 | PASS | |
| S1 | 1 | PASS | codex gpt-6.1-sol high |
| S2 | 1 | FAIL | entity-encoded hosts; inline code and encoded addresses in READMEs; counting off Twitter's; zoneless times; a category list; PNG by signature alone; junctions; HTML media declined: Markdown pictures only |
| S2 | 2 | FAIL | zone offsets unchecked; undecodable PNGs; prose punctuation broke allowed addresses; install steps in words |
| S2 | 3 | FAIL | trimming ate an allowed address's own `_`; fixed after the cap (prefix plus punctuation), tested, not reviewed again |
| S3 | 1 | FAIL | pushes off main ran no checks; GitHub sources with a slash or a query got no stars |
| S3 | 2 | FAIL | a test's pattern lost its escapes and the suite failed to load |
| S3 | 3 | PASS | |
| S4 | 1 | PASS | run 37250376319 green |
| S5 | 1 | FAIL | dev and build replaced a local preview with the pin |
| S5 | 2 | PASS | |
| S6 | 1 | FAIL | the header clipped at 320px once Geist loaded; a long author overflowed |
| S6 | 2 | PASS | |
| S7 | 1 | FAIL | a README table overflowed at 320px |
| S7 | 2 | PASS | |
| S8 | 1 | FAIL | the card click matched names by substring; the unknown id could be a real one |
| S8 | 2 | PASS | |
| S9 | 1 | PASS | |
| L1 | 1 | PASS | |
| L2 | 1 | PASS | |
| L3 | 1 | PASS | |
| L4 | 1 | PASS | |
| L5 | 1 | PASS | |
| G6 | 1 | PASS | codex gpt-6.1-sol high |
| G7 | 1 | FAIL | at 280px a 200px sidebar left the Windows close button past the shell |
| G7 | 2 | FAIL | Edit and Share beside the Windows buttons still pushed the close button to 322px |
| G7 | 3 | FAIL | the host's items shrank to 0px, out of reach; fixed after the cap (one control's width at least, a wheel test), not reviewed again |
| G8 | 1 | PASS | the story ran live from the wasm build under Playwright; desktop e2e 43 passed |
| O0 | 1 | FAIL | the Kit guide still installed gpui-kit "0.7" |
| O0 | 2 | PASS | codex gpt-6.1-sol xhigh fast |
| O1 | 1 | PASS | |
| O2 | 1 | FAIL | one extreme for the whole palette refused a repairable hue; an unended last line read; a light.mode folder read as light |
| O2 | 2 | PASS | |
| O3 | 1 | FAIL | the settle ran from the first event, so a slow swap showed Ely's palette between; an owner's palette outlived follow and stop |
| O3 | 2 | PASS | 22 tests on Windows and Linux (WSL) |
| O4 | 1 | FAIL | the guide promised status colors 4.5:1 on every surface; the audit checks the page and their tint |
| O4 | 2 | PASS | |
| O5 | 1 | FAIL | the scan claim missed the lift ends and the light export; the table left out the gate, the shared audit and the missing hues |
| O5 | 2 | PASS | |
| O6 | 1 | PASS | the CRLF checkout reproduced locally; a fresh autocrlf clone keeps LF with the rule |
| O7 | 1 | FAIL | the install guide still named macOS alone |
| O7 | 2 | PASS | a WSLg window repainted from Tokyo Night to Catppuccin Latte |
| O7 | 3 | PASS | after ef5736e CI's Linux leg failed on fontconfig; CI installs libfontconfig-dev too |
| T56 A1 | 1 | FAIL | Mermaid's text measurer still read host fonts in the diagram tests |
| T56 A1 | 2 | PASS | codex gpt-6-astra max fast; Mermaid's reads move only geometry, which no test asserts; 2216/2216 as root in rust:1.95 |
| T56 A2 | 1 | PASS | '=' left on the three gpui-pre crates; ratex resolves to 0.1.15; root 2216/2216, wasm32 clean |
| T56 A3 | 1 | FAIL | panic on unclosed math before CJK; fence rewrite reparsed per rejected fence; quadratic paren trim and link offsets; list spans dropped item definitions; extra cells out of context; BOM front matter |
| T56 A3 | 2 | FAIL | stacked BOMs overflowed the stack; extra cells reparsed every definition, lost table inline rules and split pipes by parity; refused www. domains rescanned |
| T56 A3 | 3 | FAIL | an unchanged cell holding a\|b gained a backslash on commit |
| T56 A3 | 4 | PASS | 1222 of 1324 spec examples match markdown-rs; 128 KiB one-letter case 20 ms; root 2232/2232 |
| T56 A4 | 1 | PASS | strum 0.27 gone; bit-set, digest and phf seconds come from RaTeX, isolang and rust-embed at their newest; left open, partial |
| T56 A5 | 1 | PASS | unsafe in src/platform alone, on objc2; HEAD hung on macOS 27 (AppKit off the main thread in tests) and failed Mac clippy; Mac, Linux root and Windows clean |
| T56 B1 | 1 | PASS | workspace root keeps the library; gallery and docs examples in crates/ely-gallery; Windows check, Linux root, Mac capture and the web build pass |
| T56 B2 | 1 | PASS | ely-core holds chapters 1-14, theme, motion, i18n; Latex to documents, WCAG math to theme; privacy opened by the compiler's errors; timing tests read thread CPU time |
| T56 B3 | 1 | PASS | charts, finance, editor, terminal, git, debug in their own crates; CodeEditor readers replace documents' field reads; 2231/2233 tests on Windows, Linux root, Mac |
| T56 B4 | 1 | PASS | documents, collab, chat, agent, generative, media, files in their own crates; the root's dependencies trimmed to what src/ imports; 2233 on Linux root and Mac |
| T56 B5 | 1 | PASS | messaging, mail, calendar, project, canvas, devtools, dashboard in their own crates; canvas reads core's typography by full path; 2233 on Linux root and Mac |
| T56 B6 | 1 | PASS | settings, account, onboarding, interaction, maps, misc, tooling, rendering in their own crates; the root holds no chapter; the world file moves to maps; 2233 on Linux root and Mac |
| T56 B7 | 1 | FAIL | the staged Cargo.lock lacked serde under ely-desktop; --locked failed |
| T56 B7 | 2 | PASS | tray, Dock badge and Omarchy in ely-desktop; notify leaves core's tree, zbus stays through gpui's Linux backend; left open, partial |
| T56 B8 | 1 | PASS | ely-core holds none of six heavy crates, isolang behind `languages`, check.sh guards them; zbus left open with B7 |
| T56 B9 | 1 | PASS | icons as consts over their own statics, drawn by svg().data; a five-icon release binary holds five SVGs; fonts behind `fonts`, Plex always |
| T56 B10 | 1 | PASS | ely-core rechecks in 1.3 s after one edited line, 3.5-4.0 s non-incremental, 2 or 32 CPUs; the old crate 3.4-3.7 s and 11-13 s |
| T56 B11 | 1 | FAIL | the Copy test folded the clipboard's CRLF but not a CRLF checkout's file |
| T56 B11 | 2 | PASS | fixtures path, CI comment, docs e2e (GPUI Kit in the rail, CRLF folded); web gallery 23.1 MB; site e2e 45 passed |
| T56 C1 | 1 | PASS | core's sibling-only items (135 and the text actions) hidden from the API; four unreachable methods pub(crate); unreachable_pub on core |
| T56 C2 | 1 | PASS | 59 sibling-only items hidden in the verticals; 38 unreachable items pub(crate) across native, wasm32 and Linux; unreachable_pub in the workspace lints |
| T56 C3 | 1 | PASS | Sizable, Disableable, Selectable, Changeable in primitives; 30, 19, 5 and 80 impls by each component's own method; a generic test |
| T56 C4 | 1 | PASS | 87 containers listed in src/containers.rs, a test holds the list to every impl and macro; seven adders gain ParentElement; MapPopup and DashboardCard take children |
| T56 C5 | 1 | FAIL | CONTRIBUTING.md still said 500 lines |
| T56 C5 | 2 | PASS | check.sh warns past 800 and never fails on size; 54 files under 40 lines down to 34 (theme measures, editor readers and writing view, presets, find, changes, five test files merged into their owners) |
| T56 C6 | 1 | FAIL | TabOverflowMenu::new described a strip it does not draw; check.sh's comment rule let `////` run on |
| T56 C6 | 2 | PASS | 1,077 core items documented, deny(missing_docs) on core; an example per public component (325 by scan, 11 macro-made), 331 doctests in check.sh and CI; px and English scans skip comment lines |
| T56 C7 | 1 | FAIL | CodeEditor::language said it set syntax colors; it only stores a name |
| T56 C7 | 2 | PASS | 1,448 items in 13 crates (charts to files) documented, deny(missing_docs) on each; 332 examples, one per public component; CodeEditor and CodeBlock language docs name what the code does |
| T56 C8 | 1 | FAIL | MapPopup, drawn by MapView, had no example; a render census missed it |
| T56 C8 | 2 | PASS | 1,098 items in 17 crates documented, deny(missing_docs) on each and the root; 215 examples plus MapPopup, AccordionItem and ShellColumn; docs.rs build in check.sh and CI's Linux leg |
| T56 D1 | 1 | PASS | three apps in tests/ on the public API and init_for_tests: a form, folders beside a table, a workspace with a dialog and toasts; check.sh and CI run them |
| T56 D2 | 1 | FAIL | chained expects shared a key; Ely's macros, #[allow], wasm-only code and commented-out sites escaped; Locale::date's reason false |
| T56 D2 | 2 | FAIL | the text scanner misread macro delimiters, strings, nested comments, test modules and two sites on a line |
| T56 D2 | 3 | FAIL | containment dropped a macro-body panic inside an expect; include!'s absolute paths were skipped |
| T56 D2 | 4 | FAIL | an expect ident passed into a macro, inside an outer expect, counted once |
| T56 D2 | 5 | PASS | scripts/panics.py force-warns expect_used, panic and unreachable, with disallowed_macros and disallowed_methods for macro bodies, natively and for wasm32; 402 sites with reasons and hosts in scripts/panics.tsv; fails on new, gone, no reason and a rise at PANICS_BASE; check.sh and CI on three hosts |
| T56 D3 | 1 | FAIL | the virtualized table had no height of its own, so the wheel scrolled nothing; a forced frame after each input drew twice |
| T56 D3 | 2 | PASS | benches/budget.rs: table, editor, terminal and Markdown on gpui's test platform, each input held to one draw at setup; scripts/bench.py budgets and a 10% rise; CI's bench job compares base and head on one runner; Terminal::handle no longer redraws on alacritty's cursor note, so a scroll draws once |
| T56 D4 | 1 | FAIL | a block's label sliced live text with a stale range and panicked; the audit stopped at editors that keep Tab; an open InlineEdit lost its name; a submenu announced its parent row |
| T56 D4 | 2 | FAIL | SearchableMenu's rows go unheard while its filter field holds focus |
| T56 D4 | 3 | PASS | every focus stop has a role and a name: gallery --audit walks 2,272 stops on 44 pages with none failing and runs in CI's Windows leg; a list a typed filter drives announces its field, a gpui 0.3.9 limit recorded at the owner's word; D4 stays unticked while the VoiceOver walk is open |
| T56 D5 | 1 | FAIL | a block field kept the label and placeholder of the locale it was built in |
| T56 D5 | 2 | PASS | seven locale tables, 581 keys, no English fallback, a test walks every locale; the listed English moved into the catalog, words used as values split into keys; a field built once reads its catalog keys at each render and BlockEditor relabels on a locale change |
| T56 E1 | 1 | FAIL | a re-export showed its name, not what it named; snapshots of all features alone missed an item moved behind a feature |
| T56 E1 | 2 | FAIL | no feature set read the defaults; a module reached through a re-export was not walked |
| T56 E1 | 3 | FAIL | a named re-export cycle grew the walked path for ever and crashed the script |
| T56 E1 | 4 | PASS | scripts/api.py holds 31 library crates to snapshots in api/ through cargo-public-api on a pinned nightly: re-exports name their targets, modules reached through them are walked, cycles stop, and each item not in every feature set (defaults, none, each alone, all) names the sets that have it; CI runs it on Linux |
| T56 E2 | 1 | FAIL | the semver check read all features alone, failed on a new crate and on a first push; member crates shipped without the MIT notice |
| T56 E2 | 2 | FAIL | a moved crate read as new, so its break passed; with no crate shared the tool ran without -p |
| T56 E2 | 3 | PASS | 31 library crates publishable with the workspace metadata and each its MIT notice; CHANGELOG.md; the workspace dry run packages and builds all 31 in dependency order; scripts/semver.py checks each crate the base declares by name, default, none and all features, in CI's semver job; publishing waits for the owner |
| T56 E3 | 1 | FAIL | unsound advisories checked only for direct dependencies; the deny job left out --workspace, so the gallery and its dependencies went unchecked |
| T56 E3 | 2 | PASS | deny.toml and CI's deny job check the whole workspace: licenses from an allow list, vulnerabilities, unsound and yanked crates at any depth, unmaintained ones Ely names, crates.io alone; the msrv job checks the workspace on its declared Rust; making the four O-25 jobs required waits for the owner |
| T56 E4 | 1 | FAIL | the semver selection read src/ and build.rs alone, dropped proc-macro crates from the graph, and took default = [] for no defaults |
| T56 E4 | 2 | FAIL | a #[path] module beside the crate root, outside the root file's folder, selected no crate |
| T56 E4 | 3 | FAIL | the hand-made include filter dropped member manifests, missed ** matching no folder, and read include.workspace as a pattern |
| T56 E4 | 4 | FAIL | a deleted or moved-away input was in no listing, so a break it caused selected no crate |
| T56 E4 | 5 | PASS | check.sh gates on GitHub-hosted Linux, Windows and macOS, the gallery build and Windows audit after it, no self-hosted runner; scripts read UTF-8 and the Windows checkout keeps LF; the semver job shares one target and checks the crates whose packaged files, or a dependency's, changed, deletions and renames included |
| T56 E5 | 1 | FAIL | the moving mask kept pixels that had settled, and a fully masked shot passed; an accepted change hid an empty side, and a gallery that failed to launch exited 0; added, removed and resized shots had no picture in the report |
| T56 E5 | 2 | FAIL | a resized or one-sided shot skipped the movement limit, so --accept let a fully moving one through |
| T56 E5 | 3 | PASS | CI's pixels job shoots the base and head galleries on hosted Linux, Windows and macOS with time frozen and live demos held, each view until it holds still, and fails a shot past 0.05% changed; Pixels-accepted lets a meant change through but never an empty side or a mostly moving shot; the base rebuilds from its own tree; blocking the merge waits on E3's branch protection |
| T56 F1 | 1 | FAIL | the root's test rule banned what core's rules allow; the length check missed wrapped and non-dash bullets; ADR 0001 lacked two clauses of the decision it replaced; the frontend was not sent to the gallery's host rules; partial supersessions were unmarked |
| T56 F1 | 2 | FAIL | the length check still passed an indented dash, a 1) item, a dash and a tab, and a continuation after a blank line |
| T56 F1 | 3 | PASS | the root AGENTS.md is 5 KB of what every change needs, each rule one line of at most 300 characters, held by check.sh; every other bullet moved verbatim to the AGENTS.md of its crate or folder, core's holding the component rules; the 53 decisions are docs/adr/ records with an index and their supersessions |
| T56 F2 | 1 | FAIL | a sign-off could name a commit without the crate's API snapshot, and a bare https:// or a placeholder passed for outside feedback |
| T56 F2 | 2 | FAIL | a tree hash passed as the signed commit, and a feedback address with user information but no real host passed |
| T56 F2 | 3 | PASS | tasks/stability.md lists every published crate unstable; a stable one needs the owner's signed record naming a commit by hash that holds its api snapshot, and a vertical crate a real outside feedback address; scripts/stability.py, run by check.sh, holds it |
| T56 F3 | 1 | FAIL | the section said every item passes, though some end on a FAIL row after the cap; it said every panic site is listed, though only expect, panic! and unreachable! are; reference-style and HTML links escaped the link check |
| T56 F3 | 2 | FAIL | HTML link attributes in single quotes, unquoted, spaced or upper case escaped the link check |
| T56 F3 | 3 | FAIL | links split over lines escaped the line-based check, and the unquoted shell loop globbed tasks/*.md into files that exist |
| T56 F3 | 4 | PASS | README's How it is built says agents write and models review, up to five rounds, some items ending on a FAIL row, no crate signed; it links the review log, stability ledger, check.sh, panic list and its record, AGENTS.md and the ADRs; scripts/links.py, run by check.sh, holds every relative README link to the tree and refuses HTML links |
| T56 D6 | 1 | FAIL | IframeEmbed, a WebView in a frame, had no line; the checker read cfgs by line: a runtime item could name the unsupported side, stacked and module cfgs did not join, cfg_attr gated by its condition, and cfgs in doc examples and test modules counted |
| T56 D6 | 2 | FAIL | inner #![cfg] was ignored; a glob export skipped re-exports and child modules; a private use alias hid a gated pub use; same-name conditional re-exports and modules kept only the first; a gated impl let a public method through |
| T56 D6 | 3 | FAIL | a named import through a glob resolved nothing; only the last of several conditional definitions had its line checked; test-only code fed the wrapper and loose-cfg scans; a route whose gates do not meet asked for an impossible empty line |
| T56 D6 | 4 | FAIL | a named import that exists on one platform shadowed a glob on all; items gated to no platform kept no inactive span, so their constructors and Platforms lines, and those in an inner cfg(test) module, still counted |
| T56 D6 | 5 | FAIL | a directly declared item gated to Windows shadowed a glob on every platform; fixed after the cap by counting each definition gate in the shadow, held by 38 probes, unreviewed |
| T56 B7 B8 | 1 | FAIL | the no-text-system error named only font-kit, though gpui on Linux falls back to the same no-op text system without wayland and x11; the install table repeated it |
| T56 B7 B8 | 2 | PASS | ely-core takes gpui_platform behind an off-by-default platform feature (0.2.0); zbus and the six others stay out of it; init names font-kit, wayland and x11 when no text system draws |
| T56 A4 | 1 | FAIL | the languages table carried isolang's notice but not the Apache-2.0 text its section 4(a) asks a redistribution to supply |
| T56 A4 | 2 | PASS | rust-embed leaves for an include_bytes! table and isolang for Ely's own ISO 639-1 table with isolang's notice and the full Apache-2.0 text; every remaining duplicate group comes from RaTeX 0.1.15 |
| T56 F4 | 1 | FAIL | O-02 marked met though a Linux Button app still pulls zbus through gpui-pre-linux; O-03's command as written still printed ely-core's gpui_platform dev-dependency to zbus |
| T56 F4 | 2 | FAIL | O-04's recorded build command lacked --features platform, which the five_icons example now requires |
| T56 F4 | 3 | PASS | tasks/acceptance.md rows every O-item: 23 met, O-02 and O-13 in part, O-07, O-19 and O-27 open; ely-core drops its last dev-dependency, so O-03's commands find neither crate, and check.sh's heavy-crate guard reads the whole graph and fails on any other cargo error |
| T56 O-19 | 1 | FAIL | msrv step ran bash under PowerShell on Windows; the msrv matrix renamed a required check; a cached view inside a FormField lost its name (the scope was popped before prepaint); a stopless dialog retried autofocus every frame; an untitled ActionSheet focused a scope with no node; O-14 still claimed a run under Rust 1.95, which the manifest now rejects |
| T56 O-19 | 2 | PASS | msrv step runs bash on Windows; the naming scope holds through prepaint, so a cached view keeps its name; a dialog tries its first-control move once per opening; an untitled ActionSheet and a captionless lightbox name their scope from the catalog; O-14 adds 2,261 root passes on rust:1.98; protection rename follows the push |
| T56 park | 1 | FAIL | --story renders no sidebar, so the title probe never existed and story captures (scripts/shots.py) exited 1 |
| T56 park | 2 | PASS | a capture parks on shell::REST, the sidebar title in a page and a 32px band above the scroll box in a story; the story probe exits 0 with both shots |
| T56 park | 3 | PASS | on Windows parking also moves the system cursor (capture::point_cursor), so a real cursor mid-screen no longer hovers rows; macOS VideoPlayer top-row change traced to gpui atlas padding: 0, recorded as upstream |
| G18 | 1 | PASS | codex gpt-6.1-sol xhigh; Kit 0.9.1's manifest pins =0.3.12; the re-dated claims hold in 0.3.12's sources |
| G19 | 1 | PASS | codex gpt-6.1-sol xhigh; the date popup's click no longer reaches the area below; 589 core tests |
| G20 | 1 | FAIL | TextInput, Knob, Rating, ListItem and NavigationMenu links still drew enabled nodes when disabled |
| G20 | 2 | PASS | 21 sites set AccessKit's disabled flag; tabs and chips found by a sweep; the Windows audit checks a disabled Button |
| G21 | 1 | PASS | merge holds main's 5 tests and the PR's 6, 7 by name; gate passed |
| G22 | 1 | FAIL | a stale index after a data change, the release point unchecked against 4px, and no keyboard or accessible path to a node |
| G22 | 2 | FAIL | the node label's click ran for a drag inside the label |
| G22 | 3 | PASS | the label's mouse click holds to 4px; keyboard and touch run; tests count exact calls |
| G23 | 1 | FAIL | the empty tab space ran on a double click alone: no Tab stop, role, name or key path |
| G23 | 2 | PASS | the empty space is a named Tab stop; Enter runs it, a mouse needs a double click; menu rows dispatch once |
| G24 | 1 | PASS | five replies name the right commits; #7 and #15 closed; #5, #6 and #17 merged |
| G25 | 1 | FAIL | `cargo update` also moved windows-sys edges on 9 packages beside rustix |
| G25 | 2 | PASS | the lock changes rustix's version and checksum alone; 1.1.6 is the fixed release |
| T61a | 1 | FAIL | the `drag_region` rule in ely-core's AGENTS.md still says `block_mouse_except_scroll` is not enough, untrue once the topmost window control wins the hit test; CHANGELOG and ADR 0067 name Linux and macOS alone, though the rev also changes Windows and gpui itself beyond the two fixes |
| T61a | 2 | PASS | the rule's reason follows the hit test at 95b1ddd; CHANGELOG and ADR 0067 name what an app notices, each against its commit. Logged: one rev is written in 15 places with no check holding them together; EdgePanel's tests make their own MouseExited; X11 and Wayland clipboard reads, IME and the Windows key mapping have no test here |

## T68a, 2026-12-07 (reviewer: codex gpt-6.2-sol, high)

Round 1, FAIL at dec98c32: two rows of the lead's shortened table lacked main commits and paths (the three merges in one line; 4f6e80ff). The reviewer found nothing to port. Round 2, PASS: the developer's own rows hold them.

## T74a, 2026-12-08 (reviewer: codex gpt-6.2-sol, high)

Round 1, FAIL at b05f7b1e: `holder` counted once per call, the autolink trim's parenthesis recount and a per-cell reparse of every definition sat outside the counter; the clock list missed `ely-desktop`'s tray and watcher deadlines. Round 2, FAIL at 181ec1b1: the lint left out `Parser::new_with_broken_link_callback`; the list counted seven places as seven tests. Round 3, PASS at a6d35168: the third constructor refused, eleven tests named, and each round-1 regression put back on Omarchy failed its test (16048001 then 256192001 steps; 33697848 then 537444408; 12527848 then 205402928).

## T77a, 2026-12-08 (reviewer: codex gpt-6.2-sol, high)

Round 1, PASS on the working tree over 5c8e02f9: `Cargo.lock` and `scripts/verify/Cargo.lock`, the two tracked locks, hold serde, serde_core and serde_derive at 1.0.230; a parsed comparison shows their versions and checksums are the only fields changed; `cargo deny check` ok; `cargo verify` exit 0.

## T66a, 2026-12-08 (reviewer: codex gpt-6.2-sol, high)

Rounds 1 and 2 ran on `cindy/serene-hodgkin` (09ae803e and d9c6bbfb fix them). Round 3, FAIL at f99faacd: a code block under a hidden div keeps a layout with no bounds, so a press panics and Copy takes hidden code (`render/select.rs:147`); a seat cloned past its frame stays writable until the next gather (`render/select.rs:95`). Pushed by the three-round rule; T66b holds both.

## T66b, 2026-12-08 (reviewer: codex gpt-6.2-sol, high)

Round 1, FAIL: a hidden body's seat never closed. Round 2, FAIL: an owner's `App::defer` queued before Ely's close refilled the seat. Advisor (b): the draw's end is not observable from Ely; a seat is a one-shot token per frame. Round 3, FAIL on the working tree over c383ce9c: the refill path is closed for visible and hidden bodies; `prepainted`'s rustdoc names the wrong trigger for the panic (a layout accepted before it has bounds). Pushed by the three-round rule.

## T73a, 2026-12-09 (reviewer: codex gpt-6.2-sol, high)

Round 1, FAIL at c085147a: Criterion's shared staging path let a failed sample write pass as an earlier run's. Round 2, FAIL at daee0e33: a nested checkout with no `Cargo.toml` was taken as base, and Cargo used head's manifest. Round 3, PASS at 5c8e02f9: each side builds through its own `--manifest-path`; 26 script tests on Windows and Omarchy; a same-commit comparison of 112 timings exits 0. `bench` then passed three attempts in a row on the unchanged cc1dca00 (run 48187272736).

## T69a, 2026-12-09 (reviewer: codex gpt-6.2-sol, high)

Round 1, FAIL on the working tree over 34668edd: no snapped measurement; the innermost row and column of the bottom and right grips took a press without resizing (`resize_edge`'s strict `>`); the note called Ely's inset #24's Linux half. Round 2, FAIL: the snapped measurement still missing; the new test sampled band corners, each also in the top or bottom grip, so a right-edge revert passed. Advisor (b): test that a point lies in a grip exactly when it resizes, over a lattice and all 16 tilings; move the snapped measurement to T69b, since at this pin gpui reports `Server` on Windows and T69a changes nothing there. Round 3, PASS: reverting the right comparison alone gives 416 mismatches, the bottom alone 576; snapped geometry stays unverified, held by T69b.

## T69b, 2026-12-09 (reviewer: codex gpt-6.2-sol, high)

Round 1, FAIL at 744f50fa: no snapped measurement; the first capture caught another window over Frosted; a press on a resize edge reached the app first; the bounds saved for leaving fullscreen were not refit. Round 2, FAIL at ff4ee938: `refit_frame` measured `border_offset` while fullscreen and leaving fullscreen never refreshed it, so the restored bounds were wrong. Advisor (b): the cache holds the restored frame but `update` measures any state, maximized too; set it by the rectangle's arithmetic, and keep non-resizable windows out. Round 3, FAIL at b219c592: the guard reads the requested `is_resizable`, and a `WindowKind::PopUp` keeps it true without `WS_THICKFRAME`, so a blurred popup with no title bar is refit and gets synthetic resize bands (`window.rs:1015`, `events.rs:1046`). Marked [!]; the fix is T69c.

## T69c, 2026-12-09 (reviewer: codex gpt-6.2-sol, high)

Round 1, FAIL at d6f05102/21d46076: the test held `window_style` alone, not the guards. Round 2, FAIL at f26a6486: the test built its own eligibility, so creation's hand-assigned `sizing_frame: params.is_resizable` would pass it. Advisor (b): the flag is a second derivation beside the style; remove it and keep the style `WM_NCCREATE`'s `CREATESTRUCTW` reports, which is the style `CreateWindowExW` was given. Round 3, PASS at 0a828137: the four guards read the stored style; the test runs `sheds_frame` on the style creation computes; no live popup exercised.

## T67a, T67b, T67c, 2026-12-09 (reviewer: codex gpt-6.2-sol, high)

Merged PR #28's head adfacc42 as 56fadde3; e0bd6469 made the older mouse reports one-based. Round 1, FAIL at e0bd6469: legacy repeats dropped; bound Tab wrote literal bytes under all-key reporting; Option and Cmd's macOS mappings on every host; alternates for ASCII letters alone; a release outside the grid lost, and one flag for two buttons; legacy motion untested; FocusIn missed for a grid focused before its first draw. Round 2, FAIL at b439d094: a held bound Tab encoded each repeat as a press; Linux gpui reports Ctrl+Shift+= as "+" with Shift cleared; motion trusted the event's pressed button over the grid's own; the render fallback read gpui's retained focus while the window was inactive. Advisor (b): bind Tab to NoAction so the key listener keeps `is_held`; record the Linux alternate as a limit (T67d); report a drag only for a captured button; seed focus once, gated on the window being active. Round 3 at 4b679de7: T67b and T67c PASS; T67a FAIL, under `CSI > 3 u` an unmodified Enter, Tab or Backspace drops its repeats (`keys.rs:269`). T67a marked [!]; the fix is T67e.

## T67e, 2026-12-09 (reviewer: codex gpt-6.2-sol, high)

Round 1, PASS at 5d83c244: under flags 3 an unmodified Enter, Tab and Backspace send CR, HT and DEL on press and repeat and nothing on release; a modified one repeats as a key. Modified releases follow kitty's protocol note, not its encoder, which sends Shift-Enter's release (`CSI 13;2:3u`) under flags 3.

## T79, 2026-12-09

- Round 1, 3596a15e: PASS. `api/ely-terminal.txt:177` is the signature `scripts/api.py` printed on run 48268170456, at its place; `git diff --unified=0 2d6fb87b 3596a15e -- api/` adds that line alone; the TASKS line names `input.rs:375`. Linux proof: `api` on run 48272478733.

## T70a, 2026-12-09

- Round 1, df61a1ff: FAIL. A further row drew its cut text from column 0, so its origin went negative; the wrap counted characters from the line's start at each boundary, quadratic, and wrapped every line again each frame. Fixed in fdbfaed8.
- Round 2, fdbfaed8: FAIL. Each piece was shaped on its own while carets and washes came from the whole line; DirectWrite's tab stops count from each layout's start, so "abc	Z" wrapped before the tab put Z's caret three columns off. Advisor (b): one layout per line, option A. Fixed in 7b6cafea.
- Round 3, 7b6cafea: FAIL, so `[!]`. `Measured` builds its font from the family alone while the drawn `StyledText` inherits the window's text style, so an italic parent shapes wider than the layout that set breaks, clips and carets (`measure.rs:25`, `line.rs:364`). The wrap cache keys on shown text and the matched pair, so a note that changes font, an inlay replaced by ghost text of the same words, keeps stale breaks (`view.rs:350`).

## T70b, 2026-12-09

- Round 1, 32455d2f: FAIL. A note filling a wrap row sent Down back to the note's anchor on the row above, in a loop; a press on a row opening inside a note did the same. Find revealed the match's exclusive end, which at a wrap boundary is the next row. Fixed in 8fe74e9e.
- Round 2, 8fe74e9e: FAIL. Home and End judged the row edge by shown columns, so past a note neither reached the line edge; find revealed the last character's caret row, not its glyph row. Advisor (b): a row's carets are a set of offsets; a caret sits before a note, its character after. Fixed in c2609586.
- Round 3, c2609586: FAIL, so `[!]`. Reveal and the IME's bounds read wrap starts from the last drawn frame while the text is current, so after `set_text` or a composition before the next draw they place a row from stale breaks (`moves.rs:270`, `edit.rs:474`, `ime.rs:251`).

## T70c, 2026-12-09

- Round 1, e63fbbf0: FAIL. The number test checked which rows had a number, not its value; the story note and #25 reply said wrap off restores horizontal scroll, which the editor has not; CHANGELOG bounded the stale-frame limit to one row. Fixed in c418fb47, copy by the writer.
- Round 2, c418fb47: PASS.

## T80 to T82, 2026-12-09

PRs #32, #33 and #34, reviewed as one batch.

- Round 1, 4852a812: T81 PASS. T80 FAIL: the grid's base font was always 400 upright, so #32's rule never reached a light or italic face. T82 FAIL: the docs promised the program ends and the PTY is released; a queued exit still reached subscribers; the test did not watch the program. Fixed in 5f252bbd, copy by the writer in e8d02c91.
- Round 2, e8d02c91: T80 PASS. T82 FAIL: the test found the program by a /proc snapshot that could race; its 10 s ceiling was not named; the docs still promised no exit is reported and the PTY is released. Advisor (b): narrow the promise to what shutdown does, take the pid from the Pty, name the wait. Fixed in c0a88a1b and b75e31c5, copy by the writer.
- Round 3, b75e31c5: T82 PASS.

## T75c, 2026-12-09

- Round 1, 080676f9: PASS.

## T67d, 2026-12-09

The item stays open: the fix waits on the owner. Reviewed: the finding, the note and `keys.rs`'s comments.

- Round 1, 354a7656: FAIL. The literal counts were text matches, not `Keystroke` literals that would name a field; the item still scoped the fix to Linux and did not tell source reading from a live keypress. Fixed in 345a4864.
- Round 2, 345a4864: PASS.

## T72a, 2026-12-09 (reviewer: codex gpt-6.2-sol, high)

Round 1, FAIL on the working tree over 80f1f658: host runs at 323f5f7c against CI at 80f1f658 under an exact-head criterion; Omarchy's wasm32 evidence missing; `tasks/github.md` left out of the changed files; stale CI text; 323f5f7c's cancelled jobs misdescribed; #25 overstated; the T66a, T66b, T67 and T69b debt stale or misassigned. Round 2, FAIL on the working tree: the host clause named 354a7656, not 323f5f7c; T69b listed one of five open checks. Advisor (b): the text was written from memory, not from the records. Round 3, FAIL on the working tree: the table said verify reads `tasks/*.md` only for a warning, but `stories.py` and `stability.py` read `tasks/ch*.md`, `tasks/stability.md` and `tasks/signoffs/`. Pushed by the three-round rule.

## T84 to T86, 2026-12-10

PRs #35, #36 and #37 by icefery, merged in number order on `main`, reviewed as one batch.

- Round 1, fbc7c694: T84 PASS. T85 PASS. T86 FAIL: a `LEADING_WIDE_CHAR_SPACER` at a wrapped row's end counted in the column sentinel, so a link ran into the blank column. Fixed in a7469760, with a failing test first and copy by the writer.
- Round 2, a7469760: T86 PASS. `cargo verify` exit 0 on Windows.

## T87, 2026-12-11

Issue #38, typewriter centring under a held press.

- Round 1, 54858361: FAIL. A release before the next redraw was lost; a mode switch stranded `held`; a right release cleared it; `kept` revived on returning to a block and wrote `centered`. Fixed in 2ee2a3dd.
- Round 2, 2ee2a3dd: FAIL. Any left release in the window could set `kept`; the edit and typing stamp did not cover a lost release and let typing centre mid-press; on Wayland a move after a right click ended the hold. Advisor (b): the document mirrored the button; one field, set by a press, ended by data. Fixed in 3a952a65.
- Round 3, 3a952a65: FAIL. A press that writes back the previous block bumps `edits` after its own stamp, so the held press centres; a text over 128 KiB opens the pressed block later without the stamp. Marked [!] by the three-round rule.

## T88 and T89, 2026-12-11

Issue #39, a Visual press before a closing `。`; PR #40, `CodeEditor::read_only_notice`.

- T89, round 1, 22a254d8: PASS. Only the banner's construction is gated; the editor keeps its Tab stop and its edit guard.
- T88, round 1, 22a254d8: FAIL. The rounded byte also fed the link hit test, so the right half of a link's last glyph lost the link; grapheme edges taken from the glyph byte broke a ligature and could land inside a split cluster. Fixed in f07fb339.
- T88, round 2, f07fb339: FAIL. gpui can wrap a row inside a grapheme, and the Err arm returned that byte unchecked. Advisor (b): gpui answers in glyph starts and each path trusted that byte as a caret stop; raise the Err arm to a boundary, not by the nearer-by-x choice. Taken. Fixed in 379f0874.
- T88, round 3, 379f0874: PASS. The test shaper makes no ligatures; no test claims that case.
- T90, round 1, d6dc07a5: FAIL. A `Pixels-accepted:` line would accept the next push's comparison, against 0d9ec566, unscoped; it cannot reach the failed one. Dropped in fa6d58d6.
- T90, round 2, fa6d58d6: PASS. Only `ab_glyph` and `owned_ttf_parser` move in `Cargo.lock`, version and checksum.

## T91, 2026-12-11

ely-gpui-pre `0.3.16` head 574a5d65, the Wayland `wl_seat` fix.

- Round 1, bd65153f: FAIL. CHANGELOG.md's Wayland sentence claimed input on every compositor with extra seats; the patch picks the first seat by interface and version before capabilities, so it stops later seats replacing the first seat's pointer and keyboard and no more. Fixed in 526c41e9.
- Round 2, 526c41e9: PASS. `Cargo.lock` changes only the five sources; every live pin names the new rev.

## T92, 2026-12-12

The ELYTerminal issue naming ely-gpui-pre 574a5d65.

- Round 1, the draft: FAIL. `wayland.rs` lies beside the `wayland/` folder; the input loss is ElyOffice #220's, where `Cua-Agent-2` replaced both slots, not every setup's; the limit is the first seat at a supported version.
- Round 2: PASS. Opened as ELYTerminal#157.

## T93–T95, 2026-12-13

PRs #41 (DiffViewer display toggles), #42 (Dialog size and close button) and #43 (find box replace field), merged together.

- Round 1, 43ed59fe: T93 FAIL, the hunk-header render test never checked headers and the fixture set every flag itself, so the defaults test skipped the constructor; two unrelated `let` moves. T94 FAIL, blocker: a wrapping title kept its full width beside the new X and pushed it out of a narrow card; no test held a capped size or a fixed-height body that scrolls. T95 PASS.
- Round 2, 65ed2eb9: T93 PASS, a selector on the hunk header row, optional fixture flags, the `place` move reverted; two mutations fail. T94 FAIL, the fixed-height test never scrolled the body.
- Round 3, 101ea211: T94 PASS, the test scrolls the body 300 px; a clipping mutation fails it.

## T96a, 2026-12-13

Issue #44: all of `ely-core` logs through its own macros, which take only `Logged` values; clippy bans `log`'s macros there.

- Round 1, fc78641a: FAIL. Blockers: a raw `ElementId` can carry a host's name or path, and PathInput now logged one; the macOS share and eye-dropper lines passed an `anyhow::Error` (and a hex `String`) and failed to build; `&'static str` and a string's bytes through the slice impl passed the check. Needs fix: `emit` was a raw entry point, and `Logged` promised nothing about what a custom `Debug` writes.
- Round 2, 177e7d39: FAIL. Blocker: `forms::choose`, `forms::browse` and `system_zone` took a word from their caller and logged it. Needs fix: a derived `Debug` on an enum bypassed a `Logged` field's `show`; the CHANGELOG claimed more than the compiler enforces. Resolved: ids write as a hash through every wrapper, slices take only `Listed` numbers and sizes, clippy refuses `emit` outside `logged_at!`, the macOS lines carry no text.
- Round 3, 6c9442da: FAIL on the CHANGELOG line alone; both code findings resolved (the three functions take no word to log, `show` has no default, `logged_enum!` lists unit variants, `Spot` writes its fields through `show`). The writer's narrowed line came after the round, in 3b48cad7, and is not reviewed: the item stays open on it.

## T97, 2026-12-13

T96a's renamed log lines failed the shipped-copy test on CI.

- Round 1, cb4f9818: FAIL. The skip list named the four macros, so a tooltip whose text names one went unscanned.
- Round 2, 3972d051: FAIL. The line was cut at the first macro name, inside a string too, so `.tooltip("crate::info!(this) records …")` lost its words.
- Round 3, a54ba1a2: FAIL. The quote count read a `'"'` character literal and a string ending in an escaped backslash wrongly. Marked [!]; the version pushed after it, at the reviewer's suggestion, skips only a line that starts with an Ely log call and is not reviewed.

## T98–T99, 2026-12-14

PRs #45 (a terminal, a diff and an editor each choose their typography) and #46 (`Terminal::program_title`), merged together; the lead first added a check that refuses a size or leading of zero, below zero or NaN, which had crashed the terminal.

- Round 1, d7e25fad: FAIL. Blockers: both new terminal stories imported `Terminal` on wasm, where it is not built; a positive leading such as 0.01 still rounded a cell to 0 px and crashed the terminal. Needs fix: a cell-only change never reached the PTY, since `resize` returned on unchanged rows and columns; the diff test passed with the builders as no-ops; the CHANGELOG named the theme's leading for the editor's 1.6, a gutter that only widens, and a host's initial title.
- Round 2, b8eaa2ec: FAIL. Blocker: `line_height(f32::MAX)` made an infinite row. Needs fix: the PTY test reads `sent_cell`, not the PTY; the two stories, now native only, have no site captures. Resolved: the wasm gate, the hairline floor, the re-sent cell, the diff test, the copy.
- Round 3, 861fb30e: FAIL. Blocker: two accepted values of 1e19 still overflow a later row's offset (`paint.rs:75`, the diff's list extent). Needs fix, unchanged from round 2: the PTY test, the site captures (`scripts/shots.py` crops a macOS 2× window; a Windows run here cut the stories, so they wait for the owner's Mac). T99's title behaviour and copy hold. Marked [!].

## T101, 2026-12-15

PR #47 (a diff viewer washes search hits), merged; the lead first made a span reversed, past its line or inside a character logged and left unwashed, which had crashed the viewer.

- Round 1, df1d014a: FAIL. Blockers: `FindSpan::row` was the viewer's private row index, which a host cannot compute (hunk headers, fold rows and no-newline notes take rows); a plain hit overlapping the current one could cover it, as washes layered by start offset. Needs fix: no test pinned a valid hit to its drawn row and pane. Registered: a host's own `DiffLine::words` reached gpui unchecked (before PR #47).
- Round 2, 6b0ecf54: PASS. A hit names its side and that side's line number; fixed layers (syntax, words, hits, current hit, selection); painted-quad tests per row and pane, each failing under its mutation; words take the same check. Nit: TASKS' wording, fixed.

## T102–T109, 2026-12-15

PRs #48–#55 (icefery), merged; before review the lead made an OSC 8 link open only `http`, `https` or `file` (a protocol handler had opened like a URL) and logged a failed search.

- Round 1, 8e748f9b: T104, T105 PASS; the rest FAIL. Blockers: an unbounded `tab_size` overflowed capacity; the IME's box for a tab ran past a hint after it; a find's current match was kept by its ordinal, naming another match after output; a link the view's edge cut was offered truncated. Needs fix: the gallery's custom-body row took a click the keyboard could not; a new cell height kept the old hover; the process id test skipped Windows and an ended program kept its id. Registered: a pressable `ListItem` is no Tab stop (T110, before PR #49).
- Round 2, 32e89642: T103, T104, T105, T106, T108 PASS. FAIL: `tab_size(257)` panicked, a breaking precondition; the edge guard asked for whitespace and hid whole links a quote ends; a step trusted the Wakeup to mark matches stale, and every dirty draw scanned the whole history under the grid's lock.
- Round 3, 7ab401fa, the last: T102 PASS. FAIL: T107, a URL cut inside its scheme at the top edge was offered as a path; T109, a draw searching only the rows in view lit whole words the edge cut and left a find with no match at a count of zero, so the find box could not step.
- After round 3, 7919b706, not reviewed: scheme starts join the edge probes, with a test failing under each; a draw searches the whole grid again, as round 1 did, with a failing-first test for a first match. Left for the owner: a dirty draw scans the whole grid under the lock (8–13 ms over 10,000 lines in release).

## T100, 2026-12-16

- Round 1, a8565ad5 with ely-gpui-pre d5b4fb10: the five baselines match crates.io and the 83 replays match their 0.3.16 commits. FAIL: the Kit guide's `gpui-kit = "0.12"` and README's Kit 0.13.0 named Kits on `gpui-pre`; ElyOffice's deny failed on a second ashpd and zbus (oo7 0.7) and two stale skips; ElyOffice's compatibility list still named gpui-pre. Needs fix: ElyOffice's standing rules and UPSTREAM.md, T100's owner clause.
- Round 2, ely-gpui-pre c8ea0b55 (oo7 0.6): every round-1 finding fixed; FAIL on T111 alone, ELYTerminal's lock still held the local path sources.
- Round 3, T111, ElyOffice 1046ce20 and ELYTerminal 69d30fb (Ely bf1d9a19): the move PASS, locks `--locked` at c8ea0b55 and bf1d9a19, each vendored patch still used, ELYTerminal `cargo verify` exit 0. FAIL on the texts alone: ELYTerminal's TASKS.md check is left for its lead, not changed; ElyOffice's PR named the deny comment but not the two skips removed. Both fixed before posting.

## T112, 2026-12-17

- Round 1, the working tree over 22e9664f: FAIL. The track's `opacity(presence)` multiplies the thumb's alpha below the line; a custom palette with a white ground and black cards took no one thumb (1:1 on the cards); a fill solved to the threshold fell under it once an 8-bit target rounded the blend; the tests called `thumb_fills` alone, so neither `ScrollArea`'s forwarding nor the drag's fill was held; ticked T101–T108 kept "waits on T100".
- Round 2: the promise is a fully shown thumb's, written in `presence`, `over`, CHANGELOG and T112; a palette whose fills take no one thumb is drawn for its ground with one error logged; the blend is rounded both ways; a test-only recorder fed widget tests. FAIL: the fallback checked 3:1, so a #666666 card kept a busy thumb at 3.66:1; the ground was not stored in 8 bits (a 0.2804 grey ground under the light theme drew 2.977:1); the recorder read the value before the element did; `over`'s rustdoc lacked "fully shown".
- Round 3: the fallback checks 4.5:1; the ground is stored in 8 bits, rounded all down and all up; the thumb tests use their own 8-bit model and sweep 1001 greys. FAIL: a ground's channels round independently (136.9, 12.1, 23.8 under the light theme drew 2.992:1); the hover test read a saved refinement, not what painted.
- Round 4: the ground is stored to the nearest byte per channel; a sweep of 2000 seeded colors; widget tests read `window.painted_quads()` at the thumb's bounds, hovered, at rest and dragged; the recorder is gone. FAIL: D3D11 lets FLOAT→UNORM land 0.6 of a step off, so 136.45 may store as 137 and draw 2.992:1.
- Round 5: `shown` stores each ground channel floor or ceiling, all eight ways, then rounds the blend all down and all up; the tests' model takes every byte within 0.6 of a step for the ground and the blend, and holds both colored counterexamples. PASS. Every new test fails on the mutation it guards: the old fixed fills, the fallback at 3:1, an unrounded or nearest-only ground, `.bg(idle)`, an idle or missing hover, and `ScrollArea` dropping `over`.

## T113–T117, 2026-12-17

PRs #57–#61 (icefery), merged; the lead resolved their conflicts (a gutter column moves unwrapped text where wrapped text starts) and, in 164ae107, made the editor scroll sideways only when a row is wider than the view, after #58 broke four ely-documents tests.

- Round 1, 164ae107: FAIL. Blockers: Blame's author, date and subject reached gpui's single-line shaper with line breaks and panicked; the editor's width cache missed inlays an edit moved onto a kept line; in Split a folded old-side header lost its control; every split row wrote its full bounds to one cell, flipping it and asking for frames forever; viewer.rs had 1191 lines; with `on_line` a pickable split side's extra border broke the gutter strip. Needs fix: a blame button with only a date had an empty name; only the first split row held the splitter's Tab stop, lost once scrolled away; the sideways branch compared an unsnapped width the X range snapped.
- Round 2, the working tree over 164ae107: T114, T115, T117 PASS. FAIL: T113, an avatar-only head kept an empty name; T116, the splitter overlay outlived the last split rows, still focusable.
- Round 3: a name falls back to the commit, and a head with none is no button; the divider stands only while a shown row splits. PASS. Committed as 23ae93f0.
- After the push, CI run 50124344572 failed `api` (ScrollbarVisibility's four derived methods missing from api/ely-core.txt) and `bench` (`editor_typing_10k_lines` +54.5% over 11be6d25: #58's width cache walked every line through a fresh map on each key). Round 4: the snapshot gains the four lines; the cache updates in place under an id hasher, prunes past twice the rows, and keys a line's inlays by binary search; locally 4.00 ms to 2.46 ms. PASS.

## T118, T119, 2026-12-17

Issues #62 and #63 (Raiden-MeixElysia), both on what #57 and #58 brought in. Reviewed as the working tree over 1709da4b.

- Round 1: T119 PASS. T118 FAIL: with the style fingerprint gone, a host's highlighter that turned a line bold over the same text kept the old width, so the sideways range stopped short of the line's end; a line of rustdoc did not mend that.
- Round 2: a drawn line whose laid-out width is not the cached one drops the widths after the draw and measures again. FAIL: a ghost's last row, which holds source text, and a pinned header draw the highlighter too and had no such check. Accepted: a line off screen is measured again once it draws.
- Round 3, the last: ghost rows and pinned headers take the check. FAIL: a header a multi-line ghost splits is pinned whole, while the check read the text before the ghost alone.
- After round 3, not reviewed: where headers pin, a split header's whole line counts in the range and is checked as it draws; its test fails without it at both split points, one of them with no style change. `tests/restyle.rs` holds five cases with a text system that draws bold wider.
- Round 4, at the owner's word, at 8b1b4d43: a split header counts whole in the range, and its check and its draw share one source; a settled frame runs the highlighter at most once more per pinned header, three at most. PASS.

## T120, 2026-12-17

CI run 50192975811 on c53b7384: the macOS gate died with SIGSEGV in ely-editor's tests, on the first run and the rerun. Reviewed as the working tree over c53b7384.

- Round 1: the five tests of `tests/restyle.rs` quit through the window's own context, which `quit` frees before it reads it; they quit through the app's context, no assertion changed, and no other test calls `quit` on a window's context. PASS.

## T121–T125, 2026-12-18

PRs #64, #65 and #67 (icefery), merged locally; issues #66 and #68 (Raiden-MeixElysia), from their patches. Reviewed as the working tree over 02a6776c.

- Round 1: T121 PASS. FAIL: T122, a selected split row kept a seam and a second color; T123, a move within the pressed glyph after a double click cut the selection back; T124, a break split a relation from its scripts; T125, a box written with a tab did not flip, Preview had no undo for a flip, and a box was not named by its item's picture.
- Round 2: a picked split line washes in the selection color alone, its rows touching; a multi-click holds until the pointer leaves the pressed glyph; a pending cut waits for a relation's scripts; tabs flip, Preview undoes its own flips, a picture's alt names the box. T121–T123 PASS. FAIL: T124, Unicode scripts and a command's braced arguments were still cut; T125, Preview's undo, which matched the text, took back a host edit that left the same text, and a press on an empty stack cleared the other way.
- Round 3, the last: Unicode scripts and braced arguments stay with the relation; Preview's flips are kept against the document's change count; an empty stack returns. FAIL: T124, `ᵢ` (in RaTeX's table, not in the range) and `\mathrm n` were still cut; T125, after two flips the first undo moved the count and the second found it stale.
- After round 3, not reviewed: a Unicode script is any RaTeX maps, read from `ratex_parser::unicode_sup_sub`; a relation whose script is a command keeps no cut, its arguments unknown here; Preview counts its flips to undo and redo against one change count, which each step moves on. Each change has a test that failed before it.

## T126–T130, 2026-12-19

PRs #69–#73 (icefery), merged on `main` by the lead. #70's head carries #73's move of the gutter, note, wash and divider helpers to `viewer/paint.rs`; #73's blame columns go onto #70's `viewer.rs`, its three `GutterColumn::render` calls through one `blame_cell`, so the file stays at 1000 lines; the gallery's git script, its stories and `stories.json` keep both sides. Reviewed as `92ad95f1` and the working tree over it.

- Round 1: T126, T128, T129, T130 PASS. T127 FAIL: `on_axis` held a sideways wheel off the rows with no scrollbars, where it had scrolled them; and the split panes shared one sideways offset, which T127's line, the lead's own words, had said was per pane. The PR shares it by design, each pane clamped to its code; T127's line now says so.
- Round 2: `on_axis` only while `scrollbar_style` is set; `without_scrollbars_a_sideways_wheel_still_scrolls_the_rows` fails without it. The shared offset clamps a short pane and never pulls a long one back. PASS.
- After round 2, for the gate's raw px scan: #70's 1px border in `viewer/measure.rs` reads the theme's hairline, and the split handle's 8px floor the theme's scrollbar track (12px at the default scale, the same handle).

## T131–T132, 2026-12-20

Issues #74 and #75 (Raiden-MeixElysia, for ElyOffice#255 and PR #257). Advisor (a) before the work: `SplashScreen::open` does not go through `open_hosted`, so it takes the rem itself; `Bounds::centered` already holds a size to the display's visible bounds, so no second cap; `set_client_corner_radii` only feeds Wayland's blur region at `c8ea0b55`, so no test claims it, and the opaque region waits on ely-gpui-pre#2; the shadow bound is checked as `blur <= inset / 3` with offset and spread zero, not by a sum at float equality.

- Round 1: T131 PASS. T132 FAIL: `open_hosted`'s first rustdoc line said the window opens at the base rem.
- Round 2: the line says the window opens at `rem` and `size` is its size at the base rem. PASS.

## T133–T135, 2026-12-20

PRs #76–#78 (icefery), one commit each on `0dbb432e`, merged on `main` by the lead in order. #77's `CONTEXT` and `On*` aliases stay in `options.rs`; #77's highlighter reaches #78's `paint::Side` as a field and the unified `code(` call; `CHANGELOG.md` keeps every line; `stories.json` is rerun by `scripts/stories.py`. Reviewed as `e6d70161` and the working tree over it.

- Advisor (a): split, order and conflict plan right. Fixes taken before review: #77's host spans pass through `fits`, so one off its line logs and is dropped (`a_host_span_off_the_line_is_dropped` fails without it); #78's blame shell reserves and draws the theme's `hairline`, not a raw `px(1.0)`; `Side::render`'s ten arguments are `SideRow`, the `too_many_arguments` allow gone; #77's CHANGELOG line says the host keeps one `Rc`. `MeasuredDiff` keeps no gutter key: code widths do not read the gutter. The shared fake text system in `tests/` stays as the PRs wrote it.
- Round 1: T133, T134, T135 PASS.

## T136, 2026-12-21

The five gpui revs move from `c8ea0b55` to `ade769f7`, the head ELYTerminal and ElyOffice already pin. Reviewed as the working tree over `c7709f71`.

- Advisor (a): plan right; the default `ResizeBorder` keeps the new opaque promise. Taken: the CHANGELOG says an `Opaque` window must paint every pixel inside its client inset; a look on a real Wayland session, since verify and CI run Linux on X11. Not taken: a sentence on `ResizeBorder::glass`, whose rustdoc already says a see-through window.
- Manual look, not gate evidence: Omarchy's Hyprland, `WAYLAND_DEBUG=1`, a temporary relay hiding the decoration protocol and the tiled and maximized states, a temporary example with one opaque `ResizeBorder` window. Geometry `10, 10, 1280, 800`; the opaque region starts at 11 px, 1278 px wide, narrower at the corners. Not checked on GNOME.
- Round 1: PASS.

## T137, 2026-12-22

Issue #79 (Raiden-MeixElysia, for ELYTerminal#139). Reviewed as the working tree over `c7fe5bf6`, by the patch's sha256.

- Advisor (a): shape right; `SearchPalette` and `NavigationMenu` stay as they are, and the rustdoc says where chords draw. Taken: a switcher row with keys and no note draws its keys; no half-row cap in `marked_row`, whose popup is auto-width; the note wraps together with the chords; selectors on the note; tests set the platform; two sessions of the gallery's story show keys.
- Round 1, `d2ec0f89`: FAIL. In a list of fixed width, long chords left an option's label 0 px.
- Round 2, `0ae2e131`: a row with keys keeps its label half of `label_width`, and the note and chords wrap in one shrinkable group, `Choice::keyed_end`, shared with the switcher. The reviewer's case and a long note beside a chord are tests; both failed before. PASS.

## T138, 2026-12-22

ElyOffice#267 (its R30.57 b). Reviewed as the working tree over `fab09897`, together with ElyOffice's use of it.

- Advisor: two public methods are the right split. Taken: a step is held to the measured text, since gpui's `ListState::scroll_by` jumps to the last item past it; no half-pixel tolerance in the public interface; Split tells zeros; the rustdoc says the numbers are no place in the whole text.
- Round 1: no defect here; one in ElyOffice's use, where f32 drops a one-pixel step far down a source.
- Round 2: PASS.

## T139, 2026-12-23

Issue #80 (scarletkc). Reviewed as the working tree over `d1f40b8b`, by the patch's sha256.

- Advisor (a): plan right; one switch for both strips, the mail list and the Markdown document keep their own, no gallery story. Taken: the rustdoc says a shown bar's strip takes presses with the gutter off; the thumb test keeps the bars shown.
- Round 1, `2d493f79`: PASS.

## T140, 2026-12-25

- Reviewer: ElyOffice's session, its R30.107.
- Round 1, `b9ea75c1..6f852d37`: FAIL. The timed test had been turned to counted steps, and `crates/ely-core/AGENTS.md` still listed it among the tests that read a clock.
- Round 2, `6c2c32c4`: FAIL. The owner kept that test's 2 s ceiling on 2026-12-10 (T83), so a model may not replace it. The file split was found line for line the same.
- Advisor: go back to `47efd74d`, the split alone; `6f852d37` and `6c2c32c4` were never pushed and are dropped; report the failure in `TASKS.md`.
- Round 3, `b9ea75c1..dcdf2588`: FAIL, on the record alone. The rerun rule did not say where its count starts, and a passing test prints no time to write down. The split and the restored test were found right. Fixed in the commit after it, reviewed as ElyOffice's R30.108.

## T143, T144, T146 (Linux x86_64), 2026-12-25

- Round 1, `48d5db5e..e39f9810`: T143 PASS, T146's part PASS, T144 FAIL. System packages not pinned; tar's exit code lost; a `grep` error read as an absent group; a download retry; the item still asked for lavapipe.
- Round 2, `e39f9810..e1fdbe4f`: T146's part PASS, T144 FAIL. The five are fixed; a rerun after a failed `dnf` appended the `ssh_keys` group again. Noted, not held against it: a finished root is not compared with the package list again.
- Advisor: the marker that guards writes that cannot repeat falls last, so a root without `.packages` is dropped whole and built anew.
- Round 3, `e1fdbe4f..be442b13`: T144 PASS, T146's part PASS, on a third empty machine with `dnf` killed midway.

## T142, the script, 2026-12-25

- Round 1, `48d5db5e..fd9f3d20`: FAIL. `forked()` lost the exit code of a failed `cargo --version`. The pinned packages, the failure paths of apt, both downloads' hashes and T146's `debian:12` container on GitHub's machine are accepted.
- Round 2, `fd9f3d20..6e51bfc2`: PASS, the same fix in T144's `scripts/machine-linux.sh` too. T142 itself is judged with the arm64 gate's result.
- Round 3, `6e51bfc2..b5de877d`, the records: T142 PASS, T144 and T146's Linux x86_64 part still PASS.

## T146, the arm64 trial's workflow, 2026-12-25

- Round 1, `c90bd6cf..a8b71231`: FAIL. The step that always runs also hashed the shots, so an early failure failed twice. The record of T145 read as if all 281 denials were undone; 275 are.
- Round 2, `a8b71231..f84d269c`: PASS, the workflow and the count.
- Round 3, `f84d269c..0f3424f3`: T146's arm64 part PASS, checked against the run's own log. T146 waits on Windows.

## T141 and the records of 2026-12-26

- Round 1, `7b26916d..0c1a7e7a`: T141 PASS. The records FAIL: T147 still asked for a job on `ely-linux-arm64`, which its new line says is not registered, and T148 depends on T147.
- Round 2, `0c1a7e7a..5cb14459`: PASS. T147 asks for the two x86_64 runners alone, and T145, T147 and T148 no longer wait on each other in a loop.

## Scan 2026-12-26T17:00Z

- Round 1, `44f2b251..ec746e68`: FAIL. The line said the Mac's tunnel was up; a ping and an accepted TCP connection show its address alone answers. Every other fact holds.
- Round 2, `ec746e68..287ca3ee`: PASS.

## T87, T124, T125 (fourth round), T151, 2026-12-27

- Round 1, `b83fac08..d920d253`: T151 PASS on code and record. FAIL: T87, a write-back the editor refuses still counted, since a prefix of the old text passed the check, so a later waiting block lapsed; T124, `a \to^\frac-1 b` was cut inside the fraction's arguments and the piece's added `{}` filled the empty one; T125, `CodeEditor::can_redo` had no CHANGELOG line.
- After it: one `write` counts a change only when the editor's text changed, for write-backs and replacements, and a replacement while read only is refused before it moves the open block; a piece ends in `\mathord{}`, which TeX takes as no argument, so a cut inside one fails the piece and the formula stays whole. Each has a test that failed before it.
- Round 2, `d920d253..2fda31d9`: T87, T125 PASS. FAIL: T124, `a \to^` followed by `x`, U+0307 and `_i b` was cut between the `x` and the U+0307, which RaTeX lexes as one token (the precomposed U+1E8B is one character and was not cut); both pieces parsed and the subscript left the arrow.
- After it, on the advisor's judgment: the cuts came from a hand-written reading of TeX, and the net asked only whether each piece parses. A formula now breaks only where its pieces' syntax trees, joined, are the whole's, and never across a top-level `\\`; the cuts are kept until the formula changes. Every run of up to four of 23 tokens is checked: of the 15592 the old scan cut, 4504 fail the new check. That counts pieces that do not parse, which the old code already drew whole, so it is not the number drawn wrong; that number was not taken. Left as they are: a script with a combining mark keeps its formula whole; a sign before a relation, a piece that opens with a relation, comma or closer, may space differently; pieces of unlike height were not checked for a shared baseline.
- Round 3, the last, `2fda31d9..c229d003`: T124 PASS on code. FAIL on this record alone: round 2's example was written with the precomposed letter, and 4504 was given as formulas misread. Both are corrected above; the correction goes to review with the next batch.

## T96c, 2026-12-27

- Round 1, `2569e197..21f854a5`: the code, `logged_enum!`'s field, T124's corrected record and the ticks on T87, T124 and T125 PASS. FAIL: the task line said every refused site logs an index, a count or an enum, though some log a fixed event alone; the new `Logged` impl for `CellAt` took `OpenCell`'s doc comment.
- After it: the line says so, and the comment is back on `OpenCell`.
- Round 2, `21f854a5..5d273417`: PASS. The full `cargo verify` runs once, after T96's last batch.

## T96d, 2026-12-27

- Round 1, `c0dafa0b..450401ca`: the log lines, their indices, the control flow and the two hidden functions PASS. FAIL: the task line gave 221 as the calls with an argument; it is every call, 178 with an argument and 43 fixed. Noted, older than the batch: two lines in `ely-generative` called bytes characters, and `filters.rs` gave the pattern's length as the glob's.
- After it: the count is right, and the three lines say what they measure.
- Round 2, `450401ca..9ca4ed08`: PASS. The macOS build of `ely-misc` and the full `cargo verify` are still to run.

## T96e, 2026-12-27

- Round 1, `d5a708de..76436f99`: the log lines, their indices, the behavior besides logs and the three `logged_enum!` lists PASS. FAIL: the task line said a list's line carries its id where it has one; the container list, the query history and the connection manager have an id and do not log it. Noted, older than the batch: the query history and the connection manager log a run or an open with no handler set.
- After it: the task line says which lists log no id. The noted lines stay as they were.
- Round 2, `76436f99..c486f6c3`: PASS.

## T96f, 2026-12-27

- Round 1, `7d771cd4..a97b9587`: the indices, the behavior besides logs and the nine `logged_enum!` lists PASS. FAIL: `SyntaxThemePicker` logged the name of a theme the host gives, a `&'static str` in a public field; `ely-desktop` and `ely-terminal` import `debug` where wasm leaves no use of it, which the web lint refuses; `ely-gpui-component` had no ban, though the task line said every library crate holds it. Noted, older than the batch: the order entry logs an order with no `on_submit` set.
- After it: the picker logs the theme's index; the two imports are off wasm, and the gate's web lint, which failed on them, passes; the root has the ban, a call to `emit` from `src/lib.rs` was refused by it, and the gallery has a `clippy.toml` of its own with no ban. The noted line stays as it was.
- Round 2, `a97b9587..2f369088`: PASS. The noted line in the order entry stays noted.

## T96, T151 and the scan of 2026-12-27T05:00Z

- Round 1, `6948f9fa..ba399b4f`: PASS, both ticks and the scan record. The run on `ely-windows` was checked against ElyOffice's report, not against its log.

## T147, the look at the two machines, 2026-12-27

- Round 1, `7c9193aa..18021688`: the trigger, permissions, credentials and time limit, the Git Bash paths, T147's record and the black-shot line PASS. FAIL: `sudo -n true` refused does not show an account without sudo, since one that needs a password is refused too; the Pillow probe could write `__pycache__` beside it; a missing `free` would end the job, where a missing tool is only listed; T148 let a push and a start by hand alone onto the machines, yet kept the showcase's check, which a schedule starts, there.
- After it: the job also fails on a group that gives root, and says what it cannot see; Python writes no bytecode; memory and processors come from `/proc`; T148 names the schedule, `main`'s own code, for the Linux machine.
- Round 2, `18021688..47c1df23`: the bytecode, the missing tools, T148's rule and round 1's record PASS. FAIL: the job still said more than it checked, since a refused `sudo -n true` leaves out a rule for one command and the list of groups leaves out others; the loop over `id -nG` hid a failure of `id`.
- The advisor, after it: an account cannot show from inside what it lacks, and T147 asks for something else, that it cannot read the credentials or the checkout. The job prints facts and no conclusion, and fails on `sudo -n true` alone, whose success is evidence; ElyOffice's session reads the rights on the machines. The same fault in four other lines (a tool not on `PATH` read as missing, any failure of `git config`, of the Pillow import or of `dpkg-query` read as absence) goes too: the first now says `not on PATH`, the other three print the exit status.
- Round 3, `47c1df23..3e156921`: the workflow and T147's record PASS. FAIL on this file alone: it said all four lines print an exit status, and the tools' line prints a path or `not on PATH`; corrected above.

## T148, the one-colour shot, and T147's path, 2026-12-27

- Round 1, `3e156921..36567eb9`: the rule, the look's path to cargo and the records PASS. FAIL: the test's runs took over the job's `GITHUB_STEP_SUMMARY`, so 15 made-up reports, 14 of them failing, would stand in the real job's summary.
- After it: the test drops that variable for the runs it starts; with it set, the summary file stays empty.
- Round 2, `36567eb9..0456d2c4`: PASS.

## T152, zbus, 2026-12-27

- Round 1, `2b474c1f..5bdbe1be`: the fix, the published copy and T147's record PASS. FAIL: `cargo verify` never runs `crates/ely-desktop/tests/`, so the new test guarded nothing; the changelog had the whole message ignored, where only the unknown field or flag is; `README.md` and the installation page left the `zbus` patch out.
- After it: the test is `ely-desktop`'s unit test `native::bus`, which the gate's `--lib` runs; the writer wrote the changelog line again and the two documents' words; both examples patch `zbus`, and `README.md`'s, with Ely taken from the local repository, resolves to the fixed copy.
- Round 2, `5bdbe1be..61589473`: PASS. Noted: the install examples have never had the `pulldown-cmark` patch.

## T147 and T148, the first job, and T152's end, 2026-12-27

- Round 1, `msrv`'s move to `ely-linux-x64`, not pushed: the runner's choice, the check names, the permissions, the ADR and the documents PASS. FAIL: the version check's pipe hid `rustc`'s own failure, since a step without `shell: bash` has no `pipefail`; the record let `main`'s jobs move before T147's condition was settled.
- After it: the step names `shell: bash`; a stand-in `rustc` that prints 1.100.1 and exits 42 passed before and exits 42 now, and one that prints 1.101.0 fails. The move is held back until T147 is settled.
- Round 2: PASS, with T152's end and the scan of 2026-12-27T17:00Z. After it, before the push, the detail of the machines' accounts was taken out of these public files.

## Scan 2026-12-28T05:00Z

- Round 1, `168d2dc4..a9230b28`: PASS, the scan record alone.
