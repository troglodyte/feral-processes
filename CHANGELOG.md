# Changelog

Release notes for [feral-processes](README.md).

Versions follow [semantic versioning](https://semver.org). While the project
is `0.x`, a **breaking** change bumps the minor version and a compatible one
bumps the patch. For a single-player game with no public API, "breaking"
means one thing above all: **a save-format bump**, where existing saves stop
loading (see `save::SAVE_FORMAT_VERSION`). Every crate in the workspace
shares one version, set in the root `Cargo.toml`.

At `1.x` and beyond the same definition of "breaking" moves up a level: a
save-format bump takes the **major**, new content or a new feature takes the
**minor**, and a fix or a balance retune takes the **patch**. The rule that
survives the boundary is the one that matters — what counts as breaking is
decided by what happens to a player's save, not by what happens to a type
signature.

**A release is cut per change that lands on `main`, not per batch.** A
feature or fix merged to `main` bumps the version, gets its own section
below, and is tagged; commits on a branch stay unversioned until they land.
This is a correction, adopted after `0.3.0` — everything from `v0.2.0` to
`v0.3.0` accumulated in a single `Unreleased` section over 2,200 lines long,
which is a changelog nobody can read and a version number that says nothing
about what is installed.

**An entry is a claim a player can check, then the reason it matters.** The
bold sentence says what is different from the outside — what you can now do,
or what has stopped going wrong — in the words the game itself uses, and it
never names a type, a function or a field. One or two sentences follow it:
what was wrong before, and what is different now. Naming code in *those* is
fine where it is the clearest thing to say.

From `0.13.58` to `0.13.160` the bold claim was the whole entry, on the
argument that the explanation lives in the commit message and the memory
graph's seam arguments. It does — but the claim was the *conclusion* of that
explanation, and a conclusion with its premises removed is a riddle. Those
entries could only be read by someone who already knew the code, which is
nobody the changelog is for. The ten most recent sections were rewritten
under this rule on 2026-09-11; the rest stand as written.

Older releases are split across three more files, because GitHub stops
rendering a Markdown file somewhere between 238 KB and 296 KB and this one
had reached 669 KB:

- [CHANGELOG-0.13.md](CHANGELOG-0.13.md) — `0.13.99` back to `0.13.0`
- [CHANGELOG-0.4-to-0.12.md](CHANGELOG-0.4-to-0.12.md) — `0.12.0` back to
  `0.4.0`
- [CHANGELOG-0.3-and-earlier.md](CHANGELOG-0.3-and-earlier.md) — `0.3.4`
  back to the entries below `0.2.0`, which predate versioning and are kept
  as written, newest first, separated by a rule

When this file passes 200 KB, move its oldest releases into a new file of
the same kind and list it here.

## 0.21.62

**Three screens no longer leave you on a dead page.** Ordering `[A]ll attack` and being refused, pressing Esc after `[S]` in the pack with several traders in range, and running a routine that needs a cell to aim from when you have none each opened a page that could only close. You now stay on the target picker, return to the pack, and stay on the routine list. Each screen now carries the choices it was opened with, so it cannot open without them.

## 0.21.61

**The camera no longer follows the wrong program after you leave or load a run.** If you were watching a program when you left, the camera could pick up an unrelated one in the next run. Everything that belongs to one run is now kept together and dropped with it, so nothing left half-done on a screen carries over either.

## 0.21.60

**A Status part now names its condition the way battle does and says what it does**, for example "Locked (can't have Integrity restored)". Before, the part's research text, label and the routines built from it used words found nowhere else in the game: "a repair lock", "a stall", "exposure", "throttling". Weapon status riders and exploits in gear crafting use the same wording now.

**The Breed page tells you up front when you have no Breeding Seed.** Before, you could pick both parents and only be refused on the confirm page. Now the first page shows a line saying you need a seed and that wild programs drop them, and picking the first parent refuses straight away.

**Moving the pointer onto a control plays a soft tick.** This covers list rows, tabs, the page list, keycaps, the "n more" markers and the sprite editor's buttons and swatches. Map tiles, the drawing canvas and empty background stay silent, and so does dragging.

## 0.21.59

**The alert board no longer fills up with "has no one at it" while a machine is working normally.** A worker walking off to drop its output used to post that alert on every trip. In real saves it made up 80–92% of everything the board received, and one row had reached ×3,255. A worker that cannot get back to its machine still shows as "cut off".

**A machine's stall alert now leaves the board once the machine runs again**, or once nobody is assigned to it. The board lists what is still wrong. Other alerts still stay until you dismiss them.

**A floor job that runs short of materials now says so once, with a count**, for example "Your crew can't finish 11 floor tiles — each needs 3 Blank Substrate to spare." It used to log one line per tile, and log a tile again whenever stock arrived and ran out before the crew could use it. A single tile is still named by its coordinates.

**Fewer routine lines in the base log.** A finished floor tile, a program loading the Teardown Rig and a program leaving the Repair Bay no longer log a line. "The rig strips …" and "… breaks off for repairs" still do.

## 0.21.58

**The research tree now draws inside the `b` page instead of over it, and Esc, or Left from the tree's left edge, takes you back to the page list.** Before, the tree was drawn over the report. Now it sits inside the page like every other tab, and it takes no keys while the page list has focus.

**Town labels on the rail show which way each town lies from your base, for example "Tally Yard SE".** The page title still spells the direction out in words.

**The Roster's first tab is now called Party and shows your party in full, with the programs you could bring along listed below as a short bench, one line each.** Your base staff in full detail live on `b`'s Staff page, so the Roster no longer repeats them.

**Hub pages no longer draw their own key footer; the key bar along the bottom names every key that works.** That now includes `T` to train and `U` to unlock in Research, `S` to send and `B` to breed. The bar calls the page list "list" ("← list", "Esc list"). Sorties and a bay's Info tab used to draw a footer of their own as well, and with a Deploy category open the bar now says Esc goes back.

## 0.21.57

**The base report (`b`) now holds everything about your base, your jobs and the places you trade with, grouped under BASE, JOBS, TOWNS, OUTPOSTS and TRAFFIC.** Pages that used to be separate menus are now tabs of one page. Build holds Deploy, Build orders, Dig and Floor. Research holds Projects, Routines, Affixes, Weapons and Study. Production, Stock and Staff gain the pages they used to launch. A new Contracts page shows the contracts you hold beside the Board, and a town job you hold is the same contract on that town's Jobs tab. Abandon it from either place and it is gone from both. The sites list is gone: towns, outposts, caravans and sorties are pages of `b`, which opens anywhere, and `w` opens it on the site beside you. If the page you are on disappears, for example a contract delivered or an outpost lost, you land on the next page in its section.

**The inventory (`i`) is now grouped under YOU, PARTY, PROGRAMS and BESIDE YOU, and the structure screen is part of it.** Each party member has their own page. Each structure next to you gets an entry whose tabs are that structure's pages, and its Info tab has `W` to work it, `U` to upgrade it and `X` to demolish it. `i` opens on the structure beside you if there is one, and `c` opens it on that structure.

**You can use the mouse on every report.** Click a page in the list to turn to it, a tab name to switch tabs, or a row to select it. Clicking the selected row again, or double-clicking, is `Enter`. A key in the keybar does what pressing it does, the "more" markers scroll, and the wheel moves the selection. Whatever is under the pointer is tinted. The sprite editor and the map now read the mouse the same way: a click on the map still walks or aims at the tile where you release it, and a stroke in the sprite editor must start on the canvas.

## 0.21.55

**Report pages now name their tabs, and every report steps through them the same way.** A page with more than one tab shows their names beside its title, with the current one highlighted and in brackets; dots appear only if the names would not fit. `Tab` and `Shift+Tab` move between a page's tabs, `[` and `]` move between pages, and `{` and `}` jump to the next or previous section. `←` and `→` no longer change tabs: inside a page they belong to the row, and `←` from the left edge goes back to the page list. A text filter keeps the braces while it is typed or applied. The keybar teaches the new keys. On the structure screen `Tab` still moves to the next structure, and `Shift+Tab` now goes to the previous one. Off a report, `Shift+Tab` does what `Tab` does.

## 0.21.54

**The base AI no longer shows a health bar after it fuses with its Research Station.** A program that was hurt when the base AI claimed it carried that wound into the fusion, and since nothing damages or repairs it after that, the map showed it as hurt staff forever. Fusing now restores it to full Integrity, and a save where this already happened is fixed when it loads.

## 0.21.53

**Staffing structures now has its own page on the base report, and it lists only the structures your factory runs on.** The page that used to be called Staffing is now Duties, the table of which programs take which kinds of job. The new Staffing page right after it holds the structure list: machines, resource nodes, Teardown Rigs and Holding Cells, with a production line shown as one row. Walls, doors, shields and the Home are no longer listed, and the staffing popup no longer offers "Keep a guard on this". A base with nothing a program can work says so instead of showing an empty list.

## 0.21.52

**A game now starts at x2 speed.** At x1 the world ran too slowly to start a run on. The status bar shows x2 from the first moment. `,` still cycles the speed, now x2, x4, x1 and back to x2, so the slower speed is one more press away. The speed is not saved, so every launch starts at x2.

## 0.21.51

**Contract Brokers now sometimes offer a bounty: hunt one named program and the escort running with it.** From sector 2 on, a Broker's board may add a bounty such as "Bounty: Vesk the Long Wire", with a line saying what the target is and how many programs travel with it. At most one is offered at a time, and you can hold only one. Accepting it places the target out on the map, 25 to 60 tiles from your base, and adds a row to the compass (U) that shows its bearing and distance and follows it as it wanders within a few tiles of where it started.

**Walking into the target starts a fight against it and its whole escort at once.** Nothing is held back and nobody joins later. The target is much tougher than an ordinary program of its kind, and the escort grows with the sector. The battle names the target, and its own row in the roster stands apart from the escort's. Bringing the target down finishes the contract and pays credits and XP well above a Hunt contract, even if some of the escort is still standing. If you flee or are beaten while the target is up, it gets away: the bounty fails, its compass row disappears, and the Broker may offer a different one later. Saves load unchanged, and a held bounty puts its target back where it started after loading or breaching.

## 0.21.50

**Outposts have names instead of coordinates.** A new outpost is named for its direction from your base, such as "Outpost north-east", and a second one in the same direction becomes "Outpost north-east 2". Press N on an outpost's Sites Status tab or its visit page to rename it; Enter keeps the new name, an empty name goes back to the default, and Esc changes nothing. The name shows on the Sites list, routes, cargo, the map, alerts and notices. Long names on the Sites list are cut short at the end. Saves load unchanged, and outposts in older saves get direction names.

## 0.21.49

**A new Sites list, opened with [w] at base or beside a town or outpost, shows every town, city and outpost you know, plus the caravans.** Each town has Status, Goods, Routes, Jobs and Log tabs. Each outpost has Status, Crew, Stock and Log tabs. A Caravans entry shows the next trader and every route under way. Before, this was spread across visit pages and the Relay's Dispatch screen, and you mostly had to walk to a place to read it. Times are given in words ("soon", "a while ago"), never as numbers.

**What you can do from it depends on where you stand.** From base you can travel by relay, send cargo, stop a repeating route, abandon a job, recall crew and repair an outpost. Beside a site you can also trade, read its board, ask for a gift, post a program and take stock. An action you can't use from where you stand still shows, and tells you why when you try it. Leaving a market, board or cargo screen you opened from the list takes you back to the tab you came from.

**Each site keeps a log, and each town remembers the shelf you last saw.** Visits, trades, standing changes, jobs, gifts, routes, raids and outpost events are recorded per site. A town's Goods tab shows its shelf as you last saw it, with how long ago that was. The new Price Feeds research, which needs Dispatch and opens in zone 2, shows every known town's current shelf. Buying still means going there.

**The Relay's Dispatch screen now handles sorties only.** Routes and relay trips to towns and outposts moved to the Sites list, which also lists towns you have found but not yet visited. Saves load unchanged.

## 0.21.48

**A notice about one thing on the map now points at it instead of covering it.** When a program starts going wrong, fuses with the Research Station, joins you from a Holding Cell, or is knocked out at the base, and when "Your Base" is explained, the notice docks to one side, the camera brings the subject into the clear half, and pulsing brackets with a line mark it. If the subject is off the map you are viewing, the notice is centred as before. For a program, [W] Watch closes the notice and follows it; Esc stops following.

**Notices that repeat can be turned off.** [D] Don't show again on a repeating notice stops its screen for good; the alert board entry and log line still appear. Guidance popups keep their own D and T.

**Your outposts now announce themselves.** An outpost growing to a new tier, filling up, declining, being raided or going dark opens a notice that marks it on the map, alongside the alert board entry it already posted. Saves load unchanged.

## 0.21.47

**A Holding Cell now gets a warden on its own, so a prisoner is actually decompiled.** Before, no worker could ever be sent to a cell, so a prisoner sat in it forever and no decompile attempt was ever made. Now, while the cell has power and a prisoner, a free worker comes over and works at it, and goes back to other work once the cell is empty or has no room left for a breakdown's salvage. The cell's sheet shows a progress bar for the current attempt and says when it is waiting for a free worker, and the cell's help, description and research text no longer tell you to post a warden. Saves load unchanged.

## 0.21.46

**Breeding now waits for the Bloodlines research, and the parents walk to the Breeding Bay before the child starts.** Before, the bay could be built from the start, and confirming a pair started the child at once, with nothing happening on the floor. Now Bloodlines, found by study once you reach zone 2, unlocks the bay. After you confirm, both parents walk over, spend about 30 seconds there, and then go back to work. Only then does the child start to incubate, and each parent remembers the other ("Raised a child with"). The visit is called off and the seed goes back to your pack if a parent joins your party, is downed or lost, can't reach the bay, or the bay is taken down. Parents must be at the base to be picked. A bay already standing in a save keeps working, and saves load unchanged.

## 0.21.45

**The Production page now shows how much of each item was used, and what used it.** A new `used` column sits beside `run`, and under each item a line lists where it went: into which product, burnt as fuel, built, mending, and so on, largest first. Each section now shows its top 3 items instead of 5, because every item takes two lines. Saves load unchanged; spending from before this release counts toward `used` but has no breakdown.

## 0.21.44

**The base AI now stands on its Research Station instead of the tile beside it.** Once it fuses, the AI's glyph sits inside the station's outline. A save where the AI already fused beside the station moves it onto the station when the save loads. Saves load unchanged.

## 0.21.43

**A timed field routine, such as Regen or Recharge, can now rerun itself when its buff runs out: press A on the routine list to turn auto-recast on, and the row shows `[auto]`.** The rerun costs the same Power as running it by hand, happens once for a whole-party routine, and also fires during a battle. If the target has left the party the buff fades and auto-recast stays on; if the holder is short of Power, the buff fades and auto-recast turns itself off. A program that is knocked out doesn't rerun anything.

**Resting, or a reboot on Forgiving, now ends every routine buff, timed ones included.** Before, a timed routine buff carried on through a rest; now a rest clears it rather than leaving a buff that could rerun itself afterwards. Buffs from consumables still last through a rest. Saves load unchanged.

## 0.21.42

**When you name a routine or a weapon design, Left and Right now move a blinking cursor through the name, so you can fix a letter in the middle without backspacing to it.** Typing inserts at the cursor and Backspace deletes the letter before it; the name popup lists the arrows in its key hints. With effects turned off the cursor stays lit instead of blinking. Saves load unchanged.

## 0.21.41

**In a battle-map fight, the list of routines to run now shows how far each one reaches, beside its name.** It reads `range 4`, `range 2–5` when it can't be aimed close, or `self` when it only lands on the one running it, so you can pick a routine before the aim cursor tells you the target is out of reach. Each routine's description now sits on its own lines underneath, which stops Emulate's and Respawn's from running off the edge of the box. Saves load unchanged.

## 0.21.40

**Once your base has researched between five and ten projects, your best analyst wakes up as the base AI: it walks to the nearest Research Station, goes quiet for a while, and fuses with it.** From then on it is the only researcher, and that is your only Research Station. It starts at a quarter of that program's old research speed and gets faster the longer it works. It stops at each of its four levels until you choose "Train your AI" in the research list (or press `[T]`) and pin a program for it to take in. Six late projects now need an AI level and read "Seems feasible, but we don't know where to start" until the AI reaches it, and every project costing 40 or more costs half as much again. Idle staff now carry research materials to the AI's station, raids and sieges leave that station alone, and the AI can't join the party, be sold, fused or spent. The awakening, fusion and level-ups arrive as Storyline notifications. Saves load unchanged; an existing save that has already passed the trigger wakes the AI on the first tick.

## 0.21.39

**Pressing `c` beside a Holding Cell now opens a Hold page where you pick a downed program to put in it.** Before, the cell had no page of its own, so `c` skipped it and opened your pack's transfer screen instead, where `+` did nothing. The only way in was the base menu's "Hold a program" row, which still works. Saves load unchanged.

## 0.21.38

**The staff report's Coverage page now says whether your programs actually got to their amenities, not just whether you built enough of them.** Each need's row counts the recent visits that were served, the ones that waited because every place was full, and the ones stranded because the amenity couldn't be reached. A `!` and a cause line ("build a Sandbox", "full: build another…", "unreachable: lay floor to it") appear only when visits were really blocked. The first blocked visit for a need posts one alert naming the amenity, and the alert clears once visits run clean again. Saves load unchanged.

## 0.21.37

**On a battle map, every routine makes a sound when it is run, by your side or the enemy's.** Before, a routine was heard only through the hits and misses it landed, so a debuff, a heal, a summon, a tamper, or an area blast that caught nobody went off in silence. Now each one plays a short rising warble as it goes off, and a routine that does hit still plays its hit or miss after it.

## 0.21.36

**Research now says what it unlocks: a weapon or routine part's entry says what the part does, with its numbers, and gear named in an "Unlocks:" line shows its stats.** Before, every Weapons and Routines entry just read "Learn to craft the X part", and a base-tree entry such as Overclock Cores named the weapon without saying what it hits for. Now Rider: Bleed reads "30% chance a hit leaves bleeding for 2 rounds. Accuracy -1, damage -15%.", and Overclock Cores reads "Unlocks: Overclock Core (5–10 Thermal DMG +3 ATK +4 ACC)". The figures come from the same numbers the Workbench builds with, so they stay right when the game is retuned.

## 0.21.35

**On a battle map, slow programs now move three cells a turn instead of two, and the fastest move five instead of six.** A Construct, Crawler or Sentinel in your party used to take three turns to reach a fight you reach in two, so it often arrived after the fight was mostly over. Every program now reaches the enemy in two turns. The player and average-speed programs still move four. Wild programs move the same way.

## 0.21.34

**The base tab's yellow `!` now marks only a machine that has nothing to supply it.** That means a machine whose recipe needs something no other machine makes, no farm plot grows and no Depot holds. A machine with no program posted is no longer listed; the idle count under PROGRAMS AVAILABLE still counts it.

## 0.21.33

**Power Cells last three times as long, and a Recharger Node or Line Driver holds five of them.** Each cell used to burn out in under a minute and a burner held only two, so your staff spent much of their time carrying cells and a late delivery blacked out the base. A stocked burner now runs for about twelve minutes before anyone needs to bring more, and each delivery fills it.

## 0.21.32

**A Breeding Bay can now be used from the menus.** Standing beside a bay, c opens it with a Breed page, where before it skipped the bay and showed only your downed programs. Once a bay is built, the base report (b) also has a Breed page at the end of its list. Both pages show what the bay is growing above your programs. If you have more than one bay, the base report breeds into the first one with a free slot.

## 0.21.31

**A honeypot left in the field no longer looks like a building waiting to be built.** It used to wear the same caret as a build site. It now draws as a pot, open while it waits and lidded with eyes showing once it has caught a program, and where no picture is drawn it shows `%` instead.

## 0.21.30

**Holding Alt now names each structure as well as what it makes.** A machine's label shows its product with the structure's name on the line below, and a structure that makes nothing, such as a Depot or the Home, shows just its name. Walls and doors stay unlabelled. When the map is too crowded to fit every label, the ones that say what something makes are placed first, so names never push a product off the map.

## 0.21.29

**You and your companions can now be hasted in battle.** A new Haste routine core, built at three versions in the routine crafter, lets a program cover four cells more on the battle map at v1 and eight more at v2 and v3. At v3 it also swings twice with each ordinary attack, on top of any second swing the class already grants. Haste lands on your own side only, even when a group shape also covers hostiles, and a v3 body strikes a structure twice as well. It lasts until the fight ends, a recast keeps the stronger version, and a hasted program shows a double chevron on the map and a "Hasted vN" row in the buffs list.

## 0.21.28

**The Refit Bench now mends any worn gear, slowly, while you stand beside it.** Before, it only touched gear below the low-condition warning, so a bench full of Annealed Cores could leave worn gear alone. Each core now gives the bench 50 repair points, and each point restores one fight of condition, so light wear wastes nothing. The bench mends one point per tick and logs a line when a piece is back to full. The instant refit from the item menu is gone: `R` on a worn copy now shows its condition and the bench's points and cores.

## 0.21.27

**The program picker for building or upgrading a structure no longer lists your party members.** Before, companions showed up with an "(in party)" tag, so one misread row could spend a program you had been training. Now only programs at the base can be picked.

## 0.21.26

**Idle staff now carry a downed program lying on the floor to a Quarantine Rack with room.** Before, they only emptied a Research Station's slot, so a program left on the floor stayed there next to an empty rack. A station's program still goes first, and the last free rack slot is kept for it.

## 0.21.25

**Compiling an item by hand now runs at your chosen game speed.** The progress bar used to fill at normal speed even when you had sped the game up, so at Fast or Fastest it now finishes two or four times sooner. It costs the same game time as before; you just wait less.

## 0.21.24

**Your staff now wear their names on the field.** Since the base moved onto the open field, a program on your staff and a wild program of the same kind looked the same. Every staff program you can see now has a small name tag above it, whether it is at its post, hauling or walking, and wild programs have none. When two tags would overlap, the lower one moves up a row, and if there is still no room it is left off. A program you are studying or holding in a Holding Cell is yours but not working, so it gets no tag; hold Alt to see its name beside it. Holding Alt also hides the staff tags while the room and machine labels show.

## 0.21.23

**The Workbench's Build routine and Build weapon pages show what you're making in a box on the right.** The description, cost and materials used to sit under the part rows, where a long build pushed them off the bottom of the page. They now sit beside the rows, in a faint box that grows and shrinks with them.

**Each part row says how many choices it has, or that nothing is researched.** A row reads `Range (3): none`, or `Proc (nothing researched)` when its list would be empty, so you know which rows to skip without opening each one.

**Coming back from a part list or the name field puts the highlight back on the row you opened.** It used to jump to the top of the page after every pick, so building a routine meant walking back down to the next row each time.

**A new design is named after its Core or Frame.** Pick Heal and the routine is called Heal until you type a name of your own; changing the Core renames it, and a name you typed stays put.

## 0.21.22

**The Study a program screen now says why it wants a program, and what happens to it.** Picking research that needs a subject opens the screen straight away, and the list of base staff used to appear with no explanation. Above the list it now says the research needs a program to study, that it's going to hurt, and that the program won't survive it.

## 0.21.21

**The base report has a Recipes page after Compile.** It lists every item you can make right now, A to Z: what it is for, which recipes use it, what it takes and every place it can be made (each machine, the Workbench, or by hand). A recipe appears once its research is done and its machine is unlocked.

The Build menu now shows a `Makes:` line under each machine naming the recipes it can run. Recipes is no longer a row on the Compile page. Several descriptions still told you to press R beside a machine to set it; that is `c` and the Recipe page, and the Extractor, Factory, Assembler, Printer, three contracts and the unset-machine alert now say so. Also fixed: the Bytecode Block no longer mentions the retired Armoury, the extraction help no longer names the Fabricator bench, and Automation now says it lets a Workbench extract routines and speeds up extracting programs.

## 0.21.20

**The inventory menu has a Manifests page.** Press Enter on it to read your own stat sheet and every program's, without going through the Programs page first. Esc from the sheet comes back to the page. The other ways in still work.

**Each skill on a stat sheet shows a small bar of how close it is to the top level.** The bar fills level by level, and it moves a little as a skill is practised between levels, so you can see at a glance which skills are nearly maxed and which have barely started.

## 0.21.19

**The routine research list starts short and grows as you meet programs.** A new run lists Heal v1.0, Boost Attack v1.0 (both already researched) and the capacity steps; every other part stays hidden until you find it. Taking a routine apart, at a bench or with a routines tool, gives each part you haven't found a one-in-three chance to show up. Studying a program at a Research Station can find a part it carries, or a part no program carries. A boss drop or a trader's set of parts gets the same chance per part, and the parts only those sets make can also turn up in a study, though less often. Nothing is found until the routine tree is open. A part's next version is only found once you know the version below it.

## 0.21.18

**Your crew no longer holds a grudge for waiting its turn.** A program queueing behind another for the one tile that reaches a Depot or a machine is now waiting, not stranded, and gets no "Left stranded here" memory for it. Before, every few-tick wait at a single-faced Depot wrote a fresh grudge, and on a busy base the grudges piled up until most of the crew sulked or downed tools. A wait that runs past 250 ticks still counts as stranded, so a carrier stuck behind a program that never moves still sets its load down and says so.

## 0.21.17

**Fighting now makes your programs, and you, better at it.** There are four combat skills: Aim (how often you hit), Force (how hard a hit lands), Defence (how much a hit is blunted) and Routines (how much Power a routine costs). Each runs from 0 to 20. At level 10 a skill changes nothing, at 0 you would be about a tenth worse than before, and at 20 about a tenth better; everyone starts at 10 or above. A skill rises only through use: Aim on every attack, Force on every hit that lands, Defence on every attack aimed at you, Routines on every routine you pay Power for. Tamed programs and the player both train, and every character starts each skill at the level that changes nothing, with each class and 18 species starting one skill a few levels higher. Amplitude is a new attribute that now sets your damage, and Analysis sets your accuracy instead of your damage. The Analysis page shows the to-hit it buys. A COMBAT box shows a program's combat skills, and a SKILLS box shows yours. Saves from earlier versions load, with each character starting at its class or species level.

## 0.21.16

**Your tamed programs now get better at the work they do.** Each one has six skills: extracting, assembling, research, building, digging and farming. A program at level 0 works at half speed, at level 10 at the speed you are used to, and at level 20 half again as fast. Each skill rises only while the program is actually doing that work, so a program stuck at a full machine learns nothing. Every species starts with a knack for one or two kinds of work. A line tells you when a program goes up a level. The SKILLS box on a program's info page shows its levels and how close it is to the next, and the staffing table lists the highlighted program's levels under its row. Saves from earlier versions load, and their programs start at their species' levels.

## 0.21.15

**Your base programs now build and dig from a corner as well as from a side.** A build request or a marked cell whose only free floor touches it at a corner used to sit unworked, with nothing said. Now a program stands on that corner tile and gets on with it. Machines, hauling and collecting still work side to side. A digger still cuts only rock that has floor, or floor waiting to be laid, on one of its sides, so a marked cell touched only at a corner waits until that is true instead of pinning a program next to it.

## 0.21.14

**`[A]` now puts the best gear in your pack on one wearer.** Press it on the Inventory page to fit yourself, or on a program's gear page to fit that program. Your weapon and armor slots, and every slot on a program, get the piece with the highest power rating. Your module slot gets the highest decompile chance first, and combat rating breaks a tie. A program never takes a module whose only stat is decompile chance. A slot changes only for a strictly better piece, broken copies are never picked, and gear is never taken off another wearer. One autofit costs one turn however many slots change, and nothing if none do.

## 0.21.13

**Two base alerts now use plain words.** The attention row said "N nodes without a program" for machines with nothing to run; it now says "N machines idle". Staff with a grievance were shown as having "downed tools"; the attention row and the staff report now say they are "refusing to work".

## 0.21.12

**A research project's materials are now carried to the Research Station a load at a time, and each load counts as soon as it arrives.** Before, picking a project filed a one-off work order for its whole bill. That order closed the moment the base held enough, even if the research data was not finished yet. Other machines and build sites could then use up the materials, and nothing made more, so the project could stall forever saying it needed them. The base also had to hold the whole bill at once. Now the Station's program fetches what the project still needs from Depots, stockpiles and idle machines. The research screen shows how much has been delivered against what is needed. Picking a project no longer files a work order, so keep the material stocked with a standing work order; the screen says so if nothing supplies it. Materials already delivered stay with the project if you abandon it.

## 0.21.11

**The Staff Coverage page now says which building to put up when a need is short.** Before, a short row named only the need, such as Coherence or Slack, which tells a player nothing. Now a dimmed line under it reads "build a Log Analyzer Bay" or "build a Sandbox".

**Taking on research that studies a program opens the screen for picking one.** Before, the project just showed a warning, and the picker was on a different menu under "Study a program". Now, if a Research Node stands and no program is assigned to it, choosing the project opens the picker straight away.

## 0.21.10

**With your cutting tools out, walking into rock only cuts it if it is marked on the Excavation plan.** Before, any rock beside your base came down when you walked into it with the tools out, so one wrong step could cut a cell you never meant to open. Now walking into unmarked rock stops short, costs no turn, and tells you to mark it with m first.

## 0.21.9

**Power Cells no longer need any research, and the Power Grid research now unlocks the Battery.** Before, you had to research Power Cells before you could make them. Now they are available from the start. A Battery is a new base structure that stores spare power while the grid has more than it needs and gives it back when the grid runs short, so machines stay lit for longer through a dry spell. The structure screen shows the stored total beside the grid, for example `Grid  12 / 15  ·  Battery 220 / 400`, and a Battery's own line shows its charge.

## 0.21.8

**A Patch Node now repairs only the structures inside its circle, and upgrading it widens the circle.** Before, every Patch Node repaired every structure at the base, and each upgrade repaired faster. Now a node covers 4 tiles at Mk1, growing by 2 a tier to 12 at Mk5, and repairs 1 Durability at a time at every tier. A structure counts as covered if any part of it is inside the circle, and overlapping nodes add together. A green + shows on a structure when a node repairs it.

**In a siege you fight yourself, a Patch Node heals inside its circle every other round.** Staff and structures in the circle regain 2 each pulse per covering node, never past their maximum. Enemies are never healed, and a destroyed node stops pulsing.

**You can see the circle.** Hovering a Patch Node shows its circle in light green, and deploying or upgrading one previews it, the same way Shields show theirs in blue.

**The Failover perk is no longer offered.** Levels you already hold keep repairing the whole base.

## 0.21.7

**A Shield now protects only the ground inside its circle, and that circle grows each time you upgrade it.** Before, every Shield at the base cut every GC Entropy Sweep wherever it stood. Existing Shields now cover only their circle: 4 tiles at Mk1, growing by 2 a tier to 12 at Mk5. Sweeps that hit outside every circle land in full, and only the Shields that covered the target spend a coil.

**In a siege you fight yourself, a Shield softens enemy hits on staff and structures inside its circle.** Each hit loses 2 per covering Shield. A hit on a body never drops below 1, and the cut shares the body's deflection cap. A Shield that softened anything spends one coil when the siege ends. An unarmed Shield softens nothing. Sieges resolved off-screen still count every Shield at the base.

**You can see the circle.** Hovering a Shield shows its circle. Deploying one previews the circle in each direction, and upgrading one previews the wider circle, without asking for a program. The circle flashes briefly when it softens a hit, and the shield outline now marks only structures inside an armed Shield's circle.

## 0.21.6

**Nothing changes in play; this release adds a coding-style rule.** Code style questions the project's own rules don't answer now follow Google's Rust style guide, with a listed set of exceptions in `docs/adr/0034-google-rust-style-guide-as-reference.md`. It applies to code as it is changed; no existing code was rewritten.

## 0.21.5

**Nothing changes in play; this release reorganises more of the code.** The files most often edited, at 4,000 to 8,600 lines each, are now folders split by subsystem: the test fixtures, the saved-game loader and the renderer's base, battle-map and build screens. The game builds and behaves exactly as in 0.21.4, and saves are unaffected. The loader is now a short ordered list of restore steps, with nothing reordered.

## 0.21.4

**Guidance messages now show once per run, and you can turn them off.** Before, each tutorial message showed once ever on this computer. Now it shows once per run, and reloading a save does not show it again. On a guidance message, press `D` to never see that message again or `T` to turn guidance off. The Gameplay options page can turn guidance back on, or show every message again. Milestone news, such as a finished research, is not affected.

## 0.21.3

**Hold `?` on the map or in a fight to see every shortcut that works where you are.** The bottom bar only has room for a few keys, so keys like `v` (lay a floor tile) were hard to find. The list is different for the base, the field, the Stack and battle, and it closes when you let go of `?`. Every map and battle bar now starts with `? keys`, and `v lay tile` shows on the bar when you are in the base.

**The manual has moved to the Esc menu, on its own Manual page.** `?` no longer opens it. From the main menu, `[O]` opens the same menu. The base help page now says a floor tile costs one Core Fragment, not two.

## 0.21.2

**Founding a Home now lays a 5x5 patch of floor instead of a 3x3.** Before, founding was refused if any tile of the patch was rock or a Stack link. Now the floor grows around anything in the way and makes up the missing tiles on the open side, so founding beside rock gives you as much floor as founding on open ground. In a tight pocket you get whatever fits. It still costs 2 core fragments.

## 0.21.1

**Programs you capture now join your base.** A program taken out on the field used to stay standing where you caught it once your Home was founded, and never picked up a job. It now steps onto the free floor nearest your Home and gets to work. Saves already holding stuck programs fix themselves within a few moments of loading.

## 0.21.0

**Your base now stands on the open field instead of in a separate room.** Found a Home wherever you are standing: it costs 2 core fragments and lays a 3x3 patch of floor around you. Build, haul and defend on the same ground you explore, and mine blockers beside your floor to widen the base. Before, the base was its own pocket you walked into and out of, with its own rock.

**Old saves will not load.** The way a base is stored changed, so saves from before this release are refused, and the `dev-saves/` templates have been recaptured to match. Start a new run, or keep playing the old version for the old save.

**A siege that can't reach your floor gives up.** If the rock around your base leaves the attackers no way onto your floor, they wait outside for a few rounds and then leave. Before, the fight could never end.

**Rock kinds come from the ground they sit in.** Data Void rock is compacted, Black Ice is fused and Entropy is ordinary. The `weight` field in `assets/rock/*.ron` no longer does anything, and files that still carry it keep loading.

**Building is cheaper, and the base grows outward.** A floor tile costs 1 fragment, an extractor 6, and a depot, research node or recharger node 8 each. New floor has to touch floor you already have, so a base grows from its Home rather than in scattered patches.

**A Stack link you have entered keeps its depth after a breach.** Links you never entered open at the new zone's tier; the ones you already explored carve the same maze as before. Before, every link re-carved at the new tier.

**Wild programs stay off your floor, and a sortie from barren ground finishes.** Chasers, patrols and wanderers no longer cross base floor, and a Stack link can no longer open on it. A sortie from a base whose ground hosts no species used to freeze the game; it now comes back empty-handed.

## 0.20.29

**Walls are now painted with a box, like mining and stockpiles.** Pick Wall from the build menu, press Space on one corner and Space on the other, and every free floor cell in the box gets a wall for your crew to raise. A box one cell wide is a row. Drawing takes no time, and the cell you are standing on is left open. Starting a box on a wall that isn't built yet calls off the unbuilt walls in it and gives back what was already carried there. Before, each wall took its own trip through the menu and a direction, and a turn.

## 0.20.28

**You can now see how your base staff feel without opening the base menu.** A staff program whose mood is slipping wears a small pip in the bottom-right corner of its tile: dim yellow when it is slipping, yellow when it sulks, red when it has downed tools, and a larger red pip when it is lashing out. The CREW tab counts staff by mood, both on its collapsed bar and in a MOOD row on the open tab. Staff who have downed tools or are lashing out go on the attention list ahead of other warnings, so the status bar and the CREW bar show the alarm. The reasons stay in the base menu's staff report.

## 0.20.27

**Weapons are now built on one Build weapon page that works like Build routine.** Pick a Frame, modifiers, affixes and a name, then Compile: the parts you hold are spent, the missing ones are made from materials, and the weapon goes into your pack. Before, New design only saved a recipe and you built it as a second step on the Forge page; both pages are gone. Part lists now show only what you have researched or are holding, and the preview names every reason Compile would be refused, including a short material bill.

## 0.20.26

**The Compile screen can now order what a batch is missing.** After picking a recipe and a quantity, press [O] and the base gets a work order for each ingredient you are short of, for exactly the shortfall. Before, you had to note what was missing, leave the screen and file each order by hand on the work order page. An ingredient the base cannot make is named on the screen with the reason, and the ones it can make are still ordered.

## 0.20.25

**Holding Alt in the base now shows what each machine makes.** Every machine that is set to a recipe, every extractor and the Research Node gets a label with its product's name, and every sown farm plot gets one with its crop's name. An unset machine and a Depot get none.

**Labels never overlap.** Room names and machine labels are placed together. A machine label sits beside its machine when there is space, and is otherwise moved a few tiles away with a thin line back to the machine. A room name can move to another row of its room instead of disappearing when its usual row is too narrow.

## 0.20.24

**Forge at a Workbench now makes any missing weapon parts for you.** You no longer craft each part by hand before building a weapon: Forge uses the parts you hold and makes the rest from materials. Nothing is used up unless the whole weapon can be built.

**The Forge page and the New design preview list the materials a build will use.** Each line shows what you have against what you need, green when you have enough and red when you do not. A part that cannot be made is listed in red with what to do instead: a proc has to be salvaged from a weapon, and a part you have not researched has to be researched first.

**The part list shows what making each part costs.** A part you have researched shows its cost beside how many you hold.

**The Workbench's Weapon parts page is gone.** Forge does its job now, so the weapon pages are Forge, New design and Salvage.

**The New design preview no longer crashes a debug build when you hold more of a part than the design needs.**

## 0.20.23

**Compile at a Workbench now makes any missing parts for you.** You no longer craft each part by hand before building a routine: Compile uses the parts you hold and makes the rest from blank Routine Disks and materials. Nothing is used up unless the whole routine can be built.

**The Build routine preview lists the materials Compile will use.** Each line shows what you have against what you need, green when you have enough and red when you do not. A missing part you have not researched is listed in red too, since it can only be found, not made.

**The part list shows what making each part costs.** A part you have researched shows its cost beside how many you hold: one disk and some of one material.

**The Workbench's Subroutines page is gone.** Compile does its job now, so the Workbench has Compile, Build routine and Built routines.

## 0.20.22

**A discovery now spends the program you pinned to the Research Station.** Studying used to roll against the same program for ever. Now, when a study turns up a new research node, the pinned program is used up the same way a finished project uses it up. A miss still spends only the attempt. Pin another program to keep studying.

**A Research Station shows an `x` while it still holds a spent program.** The `x` stays until one of your programs carries the spent one away, and nothing more is studied there until it has gone.

**A spent program is carried to a Quarantine Rack, else a stockpile, else the floor beside the Station.** A full rack used to stop a project from finishing, with the program left waiting at the Station. The floor beside the Station is always somewhere to put it, so only a program still waiting at the Station holds up the next one.

## 0.20.21

**The deploy menu leaves a blank line above each structure's name.** Each name used to sit right under the previous structure's description, so the list read as one block of text. Now every structure starts after a gap.

**The Research Station has its own Research group in the deploy menu.** It used to be listed under Extractors because it produces Research Data, but you build it to study a pinned program, so it now has a group of its own.

**Pausing the game silences the base's background hum and beeps.** The ambient sound used to keep playing while everything else was stopped. It now stops when you pause and starts again when you resume.

## 0.20.20

**A program pinned in a Research Station's pen is now studied by someone without you picking a project or posting a worker by hand.** With no project selected, the station's data goes toward studying the pinned program, but nobody was ever sent to work the station, so the study sat still. Now one free program is posted to the station holding the pin for as long as a study could still turn up something new.

## 0.20.19

**The message log no longer fills with base chatter: machines starting, stopping, idling or stalling, every extraction cycle (yours or a posted program's), and every crop harvest.** These came in by the thousand over a session and buried the lines that needed you. A stalled machine still appears on the alert board (`N`) the moment it stalls, which is where you act on it; level-ups from base work still appear in the log.

## 0.20.18

**Every menu and dialog now ends with one key line in one style — `[A] take everything  ·  Enter transfer  ·  Esc back` — and Esc always says `back` or `cancel`.** The hints had drifted into half a dozen formats with ten words for Esc, sat at the top of some popups and the bottom of others, and many still said "Up/Down + Enter also work" from when digits picked rows. Popup titles are now sentence case, and the yes/no confirms share one small layout with `[Y]`/`[N]` rows and a key line, their long questions wrapping instead of running off the edge.

**Hints that named a key that did nothing are fixed.** The Transfer screen said `+` takes and `-` puts, the reverse of what the keys do since 0.20.17, and the arena screens showed capital letters (Shift) for keys that only answer in lowercase. A key in a hint is now written in exactly the case the screen accepts.

## 0.20.17

**On the transfer screen, `+` puts items into storage and `-` takes them out.** It was the other way round, which fought the keyboard: `-` sits left of `+`, and Shift/Ctrl+Left already took while Shift/Ctrl+Right put. `=` still works as `+` without Shift.

## 0.20.16

**Clicking on the map walks straight toward where you clicked.** A diagonal step counts the same as a straight one, so many routes are equally short, and the walk used to pick one that bent up a row and back down. It now takes the step pointing most directly at the destination, while still walking around anything in the way.

## 0.20.15

**The Quarantine Rack is cyan, like the Depot.** Both storage buildings now read as one family on the map, and the rack is no longer the one orange block on a base.

## 0.20.14

**The Depot looks like the other structures.** It is drawn as crates on a pallet and takes the map's colour like every other machine, instead of the orange shelving that stood out on every base.

## 0.20.13

**The manual's top image shows again.** It still linked the file 0.20.12 renamed.

## 0.20.12

**The README's top image is a base from a played run**, renamed to `pics/base.png` so a cached copy of the old one cannot show in its place.

## 0.20.11

**The README's Stack screenshot shows the current screen.** The old one was taken before the interface was redrawn.

## 0.20.10

**The Research screen now tells you how hidden research is found.** While there is still something for a study to find, a line under the header says what is in the way: no Research Station, nobody pinned in its pen, or a project running. Study only moves while no project is selected, and nothing used to say so. Once a study is running, the line shows how close the next attempt is.

**The Workbench's Compile page and the Weapons research tab say how to reach weapon crafting.** Before, the Weapons tab told you to research Weapon Fabrication even when a study hadn't found it yet, so it was on no menu.

## 0.20.9

**New `fred` dev template, and a new gameplay image in the README.** `cargo run -- --template fred` opens a real zone-1, level-6 run with a played-in base. The landing-page screenshots are now taken from it.

## 0.20.8

**Once Weapon Fabrication is researched, you design your own weapons at a Workbench: one Frame (Edge, Lance, Whip or Launcher) plus modifiers for range, reach, damage type, a status on hit, extra damage against a target already carrying a status, an accuracy-for-damage trade, capture, a granted routine, and affixes.** The Forge, New design, Weapon parts and Salvage pages appear on the Workbench. A design is saved, so you can build it again from a fresh set of parts; the preview shows what the weapon will do before you spend anything. Higher Frame versions hit harder.

**Weapon parts come from a new Weapons research tree, from taking apart weapons you found, and from traders.** Salvaging a found weapon gives you its parts and teaches you its affixes. The Stack market, caravans and towns can carry frames and most modifiers; the part that exploits a status and the part that grants a routine are only found or researched.

**Weapons can no longer be crafted from a fixed recipe.** The weapons that had one still drop from programs and sell at traders. A weapon you built never fuses; fusion is for weapons you found.

**A design can't be deleted while a weapon built from it is anywhere: in your pack, worn, on a companion, on a trader's buyback shelf, on the floor, in a Depot, or in a hauler's hands.**

## 0.20.7

**Redraw any sprite in the game.** The Game Menu has a new Sprites page that opens the sprite editor for every player; before, it was a developer tool. Your drawings are saved in your data folder (`sprites/` beside your saves) and replace the built-in art, one name at a time. The list marks what you have edited, and `r` reverts a sprite to the original. A sprite that can't be saved says so on the status line. The built-in art is never changed. Saves are unaffected.

## 0.20.6

**Every base structure has its own picture on the map.** Factories, extractors, the benches, rigs, walls, doors and the rest draw as a small icon instead of a letter, so a base reads at a glance. Before, only the Depot and the Home had art; everything else showed its glyph. Each icon still takes the colour its letter had, and walls join up into one brick surface. Saves are unaffected.

## 0.20.5

**A Teardown Rig staffs itself.** While a downed program is waiting in a rig's hopper or in a Quarantine Rack, and the rig has room for what it will pay, the base posts one of your crew to it without a standing job, and lets them go once there is nothing left to strip. A standing job on a rig now keeps it staffed too; before, only posting a program by hand did. A rig too full to take its next payout lets its worker go and shows Idle, as other machines do. Saves are unaffected.

## 0.20.4

**Benches use what the base is storing, not just what you carry.** In the base, the Workbench (making Subroutines, building routines, and compiling the gear that needs a bench), the Mod Bench, forging a tool and fitting a Teardown Rig now draw on every Depot, machine output and stockpile, taking from the base before your pack. Recipes that need no bench, and anything done away from the base, still use your pack alone. A Teardown Rig no longer costs a program to build, and a rig with no tool fitted now runs on the Salvage Clamp instead of sitting idle. The Workbench's Subroutines page lists only the parts you have researched. Saves are unaffected.

## 0.20.3

**The Workbench has a Compile page, and six pieces of gear can only be compiled there.** Scrap Ward, Shiv Routine, Packet Buffer, Kinetic Edge, Probe Service and Handshake Forge now need you standing beside a Workbench; the base menu's compile list keeps only what needs no bench (Breach Kit, Power Outlet, Power Cell, and Outpost Kit once researched). Compiling from the Workbench returns you to its Compile page when the batch finishes or is stopped, and if the Workbench is lost mid-batch the piece in progress is refunded. Saves are unaffected.

## 0.20.2

**Choosing a part or typing a name on the Build routine page no longer freezes the game.** Before, opening a slot's part list or the name field closed the Workbench screen behind it, so when the list shut there was nothing drawn and no key did anything. Now both open over the Workbench screen and return to it. Saves are unaffected.

## 0.20.1

**The Build routine page lists only the parts you have researched or are holding.** Before, a slot's list offered every part that fit, including ones you could not make and did not have. Now a new run's Core list holds just Heal v1.0, more appear as you research them, and a part you hold from an extraction, a boss or a market is listed and usable even before you research it. Saves are unaffected.

## 0.20.0

**Saves from earlier versions no longer load.** Routines are now built from parts, so the routines an older save knew and the disks it etched have nowhere to go. Start a new game.

**You build your routines at a Workbench from Subroutines: one Core that sets what the routine does, plus modifiers for range, area, damage type, a lingering effect or a status.** Press `c` beside a standing Workbench and open Build routine. Pick a Core and up to five modifiers, name it, and compile it; the preview shows what it will do, its Power cost and its cooldown before you spend anything. Install it with `m` on yourself or a companion. A routine you uninstall, or one whose program leaves you, is destroyed, so its parts are spent.

**Subroutines are crafted at the Workbench from Core Fragments, Bytecode Blocks and Power Cells, and research decides which you can make and how many parts a routine can hold.** The Routines research tree now unlocks Subroutines and raises the part limit from three to six as you go deeper. Higher versions of a Core hit harder and cost more Power.

**Extracting a program's routine, a boss kill, the Stack market and caravans now give you Subroutines instead of a finished routine.** A boss drops every part of its signature routine or none of them, so you can rebuild it yourself. Wild programs' routines are no longer hidden behind `???`.

**A new character starts with Patch, a one-target heal, and character creation no longer asks you to pick a routine.** Etching routine disks is gone, along with the list of routines you knew.

**Heals can now linger.** A heal with a Trickle part restores health at the end of each round for a few rounds instead of all at once. Cleanse leaves it alone, and it never brings back a program that has already gone down.

## 0.19.42

**A Quarantine Rack now shows how full it is on the map, with the same bar a Depot has.** Before, the only way to see whether a rack had room was to open it. Now a bar up the right edge of the rack fills as programs are racked, turns yellow when it is nearly full and red when it is full, and counts the extra slots from an upgrade. Saves are unaffected.

## 0.19.41

**You and your programs now gain routine slots at the same pace, and a better program carries more.** Everyone starts with 2 slots and gains 2 more every 3 levels, up to 12 at level 15. Before, a program was full at level 6 while you waited until level 25. Class now moves that number: Saboteurs carry 2 extra, Medics and Leeches 1, and Bastions 1 fewer from level 3 on. This applies to your chosen class and to a program's own class alike. A program also gains 1 slot for each rarity tier above Ordinary, and 1 or 2 for Above Average or Excellent quality. Saves are unaffected. A program that now has fewer slots than routines keeps the extras installed, but only the ones that fit are used.

## 0.19.40

**Small swarms of drifting specks now move across the map, and the field holds about half as many wild programs.** A swarm fades in on open ground you can see, hangs around, drifts a few tiles as a group and fades out again. It is decoration only: you can't target it or bump into it, and turning effects off hides it. Fewer wild programs now spawn in any area, so the map reads as less crowded and each fight is a choice rather than a wall. Saves are unaffected. Ground you have already explored keeps the programs it has, and the lower count applies as areas restock.

## 0.19.39

**The ICE Breaker is now the Breach Kit, and moving to the next zone is now called escalating.** Few players knew what "ICE" meant. Taming a program is now a breach: a Decompile or an adopt spends a Breach Kit, a capture reports "Breach complete!", and a failed one says the program's defences hold. The Black ICE Pick is now the Breach Pick, and no other gear text mentions ICE. Going through the Zone Portal used to be called a breach too, so that word now belongs to taming and the portal trip is an escalation: "Escalate to sector 4", the "First Escalation" achievement, and the help page "Before you escalate". Saves are unaffected.

## 0.19.38

**The key bar under the map now changes with what you are doing and where you are.** While the camera follows a program it shows the keys that step and stop watching, and while you are walking somewhere it shows how to stop and the pause and speed keys. In base space `n` reads `mine (on)` while mining is switched on. Out on the open grid it no longer offers mining or trade, which only refuse there. In the Stack it drops collect and mining, which do nothing underground, and shows `g` for the frame map and `o` to adopt. On a Stack market `t trade` comes first, so it is never cut off the end of the bar.

## 0.19.37

**Type to filter an item list.** On your Items page, Equip swap, a trade, a Stack market, the compile list, Put down and the battle item list, typing lowercase letters, digits or space narrows the list to rows whose name contains that text. Backspace takes a character off, and Esc clears the filter before it does anything else. The filter stays while you open an item's actions, inspect it or pick a quantity, and comes back with the same row highlighted.

## 0.19.36

**Lists are now picked with the arrow keys and Enter, and rows no longer carry `[1]`/`[a]` labels.** Before, every list numbered its rows and a lowercase letter could pick row ten onward, so a screen's own letter keys had to dodge the row labels. Now the highlight is the only way to pick, and letters only do what their screen says. The classic battle screen still numbers its rows. On the world map the arrows pan and Tab switches to the place list; on a help page Tab moves to the further-reading links.

## 0.19.35

**A pack on a battle map can now form a line or fan out to surround you.** Under Formation, its melee programs advance abreast with the ranged ones behind them until the melee ones are gone ("The line breaks!"); under Flank, programs gang up on whatever a packmate is already hitting and come at it from the other side. Hunter-led packs flank most often and cautious-led packs form lines; a Formation pack is somewhat easier to beat than one that rushes.

## 0.19.34

**When one of your base staff throws a tantrum, everyone else in the room gets out of the way.** Bystanders used to carry on working or wandering right beside the fight. Now they walk to the nearest floor outside the room, or in the open commons at least five tiles from the one being hit, wait there a moment after the fight ends, and then go back to what they were doing. Staff working a machine keep their job and pick up where they left off, though an extractor, farm plot or dig pauses while its worker is away.

## 0.19.33

**Out in the field, the compass points home until you pick a destination.** It used to stay blank until you chose somewhere from the destination list, and it went blank again when you cleared it or when the place you'd picked was gone (a collapsed Stack entrance, a lost outpost). In all those cases it now points to your home base, and `X` in the destination list reads "point it home".

## 0.19.32

**While you mark out an Excavation or a Stockpile zone, the key bar at the bottom shows that mode's own keys, with the floor brush and farm-plot tool you're holding on their keys.** The brush and plot line used to float in the map's top-left corner under the base stock box, and the key bar kept showing the map's keys, which none of the other modes do. It now follows the battle map's aiming cursor: `↑↓←→ move · Space box · F brush: plain · P plot · Esc done`, and once a corner is down, Space and Esc read `finish box` and `drop corner`.

## 0.19.31

**On a battle map, the body whose turn it is shows how far it can swing, as a yellow number above the top-right of its tile.** Range used to be something you learned only when a swing was refused, so stepping into reach (or staying out of an enemy's) was guesswork. The number is the range the swing actually uses: the held weapon's, or the program's own attack without one. While aiming, the body under the cursor shows its range too.

## 0.19.30

**Esc on the map opens a Game menu that holds every setting, plus saving and quitting.** Options used to be reachable only from the main menu, and volume, visual effects and the frame-timings overlay were bare keys (`[`, `]`, `\`, `F3`) that reset every launch. The menu has Gameplay, Audio, Graphics and Save & quit pages, every setting is remembered between launches, and tactical surface battles can now be switched mid-run. Those keys and `q` on the map are retired; `[s]` still saves, `[o]` on the main menu opens the same menu, and quitting without saving asks first.

**Low Power Mode at rank 4 stops the base Power drain, and each rank past it trickles Power back.** Each rank cuts the drain by a quarter, and every rank past 4 adds a small flat charge. Implants still cost Power at rank 4, and one trickle rank cancels four Load.

## 0.19.29

**A program's attack reads the same on every screen, and it is the attack with its buffs in.** The roster, the party band, a program's own page, the ally picker for a field routine and the enemy rows in a fight all showed a program's bare attack, so an Overclock or a sap never showed up on any of them, while your own attack already included your gear and buffs. They now all show the attack with buffs, saps and emulation folded in. A status that cuts attack by a percentage, such as Throttled, still shows as its own tag beside the number rather than in it. Mitigation on those rows is still the bare figure.

## 0.19.28

**Some routines now deal a damage type, and the routine page names it.** Interrupt Request deals Voltage; Broadcast Storm and Packet Shred deal Noise; the three Row Hammer routines deal Radiation; Null Cache deals Magnetic. A typed routine is cut by the target's resistance to that type and carries the type's side effect, the way a typed weapon already did. The routine page shows the type after the damage, as in "Damage 8–14 Voltage". A draining routine heals off the damage that got through, so a resisted drain heals less, and its log line says how much was stopped. Bus Fault stays untyped: as Voltage across the whole field it would have been a large hidden buff to anything casting it. Routine files can set `damage_type:` on a draining effect too. The balance curves did not move.

## 0.19.27

**Programs now resist some damage types by nature, and the program page shows it.** Fourteen species resist the type they are built around. Most resist it by 20%, and Construct resists Voltage by 30%. The two bosses resist two types by 30% each: Overseer resists Thermal and Radiation, Wintermute resists Voltage and Magnetic. A species' resistance adds to its armour's before the 75% cap, so a 20% species wearing 30% plating reaches the 50% that stops that type's side effect. No species reaches 50% on its own. A program's page lists its resistances on a "Resists" row in its SPECIES box. While you emulate a species you take on its resistances too, shown on a "Resists" row of your own sheet. Species files can set `resist:` the way armour does. The balance curves did not move.

## 0.19.26

**Voltage hits arc to a neighbour.** When a Voltage hit lands and the target survives it, half of the damage jumps to one of the target's allies. On a battle map that is an ally standing next to the target; in a group fight or a sortie it is the next member after the target in its group or party order. The arc cannot miss, it never jumps a second time, it never lands on a cloaked body, and the neighbour's own Voltage resistance reduces it. Armour that resists Voltage by 50% or more takes the hit but stops the arc. No shipped armour reaches 50% yet. A Voltage routine used in a sortie does not arc yet; only weapon and basic attacks do. The balance curves did not move.

**Fix:** a body killed in the middle of a group by a hit's side effect now leaves the fight at once. Before, a later blow could reach it as though it were still standing, and an attack that hits several targets now skips one that has already gone down.

## 0.19.25

**Thermal hits make their target overheat.** Each Thermal hit that lands adds a stack of heat, shown as `HOT`, up to three. Each stack makes the target take 10% more damage from every source, bleeding included, for three rounds. The hit that adds the heat is not boosted by it. Armour that resists Thermal by 50% or more stops the heat from landing. No shipped armour reaches 50% yet. The balance curves did not move.

**Fix:** on a Magnetic hit against armour that resists Magnetic by 50% or more, the "stopped by Magnetic resist" figure no longer counts the armour's deflection.

## 0.19.24

**Magnetic hits ignore deflection.** Deflection is the flat amount armour takes off every hit, shown as `DEFL` on armour, and a Magnetic hit skips it. A Magnetic hit still loses whatever the target's general mitigation and Magnetic resistance take. Armour that resists Magnetic by 50% or more keeps its deflection. No shipped armour reaches 50% yet. There is no new log line: the hit line reports what resistance stopped, as before. The balance curves did not move.

## 0.19.23

**Radiation hits corrupt their target.** A target hit by a Radiation attack loses 2 Integrity each round for three rounds, shown as `COR`. Another Radiation hit restarts the count rather than adding to it. Healing still works on a corrupted body. Armour that resists Radiation by 50% or more stops the corruption from landing. No shipped armour reaches 50% yet, so nothing blocks it in the current game. The balance curves did not move.

## 0.19.22

**Noise hits jam their target's targeting.** A target hit by a Noise attack has its accuracy cut by 30% for two rounds, shown as `JAM`, and misses more while it lasts. This works on both kinds of battle and in sorties. Armour that resists Noise by 50% or more stops the jam from landing. No shipped armour reaches 50% yet, so nothing blocks it in the current game. The balance curves did not move.

## 0.19.21

**Weapons, armour and program attacks now have damage types, and armour resists them.** Arc Lance and Interrupt Coil deal voltage; Plasma Router and Overclock Core thermal; Broadcast Storm and Scatter Lance noise; Siege Compiler magnetic. The blades stay plain. Ablative Plating resists thermal, Static Mesh noise, Parity Weave radiation, Null Weave and Nullsteel Plate magnetic, and Hardened Shell voltage, each by 30. Twenty-one program moves carry a type too: Shock and Pulse are voltage, Static Burst and Flood are noise, Corrupt is radiation, and so on. A weapon's damage now reads like `5–10 Voltage DMG` and armour like `+30 Thermal RES`. Wherever a body's damage is shown, it carries the type as well.

**The battle log says when armour soaked part of a hit,** as `(3 stopped by Thermal resist)` after the damage. A hit that resistance did not touch reads exactly as before. Types do nothing besides damage yet. The extra effects come one type at a time in the next releases, and no single piece of gear resists enough to block them. The balance curves did not move. The threat colour, capture odds, kill XP estimate and gear power rating do not count resistance yet, and a typed move's routine description does not name its type.

## 0.19.20

**Groundwork for damage types; no change in play.** Weapons, armour, species attacks and abilities can now carry a damage type (thermal, magnetic, noise, voltage or radiation) and resistances to each, capped at 75%. A worn weapon's type replaces a program's own, as its damage band already does. No item, species or ability sets either yet, so every hit lands exactly as before; later stages add the types, how they show on screen, and what each one does.

**An area routine now shows its effect on every tile it covers, with a look for each kind.** Drains crackle magenta, debuffs and stat cuts flash yellow, and the cleanses flash white. Before, a zap covered only one tile of an area, and routines with no effect of their own drew a one-tile streak.

## 0.19.19

**The dev keypad (backtick, with `FERAL_DEV_CONSOLE` or `FERAL_DEV` set) has four new rows: Free build, Give item, Warp to zone and Spawn companion.** Free build is a toggle whose row shows whether it is on; while it is on, building, upgrading and rebuilding cost no materials and finish at once, though a rebuild still spends its program. The toggle is never saved. Give item opens a list of every item that is not gear, with how many you hold, and each pick gives ten. Warp to zone lists the next twenty zones and refuses during a fight. Spawn companion adds a program of a species that can appear on your tile, and refuses when your roster is full. Reaching a late-game state to look at it used to take an hour of play.

**With the dev console enabled, `U` on the research screen unlocks a project at once, with no materials and no prerequisites.** In the graph view (`G`) it unlocks the node under the cursor; in the list it unlocks the active project. Without the dev console, `U` does nothing there.

## 0.19.18

**The structure screen (`c`) moves with the arrow keys the way the base report (`b`) and the inventory (`i`) do.** It opens with the cursor on the list of pages down the left: Up and Down pick a page, Right steps onto it, and Left or Esc steps back to the list. Before, it opened inside the first page, Left did nothing to leave it, and only Esc reached the list. Tab still steps to the next structure beside you.

**On a structure's Inventory page, `+` takes one unit and `-` puts one in; on a Depot's Filter page, `+` allows a row and `-` denies it.** These were Left and Right, which now move between the page and the list as on every other screen of this kind. Shift and Ctrl with Left or Right still go to the end of a row and halve the gap, as before.

## 0.19.17

**Finishing a research project with a subject no longer needs room in your own store of downed programs.** The subject's downed program now waits at the Research Station, and an idle base program carries it to a Quarantine Rack with room. Before, a full store of ten stalled the project for good, and building racks did nothing because research only ever put the program in your store. Research now waits only for a rack with a free slot ("needs room on a Quarantine Rack") or for the last program to be carried away. A carried program is never lost: if the rack fills up on the way, or the carrier is pulled off the errand, it goes to another rack, back to the station, or onto the floor.

**Racking a downed program by hand at `c` leaves room for one already on its way.** A slot that a carried program is headed for no longer counts as free, so the delivery always has somewhere to go.

**A Holding Cell and a Drop Pod Terminal look 2x2 on the base map.** Like the Research Station, every building wider than one tile now lays a floor under the rest of its footprint. Before, only the building's own letter showed, on one tile.

## 0.19.16

**Nothing changes in play; this release reorganises the engine's code.** The three largest shared files (the tuning numbers, the component types and the screen read-models) were each one file of 4,000 to 6,500 lines that nearly every change edited. Each is now a folder split by subsystem, with every name still reached the same way, so the game builds and behaves exactly as in 0.19.15.

## 0.19.15

**Programs resting at a Sandbox or Log Analyzer Bay move around it instead of standing frozen beside it.** A program restoring Slack or Coherence, or taking a break in a bad mood, used to hold one tile next to the building until it was done, which looked like it was stuck. It now drifts between the tiles in reach every few seconds and never leaves reach while doing it.

**A Sandbox and a Log Analyzer Bay now reach programs up to two tiles away, not just beside them.** That gives a resting program room to move. Each still restores two programs at a time, but other buildings crowding it only cut that to one when nearly every tile within two tiles is taken.

## 0.19.14

**Your inventory and your party are one screen, opened with `i`.** The rail runs Items, Phase keys, Downed programs and Tools, then Companions, Programs, Routines and Perks. `[` and `]` and the arrow keys walk all eight pages, and `i` reopens the page you left.

**`p` on the map does nothing now.** It used to open the party; those pages are on the `i` rail. The key strip no longer lists it, and the CREW pane points at `i`.

## 0.19.13

**`c` beside a structure opens one screen for that structure, with a page for everything you can do with it.** Before, `c` beside a machine asked which side, a second `c` opened the cargo, and the Teardown Rig's tool, the Power Siphon and the Splice Rig each hid behind their own map letter (`F`, `P`, `I`). Now one `c` opens the structure: Inventory, Filter, Recipe, Tool, Siphon, Splice, Grow, Rebuild and Info, whichever it has. `[` and `]` turn pages, Esc steps back to the page list and then out, and Tab steps to the next structure beside you, clockwise from north. The title names the structure and where it is in the cycle, such as "Depot — east (2 of 3)". Opening, stepping and turning pages cost no turn.

**Inventory is that one structure's own shelf, not everything beside you.** A Depot's page shows the Depot, a machine's shows the machine, and an Index Terminal's still reaches every Depot in the base. The pooled offer over every adjacent shelf is gone. A Rack's page still lets you put downed programs you carry onto it.

**`F`, `P` and `I` on the map and the "which side" prompt are gone.** Structures that only have an Info page (walls, lights, Shields) never open the screen, so `c` beside only those still says there is nothing to take.

## 0.19.12

**A program carrying a Power Cell to a Recharger Node keeps going after you load a save.** Before, loading a save dropped the trip but left the cell in the program's hands. A program holding something with no job is never given work and never puts the load down, so it wandered the base with the cell for the rest of the run. A base with several of these had too few hands left for its lowest-priority work: the farm, and carrying finished product out of machines.

**Programs already stuck that way put their load down and go back to work.** Any base program holding a load with no job behind it now sets the load on the floor, where the stockpile errand or a fuel delivery picks it up. Nothing is lost. A save with stuck carriers recovers within a few ticks of loading.

## 0.19.11

**The Refit Bench mends your worn gear on its own, from a stock of Annealed Cores it keeps.** Stand still within two tiles of a stocked bench for more than two ticks and it mends one piece of worn gear a tick: what you and your party have equipped first, then what is in the pack. A purple `+` rises over you while it works. Before, every refit was a manual `R` at the bench that paid its cost out of your pack each time. That manual refit is still there, for gear above the worn line.

**The Refit Bench now needs the Program Refactoring research, which you can start in zone 1, and it holds up to 20 Annealed Cores.** Haulers bring cores to it in full carries, or you load it by hand from the Transfer screen while standing beside it. Every refit costs one Annealed Core from that stock and nothing else, whatever the gear.

## 0.19.10

**A machine holding finished product wears a small dot in its top-left corner on the base map.** Before, product that had finished but never left the machine looked the same as a machine with nothing in it, so a full Depot and an empty stockpile read as production having stalled when the items were sitting in the machine that made them. Now the dot says "the items are in here, not in storage" for as long as the machine's finished-output buffer holds anything. Staged ingredients do not light it, and Depots never wear it: their fill bar already says how full they are.

**Idle staff now carry finished product out of a machine into a Depot with room, or onto the stockpile when every Depot is full.** Before, the only thing that emptied a machine was its own posted worker, and only into a Depot: when an order finished and its worker was released, or every Depot was full, the product sat in the machine for good while the stockpile had free tiles. Now a program with nothing else to do walks it out, a Depot first and the stockpile second, ahead of tidying loose items and behind every scheduled job, so a busy base pays nothing for it. A machine feeding the machine beside it is left alone until it is full, so a production line keeps its ingredients. Nothing is picked up until there is somewhere to put it: with no Depot room and no free stockpile tile the product stays in the machine and the dot says so.

## 0.19.9

**Looking at a structure with `x` now says what it runs on.** A Shield, Turret, Repair Bay, Recharger Node or Line Driver carries a line like "takes Charge Coil, holds up to 6" under its status, on the Structures roster as well as the sheet. Before, an empty Shield read "uncharged — its supply has run out" and nothing anywhere named the item the haulers were waiting on.

## 0.19.8

**Repairing an outpost costs 4 Logic Wafers and 4 Bytecode Blocks again, as it did before 0.19.7.** That release cut the bill to Core Fragments by mistake: the repair that was meant to get cheaper was a different one, and the outpost's bill was never the problem. Nothing else changed.

## 0.19.7

**Repairing an outpost now costs 8 Core Fragments.** Before, the bill was 4 Logic Wafers and 4 Bytecode Blocks, half of what founding one costs and two crafted parts you had to carry out from the base just in case. Core Fragments are the salvage you always have on you, so a repair is one line from your pack and nothing to plan a trip around.

## 0.19.6

**A staff program resting at a Sandbox or a Log Analyzer Bay now floats a green `^` above its head, the way a program mending beside a Repair Bay floats its `+`.** Before, nothing on the base map showed that an amenity was doing its job: a program standing beside one looked the same as a program idling anywhere else. Now the mark rises and fades over the program for as long as its reserve is climbing, and stops the moment it is full or walks away, so you can see at a glance who is being looked after. A program being mended and rested at once shows only the `+`.

## 0.19.5

**Stand beside a machine and press c to choose what it makes, the same key that moves cargo; where both are on offer, c asks which way and c again is the cargo.** Before, the recipe menu had its own key, R, beside a machine. Now a machine with a recipe to set is one of the things c can act on, like a Depot, a rebuild site or a farm plot, so one key does everything at the structures beside you. A set machine holding stock offers both its cargo and its recipe on the same side: the arrow toward it opens the recipe, and c again moves the cargo, so collecting from a stocked machine is one press longer than it was. The transfer aims at a Depot before a machine's own shelf, so the arrow toward a Depot always opens the cargo. The contract hint and the help pages say c now.

## 0.19.4

**The character creator now draws your avatar with the same editor the sprite tools use: a 16x16 picture on the full sprite palette, a second picture that can alternate with the first at a speed you set, a fill tool, a colour pick, and the mouse paints too.** Before, the creator had its own smaller editor, an 8x8 grid of fifteen colours that the map scaled up, and the two had drifted apart. Now there is one editor and the creator's preview shows the picture as the map will draw it. An avatar drawn in an earlier version keeps its shape and takes the nearest colours on the new palette; its save string has room for the palette to grow without another conversion.

## 0.19.3

**The mouse now works on a battle map: click a blue cell to walk there, click a hostile to mark it and again to attack, and the aim cursor follows the pointer with a click as Enter.** Before, a fight on a map was one arrow key per cell even though the surface map already answered a click with a walk, so the hand had to leave the mouse the moment a fight opened. Now hovering a reachable cell lights the route a click would take, the walk is spent one cell at a time through the same door the keys use, and any key or click stops it where it stands. A right-click or Esc clears the mark; a click during the wild side's turn does nothing, as a key does.

## 0.19.2

**You can now pick any research node the tree allows, even when your base cannot work it yet.** Before, the research screen turned you away if no Research Station stood, a material's machine was not built, or no program was pinned for study, and you had to come back after building it. Now the node becomes your project straight away. Its row, its box on the tree view and the research corner over the map wear a `!` and say what it is waiting on; the bill's work order sits in the queue until the machine goes up, and the project finishes on its own once everything it needs is there. What the tree itself gates is unchanged: a node still needs its prerequisites and its sector, and one project runs at a time.

## 0.19.1

**A blade's swing now starts at the centre of your own program and sweeps on through the one you hit.** Weapons with the slash effect have no travelling shot, so the cut was the whole animation, and it began at a corner of the target's square. Beside you, that corner sat at the edge of your own icon, so a swing looked as if it came from nowhere. The cut still sweeps away from you as before.

## 0.19.0

**Saves from earlier versions no longer load.** The base's production buildings were replaced, so an older base would load without them. Start a new game.

**Four machines replace the sixteen one-job production buildings: the Extractor, Factory, Assembler and Printer. Stand beside one and press `R` to choose what it makes.** Before, each product needed its own building (a Mining Node for Core Fragments, a Refinery for Bytecode Blocks, a Disk Press for Routine Disks and so on). Now one Factory can make any of five parts, and the menu lists only the recipes you have researched, with how quick each one is. A machine is named by what it makes, such as "Factory (Bytecode Block)".

**A new machine makes nothing until you choose, and it wears a `?` on the map until then.** A machine with nothing set is never staffed, draws no power and pulls nothing from its neighbours. Switching a machine to another recipe asks first. Everything it held goes to your Depots, or onto the floor beside it if they are full, so nothing is lost.

**Hand compiling happens at one Workbench, and you must stand beside it.** It replaces the Armory, Fabricator, Refactor Bench and the Compiler's bench recipes. Each recipe keeps the research it needed before, and the tier of the Workbench you are touching sets the quality of what you compile. A Workbench anywhere in the base, with Automation researched, still lets you extract routines.

**A work order for something no machine is set to make is accepted and waits, marked with a red `!` and the machine to set.** It starts on its own once you set a machine to the item or to a missing ingredient. A siege-wrecked machine comes back from its rebuild still set to what it made.

## 0.18.37

**Your base can grow Power Cells on farm plots.** In the Excavation plan (`m`), `P` switches the box to marking a farm plot on laid floor; one box is one plot. Stand beside a plot and press `c` to pick what it grows. From then on staff tend it with no further orders: they dimple phase space on each tile, the cell grows larger through four stages, and when it is ripe they harvest one Power Cell onto the floor and start again, until you unmark the plot.

**Farm work is the lowest-priority base labour.** Staff only tend plots when production, building and digging have the bodies they need, and waiting farm work never raises the base report's unworked-staff warning. Building on a plot tile takes just that tile out of the plot.

**Crops are data.** Each crop is a file in `assets/crops/` (schema in its README), so mods can add their own. A save that names a crop no longer loaded keeps the plot with nothing planted and says so, and you can pick a crop again.

## 0.18.36

**Inside your base you can put things down and pick them up: `y` sets one item, gear copy or downed program on the floor, and `o` picks up whatever is underfoot.** Each thing on the floor is drawn with its own mark, and a downed program shows the grey `x` of a disabled body. A floor tile holds one thing, never a stack, so floor space runs out and depots are worth building.

**`z` marks stockpile zones on laid floor with the same box as the Excavation plan, and idle programs carry loose items onto them one at a time.** Plain items on a stockpile count as base stock for building and spending, so a build can be paid from the floor. Work, needs and rest always come before tidying.

**A dropped load now spreads one item per tile across the nearest floor, and is never lost.** Before, a load landed as one pile on a single tile. When no free floor can be reached, it goes into your pack (a downed program goes to your downed store or a Quarantine Rack), with a message, and a building raised over floor items moves them aside. Floor piles in older saves spread out the same way when the save loads.

## 0.18.35

**On a battle map, programs and your character now glide from cell to cell, and the camera follows them smoothly.** Before, a body jumped a whole cell at a time and the camera lurched after every jump, so a walk read as a stutter. Holding a direction key keeps your character on its cell as it runs, so a blow struck straight after a run lands where you are drawn.

## 0.18.34

**The numpad's corner keys (7, 9, 1, 3) now walk you diagonally on the map and inside your base, not only in battle-map fights.** Before, they did nothing outside a battle-map fight. Underground they still do nothing, because there you move by facing and turning.

**On a battle map you are drawn with your own picture: the icon you drew, or your character's sprite, instead of a plain `@`.** The battle map only looked up program sprites before, so the player always fell back to the letter.

**Inside your base, rock can only be cut straight ahead.** A diagonal dig could open a pocket touching your base only at a corner, where a GC Entropy Sweep could never reach anything built in it. Bumping rock diagonally now costs no turn and says so.

**With NumLock on, the numpad's direction keys no longer also type a digit.** On the map, numpad 1 to 4 used to step you and switch the info tab in the same press.

## 0.18.33

**Programs fighting you on a battle map now fight as a pack, with one of three tactics a fight-start line announces.** Some packs still rush you, as before. Some keep together, so a fast program waits for slower packmates instead of arriving alone. Some spread out behind cover and wait, breaking cover once they see you, one of them is hit, one is lost, or they have waited six rounds. How often each tactic comes up depends on the leading program's temperament, so cautious packs lie in wait more and brutes rush more.

**A battle-map fight no longer crashes when a program's step ends the fight.** A program walking off the edge as the last of its side closed the battle and then read the board that was gone.

## 0.18.32

**`p` now opens your party as a page list like the base report's: Companions, Programs, Routines and Perks.** The party menu was a list of rows that each opened its own window. Now the roster and your perks are pages of one screen, and the remaining rows sit on two pages: Programs (read a manifest, fuse, refactor, develop) and Routines (install, etch, extract). Turn pages with the arrows or `[` and `]`, and `p` reopens the page you left. `P` from a level-up goes straight to Perks with the cursor on the list, and every roster and Perks letter key works as before.

## 0.18.31

**`i` now opens your inventory as a page list like the base report's: Items, Phase keys, Downed programs and Tools.** The pack used to be one window with a Tab between items and phase keys, while downed programs had their own window and Tools sat on the party menu. Now all four are pages of one screen, turned with the arrows or `[` and `]`, and `i` reopens the page you left. `D` still goes straight to Downed programs, with the cursor already on the list, and Tools has moved off the party menu. Long item names on the Items page continue on a second line rather than running off the edge.

## 0.18.30

**`b` now opens the base report, and the base's commands live on its Build, Research, Trade and Compile pages; `B` is gone.** The base menu and the base report were two windows onto one base, on two keys. Now the four command pages sit at the top of the report's rail, right after Overview, which shows how many commands each page has available where you stand. Commands you can't use here are hidden, as before, and a page with none left says so. Esc from a command's screen comes back to its page with the cursor on the row you used, and `b` reopens the report where you left it.

## 0.18.29

**Every Stack frame now has its own light: it falls from a direction, in a colour, at a strength of its own.** One corridor wall catches the light and the other falls into shade, and turning swaps them, so the light also tells you which way you face. Solid rock beside an open cell throws a shadow across the floor. A frame keeps its light as you step, turn and reload. Map marks, the heading and the frame map are drawn as before.

## 0.18.28

**Every battle map now has its own light: it falls from a direction, in a colour, at a strength of its own, and cover and solid props cast shadows away from it.** Before, every board was lit by the same flat light and looked alike. A fight keeps its light from start to finish; harsh light throws long shadows and soft light short ones. Movement and danger markings, bodies and hit flashes are drawn as before, and the darkest ground is always impassable and the brightest always cover, whatever the light.

## 0.18.27

**Resting in the base now costs Patch Routines: each one restores 40 Integrity, spread across your party worst-hurt first.** Before, a rest in the base healed everyone fully for nothing. A rest is never refused, so with too few patches you heal what they cover; the base also mends everyone a little each moment on its own, and a Repair Bay stocked with patches heals much faster than an empty one.

**Shields and turrets now need Charge Coils to defend.** A defence with none adds nothing to a GC Entropy Sweep or a siege and shows as Uncharged. Each charged defence uses one coil per sweep or siege, and a turret uses one per shot. Haulers keep defences and the Repair Bay stocked from your shelves, never from a production line's own output, and your town garrisons fight regardless.

**Gear now wears down with each fight, and a Refit Bench restores it.** A piece's name shows how many fights it has left, as in "Kinetic Edge 11/15". At 0 it is broken, marked with "!", and gives no bonus until refitted, and an alert warns when equipped gear runs low. The Refit Bench costs a few Core Fragments with no research needed. A refit costs half the item's recipe plus a Charge Coil, or Core Fragments by rarity for gear that was dropped. Open it with R from an item's menu or from an equipped slot, so worn gear can be refitted without taking it off. Older saves load with all gear at full condition.

## 0.18.26

**In the base report, Right and Left now walk a page's screens; Tab no longer does.** Right steps from the page list onto a page and then on through its other screens, stopping at the last; Left steps back a screen and, from the first, back to the list. Before, the arrows only crossed between the list and the page and Tab cycled the screens, so reaching Production's Power screen took a second kind of key. On the Staffing table the arrows still move between columns first, and Right past the last column steps on to the structure roster.

## 0.18.25

**The base report (B) has one highlight, and the arrow keys move it between the page list and the page.** Up and Down walk the list on the left, Right or Enter steps onto the page's rows, and Left or Esc steps back to the list; Esc on the list closes the report. Before, the list moved on [ and ] while Up and Down moved a second highlight on the page, so two things on screen looked selected at once. Now only the half you are in shows a highlight, and the keys along the bottom say what the arrows do there. On the Staffing table Left walks the columns first and reaches the list from the first column. N still opens Alerts with the highlight on its rows, and Tab and [ ] still work as before.

## 0.18.24

**A Depot placed beside a machine that makes something now accepts what that machine makes and fills itself from it while a program works the machine, with no carrier.** Before, a Depot took anything and the crew had to carry a machine's output over to it. Now a Depot with no list becomes allow-only for that output, and one you have already set up only gains the item. Building a machine beside a Depot that already stands leaves its list alone, so a Depot you use to stock a machine keeps working.

**A Depot can stand in the middle of a production line.** A machine on another side that takes the item pulls it out of the Depot, as it always could, and the map now draws the Depot joined to both machines. The crew leaves a machine's output alone while an accepting Depot sits beside it, so a full Depot backs the machine up instead of starting a carry.

## 0.18.23

**`B` opens the base report: one screen with a page rail for everything about the base — what it made, its machines and power, stock, build orders, work orders, staffing, staff health and alerts.** These used to be separate popups scattered over the base menu, and some (staff health, power per machine, stock against orders, dig and floor marks) had no screen at all. `[` and `]` turn pages, `Tab` flips between a page's screens, `Esc` leaves, and a page with something wrong carries a `!` on the rail. `B` reopens the page you last read; `N` still opens Alerts, and reaching Alerts any way now marks them read. Inside the report `[` and `]` no longer change the volume.

**A Defrag Bay or Sandbox now serves at most two programs at a time; a third waits in reach, still draining, or walks to an amenity with a free place.** Before, one amenity refilled every program standing beside it at once, so a single bay could carry any crew. A program already being served keeps its place until full, places go to the emptiest program first, and a program posted at a job beside an amenity takes no place at all. The Staff page's Coverage screen says how close each need is to having enough amenities.

## 0.18.22

**A base floor tile now costs two Core Fragments instead of one Blank Substrate, so the base grows without waiting on a Lathe.** Each tile used to wait on a Lathe turning four fragments into a Blank Substrate, which made expanding the base slow. The crew pays from the base's own storage and never from your pack; you can still lay a tile from your pack with `v`. While cells are marked, the plan keeps a standing Core Fragment order in your work order queue, and a Blank Substrate order only for floor finishes, which still cost 3 Blank Substrate each.

## 0.18.21

**Your base now has a sound of its own: a low machine hum, with beeps, chirps and warbles every few seconds.** Until now the base was silent apart from the sounds of work and fights. The hum starts when you step into base space and stops when you leave, when a fight starts, or on the death screen. It follows the `[`/`]` volume, set quieter than the other sounds. The clips are generated by `scripts/ambient-sounds.py`.

## 0.18.20

**On the tactical map, enemies now fight with a personality that depends on their species.** Brutes (rootkit, botnet, worm, scrapper) charge the nearest body and ignore cover; hunters (cipher, zero-day, trojan, polymorph) go after the wounded and the easy kill, and leave you for last; skirmishers (glitch, sprite) keep their distance behind cover and pick at the weakest; cautious programs (drone, construct) hang back, and back off further when hurt. Every other species fights exactly as before.

**Personalities are data, so a mod can add one or give a species a different one.** Each is a file in `assets/behaviours/` that weighs things like the target's health, a kill in reach or cover, and a species names its personality with `behaviour:`. A species naming one that does not exist fights the old way and logs a warning. These four personalities are hand-tuned and come out somewhat easier than the old behaviour on the measured fights (`docs/measurements/2026-10-12-tactical-personality-training.md`).

## 0.18.19

**In a group battle you can now see each blow land: a number floats off the row it hit, the row flashes, and the picture window reacts.** Damage floats red as `-N`, a critical hit floats larger in white as `CRIT -N`, healing floats green as `+N`, a miss or fumble shows a dim `miss` or `fumble`, and a kill shows `KO`. Several blows on one row spread out side by side instead of stacking. The picture shakes when the program in it is hit and gets a `KO` stamp when it falls.

**The numbers now match what the battle log says happened.** Before, floats were guessed from health changes between frames: they could not show a miss or a crit, a kill showed the next enemy's health, a skipped round collapsed into one number, and an enemy group's damage bar could jump to another group when the front group died. Now each log line carries the blow it describes, and the screen draws exactly that, in step with the log. Skipping a round shows every blow in it.

## 0.18.18

**A program's manifest now opens straight onto you, with the whole roster in a rail down the side.** The separate picker is gone. The rail lists you, then your party in slot order, then everyone else A–Z, and puts a `!` on anyone who needs you: unspent perk or stat points, banked points, or an idle program. ↑/↓ page like ←/→, a digit or lowercase letter jumps to that row, and watching moved to `W`.

**The STATS page is a summary band and three columns, and each fighting figure shows where it ranks on your roster.** A band at the top names what needs doing and the key that does it. Damage, attack, mitigation and power carry a place (1st, 3rd…) and a pip bar, and so do a program's potential and work aptitude among the other programs. Long rows wrap instead of being shortened. SCORE, SOCIAL, TALK and the dossier sit in the same frame, and the dossier is no longer a separate popup.

## 0.18.17

**A new base now starts 9 cells tall again, keeping its 19-cell width.** The last release meant to make the opening floor wider but made it taller as well. Bases in existing saves keep the floor they already have.

## 0.18.16

**A new base now starts 19 cells across instead of 9.** The opening floor was too small to place all the beginner structures without digging first. Bases in existing saves keep the floor they already have.

## 0.18.15

**On a battle map, a blade's slash now cuts away from the program that swung it.** Before, the cut always ran from the top-left of the target to its bottom-right, so a swing at something above or to the left of you looked like an attack coming back at you. Streaks, beams and other weapon effects already pointed the right way.

## 0.18.14

**Placing a structure where one of your programs is standing now goes through, and the program steps aside to the nearest free floor.** Before, the placement was refused with "one of your programs is standing there", often for a wanderer hidden behind the deploy menu. Rebuilding a wreck works the same way instead of waiting for the program to move, idle programs no longer wander onto a placed build site, and a program that ends up on one is moved off before the structure goes up rather than being left inside it.

## 0.18.13

**Your base crew now cuts marked rock even when there is no Blank Substrate to floor it with, and floors the cut cells later once substrate arrives.** Before, a base without a Lathe left every marked cell untouched and the staff idle. Cells already cut are floored before new rock is opened, and the dig plan's standing Blank Substrate order still covers every cell you marked. Cut ground stays bare until it is floored, and nothing can be built on it until then.

## 0.18.12

**The level cap now rises by 10 levels per sector instead of 11, so sector 2 caps at 11, sector 5 at 41 and sector 10 at 91.** Sector 1 still caps at 6. Each sector's level band is narrower, so gear matters sooner and levelling alone clears fewer sectors. From sector 11 on there is almost no room to spare: by the game's own projection a fully geared party at the cap of 111 is two levels short of sector 12, a deliberate tradeoff. A character already above the new cap keeps their level and stops gaining more until the next sector.

## 0.18.11

**Battle maps now carry derelict set pieces: conduit walls, server racks, hull plates, fallen pylons, a crashed drone, coolant tanks and power cells, with scattered cables, glass and dead screens as decoration.** They block movement and sight and give cover, and most can be broken: aim a swing at one, or catch it in a routine, and it turns to rubble that slows movement but no longer blocks. Power cells and coolant tanks explode when destroyed, hurting every body in the blast on either side, and one explosion can set off the next, up to three in a row. Hostiles will smash a wall that keeps them from you and will set off an explosive beside your party; your companions on auto-attack never set one off where it would catch your own side. The aim readout names a prop with its condition and marks it explosive. Pieces and set pieces are files in `assets/battle-props/`, each with a 16x16 sprite that can be redrawn in the Sprite Forge or replaced by a mod. Siege boards are unchanged.

## 0.18.10

**A downed program is now revived in a Holding Cell, a new base structure unlocked by the Containment research, instead of anywhere you stand.** Pick a downed program beside the cell and spend a Reinitialization Protocol: the program boots locked in the cell's pen, and a posted warden works on it. Each few beats it makes a decompile attempt, and each failure makes the next more likely. On success it joins your roster; after five failures it breaks down into salvage in the cell's output. A prisoner does not work, fight in a siege or count as staff, and a destroyed cell gives the program back as a downed record. The Teardown Rig no longer jams when its worst-case payout is larger than its output can hold.

## 0.18.9

**The battle map's ground is textured now, so open, rough, cover and blocked cells differ in pattern as well as in brightness, and each terrain looks its own.** OpenGrid, Deadlock, NullSector, Backplane and a siege's base floor each have their own tiles, and other ground uses a shared set. Every tile is a 16x16 image in `assets/sprites/` that can be redrawn in the Sprite Forge or replaced by a mod, and a cell with no image draws the flat colour it always did. The colours stay faint so the move, cover and danger highlights still read on top.

## 0.18.8

**On the surface map you now see only a circle around you, and the rest is fog.** A new stat, Perception, sets how wide the circle is: 5 tiles at base attributes, wider with Analysis (0.5 a point) and a little with Entropy, with no cap. Ground you have walked past stays drawn dim and is kept in your save, ground you have never seen is black, and settlements, your base, nests and Stack links you have seen stay drawn. Creatures show only inside the circle, and hover, click-travel and examine ignore what you cannot see. Base space, the Stack and battles are unchanged. Older saves load with no memory of the map beyond where you stand.

## 0.18.7

**A run now ends with a score card, and the score from past runs makes your next character a little stronger.** The card counts the foes you beat (weighted by their level), bosses, programs you compiled, achievements, your deepest Stack depth, phase keys and structures standing, then scales the total by mode and enemy strength. You see it on the death screen, on a new screen after the escape ending, and on a Score tab in your own manifest (Tab switches between Stats and Score). Each death or escape adds the run's score to a lifetime total. That total pays a capped bonus at character creation: extra stat points after creation, extra perk points and extra starting Credits. Abandoning a run adds nothing.

## 0.18.6

**Character creation's Points step starts with nothing spent, and each attribute shows a bar again.** Before, the step opened with all 20 points already spread at random, so you had to take them back before placing your own. Now every point is yours to place. Each row also draws its points as a `[####----]` bar again, as wide as the most that one attribute could hold. The bar went missing when creation and the level-up screen started sharing one row layout.

## 0.18.5

**On the world map, a click picks a place.** Click a square on the map or a row in the side list to select that place and see its details, the same as pressing its row key; `C` then points the compass at it. Where two places share a square, such as a nest beside home, clicking it again moves to the next one. Before, only the row keys could pick a place.

## 0.18.4

**Some routines now wind up over several turns before they land.** Starting one spends its Power at once and roots the program in place. On each later turn you hold it (`h` in a group battle, `H` on a battle map) to build it up, or release it (`x` / `X`) early for a weaker hit. At full charge it fires on its own, and its cooldown only starts once it has fired or been cancelled. A stun cancels it, and so does fleeing a group battle. A charging program shows `charging k/N → target` in the battle rows, or a `CHG k/N` tag and a highlight on the aimed cells on a battle map. On a battle map the hit lands on whoever is standing in those cells when it fires, so a target can step out of the way, and an ally can step in.

**Two new routines: Haymaker Single and Long Compile Single.** Haymaker winds up for 3 turns to hit one adjacent target for 15–21. Wild programs can roll it, so expect hostiles that telegraph a big hit you can stun, run from or race. Long Compile charges for 3 turns to hit one target up to 6 cells away for 18–26. Both are researchable.

## 0.18.3

**A world map of the surface.** Press `g` on the surface to open it (underground, `g` still opens the Stack map). The map starts in fog and clears where the party has walked. The areas around your base, your outposts and your trade routes show without being walked. Towns are coloured by how they regard you, from red Hostile to yellow Allied. A Mainframe shows ▲, ▬ or ▼ for whether its trade is rising, holding or falling, and a Server says whether it will grow into a Mainframe soon. Trade routes are drawn as lines, red where a hostile town preys on them. Pick a place with its row key to see its details; `C` points the compass at it, `P` re-centres on the party, the arrows pan and Esc closes. Nests are shown but the compass cannot point at them. Fog is saved, survives a breach, and an older save simply starts with none.

**The compass can point at your outposts.** They are listed in the compass picker (`u`) after the Stack links, nearest first.

## 0.18.2

**Picking a floor finish is a menu now.** In the Excavation plan (`m`), `[F]` used to step through the finishes one at a time. Now it opens a list of every finish, each with a colour swatch beside it, plus plain and strip. Pick one with its row key or the arrows and Enter; Esc goes back to the plan without changing the brush. A box you have started stays started.

**Twelve more floor finishes**, for fifteen in all: Teal Tile, Olive Matting, Ochre Clay, Umber Boards, Wine Rug, Plum Felt, Violet Mosaic, Jade Tile, Sky Glass, Rose Carpet, Saffron Weave and Ash Concrete. Five of them use new shades (`Jade`, `Sky`, `Rose`, `Saffron`, `Ash`), which mods can use too. The soft ones — matting, boards, rug, felt, carpet and weave — put programs at ease the way Cobalt Carpet does. None of the new finishes has a sprite yet, so each draws as its colour with an edge, and they appear in the Sprite Forge's list ready to be drawn.

## 0.18.1

**A sprite can have two frames that alternate.** A sprite drawn 32 pixels wide by 16 tall is split into two frames that take turns, 600 ms each by default; a `<name>.anim.ron` beside it sets `frame_ms`. Programs on the map start their cycle at different moments so a crowd does not blink in step. With effects off (`\`), every sprite shows its first frame. A sprite that is neither 16x16 nor 32x16 is now refused with a warning and the entity draws its letter instead; before, other sizes were stretched to fit.

**The Sprite Forge edits both frames.** `[1]` and `[2]` switch frames (the first `[2]` copies frame 1), `[D]` deletes frame 2, and `[-]`/`[=]` set the speed in milliseconds. The preview plays the animation, and `[u]` undoes frame changes as well as painting. Saving two frames writes the wide image and its `.anim.ron`; saving one frame removes the `.anim.ron`.

## 0.18.0

**Breaking: saves from before this version no longer load.** Destroyed structures are now remembered in the save, so the save format goes from 36 to 37.

**A structure destroyed by a raid or siege leaves a ruin you can rebuild.** Once no siege is running, each ruin becomes a rebuild site on the same spot that costs what a fresh deploy costs. A structure that runs a job waits for you to pick the program for it; the rebuild picker and the awaiting sites say what they are waiting for. A ruin whose ground has since been taken is dropped, and the log says so.

**Building goes in order of production level.** Build sites are raised lowest level first, so a base is rebuilt from its foundations up: a structure that makes raw material is built before one that turns it into something else. The level is worked out from what each structure makes and needs when the game loads, so modded structures are ordered too.

**`[c]` is now the interact key.** Beside a rebuild site it opens the program picker; it still opens Transfer where Transfer applies. When several things are next to the party, it asks which direction you mean.

## 0.17.1

**Menus use the same keys throughout.** In character creation, Enter moves to the next step and Esc goes back on every step, and every step's footer now says so. Pressing Enter after drawing your own sprite keeps the drawing and moves on to Colour; before, it returned you to the sprite list. All confirm prompts now take y or n, or Up/Down and Enter on the highlighted answer, and Esc cancels. Other keys do nothing; extract used to cancel on any other key, and number keys no longer answer a confirm. Selling a program, resetting perks or talents, and extracting a routine now start with No highlighted. Notifications close on Enter as well as Esc, Esc on the main menu asks whether to quit, and the ending screen's footer mentions Right.

**Phase Key boosts are roughly doubled.** The combat percent each key gives was too small to notice.

## 0.17.0

**There are now ten Phase Keys, and with all ten you can leave the Basin.** The guardian at the end of each Stack zone from 1 to 10 can drop that zone's key, and the third guardian you beat in a zone always drops it. You cannot build or step through the zone portal until you hold the key for the zone you are in. Each key gives a small permanent boost, listed on a new Phase Keys tab in the inventory (press Tab). With all ten keys, from zone 10 on, you can build the Basin Exit; using it plays the ending, marks your character sheet as Escaped, and lets you keep playing. Warping to a deeper zone gives you the keys of the zones you skipped. Twelve new achievements track the keys and the escape.

**Breaking: saves from before this version no longer load.** Phase Keys are stored in the save, so the save format goes from 35 to 36.

**The setting is now called the Phase-Manifold Basin, not the Grid.** Item, structure and story text said "the Grid" for the world you are trapped in, which clashed with the Power Grid that senses power. The world is now the Basin everywhere, and "Power Grid" is unchanged. The Core Fragment's breach text is corrected to match.

## 0.16.6

**The tutorial now teaches how you get Core Fragments and ICE Breakers.** A beaten program leaves its body rather than fragments, and the old missions never said so, so a new player could fight for a long time and never see a fragment. Two new missions cover it: Strip It Down has you press D and take a downed program apart with the Salvage Clamp, and Arm a Decompile has you compile an ICE Breaker before your first decompile. It pays two more ICE Breakers, so a failed decompile can be retried. Scrap Run, First Decompile, Collect and Break Ground are reworded to match. The hint under an extraction job now points to D and the tool you already have rather than to a Teardown Rig. A run already past these steps skips them, and a finished tutorial stays finished.

## 0.16.5

**The in-game help is up to date again.** Every page was checked against the game and corrected where it had drifted. Character creation now describes all eleven steps, eight classes and the 20-point stat pool. Level caps, portal costs, roster limits, the perk list and several keys are fixed. The help no longer says a breach clears your fragments, because it does not. Three new pages cover breeding, sieges (wild sieges, nemesis bands, the Entropy Sweep and settlement raiders) and staff morale (needs, mood, sulking, friends and rivals). Existing pages now cover the Mod Bench, the Power Siphon, stacked status effects, opportunity attacks and the remote and broadcast decompile research. Outside the help, the Splice Rig no longer says removal fragments are lost at a breach, the Privilege Ring says what it actually does, and the Breeding Bay gives the real hatch time of about ten minutes. Also fixes the 0.16.4 glossary, whose word "spell" broke a test that keeps fantasy words out of the game's text.

## 0.16.4

**The first help page now ends with a glossary.** "Start here" lists the game's own words with the usual RPG word for each in brackets, for example Integrity (hit points), Program (monster), Routine (spell or skill), Decompile (tame), The Stack (dungeon) and Credits (gold). Twenty terms in all.

## 0.16.3

**The sprite editor can now open and change the game's own sprites, and you can use it with the mouse.** It is a developer tool, turned on by starting the game with `FERAL_DEV_SPRITES=1`. Before, it could not open the full-colour sprites the game ships with (`name.colour.png`). Now it opens them and saves them back to the same file. Its palette goes from 19 colours to 63: the nine-step grey ramp plus nine colour families of six shades, picked to match the shipped art. The palette is a grid you can click, and the preview shows a colour sprite tinted the way the map draws it. New tools: fill (`f`) and a colour picker (`i`, or Alt+click or middle-click). A row of buttons under the canvas does the same as the save, undo, clear, brush size, tool and back keys. In the sprite list, click a sprite to select it and double-click to open it. New art is saved as a colour sprite if it uses any colour outside the grey ramp. Saves from before this version still load.

## 0.16.2

**The main menu and the load list no longer burn CPU while they sit open.** Both screens re-read and decoded every save file on every frame, so a player with a few saves had the menu using over half a CPU core while idle (about 59% with four saves, against 10% with none). Each save is now read once and only read again when the file changes.

## 0.16.1

**A program that beat you can now come back with a band of its own and lay siege to your base.** Before, a nemesis only grew stronger where it stood. Now it gathers other wild programs around it, up to three followers, and once the band has mustered for long enough it marches on your base. If you are at home the fight is a real siege on your base map; if you are away it is settled off-screen at the band's size. If the leader survives, whether the siege is won or the band loses heart, it returns to where it started, one grudge worse, a rung higher in rarity, and starts gathering again. Capture the leader mid-fight and it is yours, and the march ends. Saves from before this version still load.

## 0.16.0

**You can now breed two of your programs in a new Breeding Bay and raise a child that can end up stronger than either parent.** Before, the only ways to grow your roster were taming and fusing. Now you build a Breeding Bay, spend a Breeding Seed, and pick two parents (a program cannot breed with itself, and bosses cannot breed). The child hatches in about a sortie's time, arrives at your base as a level 1 program, and shows its generation on the program sheet. Some pairs have a fixed hybrid: a worm and a virus always breed a botnet, and the rest breed one parent's kind at random. The child's rolls come from its parents' with a small random nudge, and each generation of breeding raises the ceiling a little, so a deep bloodline can read above 100% on the potential line (for example "Excellent (112%)"). Both parents rest for a while afterwards but can otherwise still fight, work and be fused. A bay holding a child cannot be demolished, but a raid or siege can still destroy it, and the log names each child lost. A mod's hybrid species no longer spawns in the wild even if its file lists habitats. This changes the save format, so saves from before this version will not load.

## 0.15.16

**Closed-off spaces in your base are now rooms, with doors to get in and out and a quality that changes how the crew feels and works.** Before, every cell of floor was the same wherever you built. Now a space enclosed by walls or rock is a room: a bed makes quarters or a dormitory, a recreation machine a rec room, a bench a workshop. A new Door is the one thing the crew can walk through, so a wall with a door in it still closes the room. Each room is Cramped, Plain, Fine or Superb from its size, its laid floor and how crowded it is. Needs refill faster in better rooms, workshops work faster, and programs have new thoughts about cramped, fine and superb rooms and about roommates they like or dislike. Hold Alt to see every room tinted and labelled, and inspecting a machine says which room it is in. A new help page explains it. The programs' memories page also scrolls with Up and Down now, so a long list no longer runs off the screen.

## 0.15.15

**On the battle map, each cell you could step to now shows one colour, and the key no longer disappears.** Before, a cell could be tinted blue for move, green for cover and red for danger all at once, which mixed into a colour the key did not name. Now danger wins over cover, and cover over move, so every cell reads as one of the three. The key in the bottom-left corner of the board now moves onto a second row when the window is narrow instead of vanishing. The battle maps help page also explains the marks a body carries: difficulty colours, the rarity bar, the integrity bar and status words, faint and dark red bodies, the grey x, and the floating numbers.

## 0.15.14

**The battle screen's picture now has a column of its own.** The program being shown sits centred in a panel at the left of the battle log, divided from the log by a line in the same colour as the frame, rather than in the log's top corner. The "Your party" heading also no longer has the log's border drawn through it.

## 0.15.13

**You can now build implants into your own avatar at a Splice Rig.** Everything else that raises you either swaps out or only ever adds; an implant is the one thing that trades. Each costs Neural Load against a cap that grows with your level, drains Power for as long as it is installed, and can be removed again, at a price. Standing next to a Splice Rig, press `I` to install or remove one. Six implants ship: Ripper Fibers, Dermal Lattice, Overclock Spine, Ghost Handshake, Black Ledger and Dead Man's Switch. The rig and its two splicing research nodes unlock at the base, the status bar shows your Load, and the help pages explain the rest.

Going over the Load cap is allowed. While you are over it, a fight can open with a rejection glitch on you, and some implants carry a downside of their own. A player with no implants sees no change at all.

## 0.15.12

**The battle screen now has a picture window.** A square to the left of the battle log shows the program whose turn is being told — yours, a companion's, or a hostile's — and returns to the first hostile in line between turns. Programs without art show their symbol, and you appear as the icon you drew if you have one.

## 0.15.11

**A program sent on a sortie while carrying something now leaves the load on the floor of the base.** It used to take the load away with it and hold it for the whole trip, where nothing could take it back; now the pile waits on the tile it left from, and an idle hauler can carry it home.

## 0.15.10

**A program that loses its job while carrying something now puts the load on the floor instead of losing it.** When its machine is demolished, destroyed in a raid or burns out, when another program is posted onto its job, when it is called up as a reinforcement, joins your party, is fused, sold, extracted or killed for good, is taken for study or locked in a Power Siphon, or is knocked out and sent to a Repair Bay, what it held used to vanish. It now sits on the floor as a pile, drawn with a mark on the base map and named when you examine the tile. An idle hauler with nothing to collect from its own machine carries the nearest pile that a reachable depot will take home. A hauler stranded too long also drops its load where it stands rather than walking it to a depot.

## 0.15.9

**The base bench now measures bonds and morale, and can tune the social memories.** A `bench` report adds how the staff's morale split across its bands and how spread out it was, how the relationships between programs sorted into bonds (Friend, Rival and so on), and, for every kind of memory, how often it was struck and how often it was new. `bench tune` can now move a memory's valence, half-life, strike cap, stack decay and mood, and an interaction's weight and sulking. `dev-tuning/memories.ron` asks `bench-economy` for some Friends and Rivals and a thin tail of uneasy and devoted staff by moving the ten social memories and the nine conversations that write them; like the others it writes a proposal for you to read and nothing in `assets/` changes. A knob on a field its file leaves out, or on a path outside `assets/`, is now refused when the objective loads rather than partway through a search. See `dev-tuning/README.md`.

## 0.15.8

**The base bench now measures the staff, and can tune how they feel.** A `bench` report adds how much of the time programs spent on shift (not downed, off for a need, on a break or at downed tools; a program carrying a load counts as on shift whatever its mood), their morale, how often they sulked, how full each need (Coherence, Slack) was and how often one fell critical, how many tantrums and frays broke out and when the first fray came, and how much time went on each grievance step. `bench tune` can now move a need's drain, how much faster it drains at work, its critical and content lines and its weight on morale, how fast a Defrag Bay or Sandbox restores a need, and the strength of each thought. `--no-sieges` (an objective's `sieges: false`, or `FERAL_DEV_NO_SIEGES=1` in the game) turns the siege clock off so a long measurement is not cut short by a siege it was not measuring. `dev-tuning/staff.ron` is a staff objective on `bench-economy` for 6,000 ticks with sieges off; like the others it writes a proposal for you to read and nothing in `assets/` changes. A proposal is the search's best candidate, or the average of its final generation if that scored better, or the shipped values when nothing beat them. See `dev-tuning/README.md`.

**Programs no longer get boxed in by other programs standing in a corridor.** A program on a job now squeezes past one standing in its way, which takes a moment longer than a clear path, and a program carrying a load that truly cannot reach anywhere sets the load down in the nearest store that takes it rather than standing holding it forever.

## 0.15.7

**The base economy can now be measured and tuned without playing it.** A new `bench` tool runs a saved base for a fixed number of ticks and reports how busy each machine was, how much each line made and what the base built, and a second mode searches machine speeds, capacities and power draw for values that put those numbers inside ranges you set. It writes a proposal for you to read and apply by hand; nothing in `assets/` changes. The shipped `dev-tuning/economy.ron` is a demonstration only: the `chains` base it runs on has nothing emptying its machines, so its proposal should not be applied. `bench run --order item:qty` queues work orders first so programs haul; that helps `chains` for about a thousand ticks, not for a whole run. A new `bench-economy` dev-save template is `chains` rearranged so those orders keep flowing for thousands of ticks (wider floor, a Depot beside each production line, three Power Conduits, a Sandbox and a Defrag Bay), and `dev-tuning/economy-bench.ron` tunes against it. See `dev-tuning/README.md`.

**A machine with no power is no longer given a worker.** When the grid could not run a machine, a standing work order could still send a program to it, and that program stood there making nothing for as long as the order lasted, so the order stalled whenever the grid went dark. Programs are now sent to the machine that can restore power instead, and a dark machine is left alone until it has power again.

## 0.15.6

**Attacks on a battle map now look like what they are.** Ranged weapons fire a train of pulses, melee weapons slash, heavy single hits draw a beam, debuffs and drains crackle, and blast routines go off as an explosion that shakes the screen. Before, every attack was the same streak. Each weapon and routine picks its look from a file in `assets/effects/` through an `fx:` line, so mods can add their own; anything without one keeps the plain streak.

**Heals and buffs now show on the battle map too.** A heal sends a green ball to its target and the tiles it covers flash green; buffs do the same in cyan.

## 0.15.5

**Crawlers, Drones, Overseers, Proxies, Rootkits, Sentinels, Sprites, SubProcesses, Trojans, Wintermutes and Worms now have their own art on the map too,** so every program has a picture instead of a letter. Each is a mix of two of the first six programs' art, drawn in the colour that program was already shown in; programs that share a colour are told apart by shade and shape, and the two bosses wear crowns.

**Hovering over one of your programs on the map now names its species after its name** — `0x000001 (Drone)`, or `Bob (Cipher)` for one you renamed — since neither a handle nor a name you chose says what the program is.

## 0.15.4

**Constructs, ZeroDays, Glitches, Ciphers, Viruses and Scrappers now have their own art on the map instead of a letter.** All six share one body in six colours, each in the colour that program was already shown in, so the map still reads the same at a glance.

**Four new research nodes let you decompile from farther away and take in a whole group at once.** Remote Decompile and Long-Range Decompile raise how far from a downed program you can decompile it (to 4, then 6); Broadcast Decompile and Wide Broadcast Decompile make one decompile reach the downed programs around its target as well, one catalyst each, out to radius 1, then 2. Each node's menu row names what it grants.

**The deploy menu opens by category, with the Home listed directly.** Choosing a category opens its structures as a submenu, so the list no longer runs every structure together.

**On a battle map, a hit floats its damage as -N over the body and a heal floats +N.** The number is what actually landed, after mitigation and caps, and it rises and fades instead of the heal's old bouncing +.

**A Depot's fill bar stands up its right edge,** so it no longer sits on top of the damage shown along the top of the tile.

**On the Perks step of character creation, a long perk description now wraps** instead of running off the panel.

**Four new research nodes let you decompile from farther away and take in a whole group at once.** Remote Decompile and Long-Range Decompile raise how far from a downed program you can decompile it (to 4, then 6); Broadcast Decompile and Wide Broadcast Decompile make one decompile reach the downed programs around its target as well, one catalyst each, out to radius 1, then 2. Each node's menu row names what it grants.

## 0.15.3

**The controls help page now lists `u`, the compass.** The destination
picker has been on `u` on the zone map, but no help page mentioned it, so you
could only find it by accident. The new line says what the picker lists and
how to point the compass at a place or clear it.

## 0.15.2

**A program can carry several status effects at once, Poison now stacks up
to five times, and two new effects arrive: Throttled, which cuts attack by a
quarter, and Locked, which blocks all healing.** Before, a body held one
effect and a second replaced the first — a fumble that left you Exposed and
then Stunned kept only the stun. Now both stay, each counting down on its
own, and the battle screens list them all with their rounds left (`PSN×3
(2)`). Data Poisoning applies the stacking Poison; the research tree adds
Thermal Throttle and Write Lock. Locked stops every heal, including Regen
and healing items, which used to go around the check.

Status effects are now data files in `assets/statuses/`, so a mod can add
one without touching code.

## 0.15.1

**You can build a Power Siphon and pin one of your base staff programs into
it to run the base: it adds 4 to the grid for as long as the program is
held.** Walk up to the siphon and press `P` to choose a staff program, or to
release the one inside. A held program does no other work and resents it —
the longer it stays, the lower its mood sinks, until it sulks and eventually
refuses work — and it comes out at a quarter of its Integrity or less. The
grudge fades on its own once it is released. If the siphon is torn down or
destroyed, its program is released the same way. There is no cap on how many
you build; the cost is the programs you give up.

## 0.15.0

**Your programs now grow through their attributes, and you can choose where
a program's level-up points go.** Before, each level added fixed HP and
attack and a program's attributes did nothing. Now a level gives a program
Parity and Analysis points by default, and its attributes set its HP, attack,
Power, how often its attacks land unchecked or fumble, and how long statuses
hold on it. On a program's Manifest, the Stats tab lets you hold its points
with `H` and spend them with `S` on the same Points screen you use for
yourself; turning the hold off spends any banked points the default way, so
an ignored program is never weaker. A program posted to mine now mines at its
own Analysis, so a levelled miner succeeds more often. Fusing two programs
keeps any points a parent was holding. **Saves from earlier versions no
longer load.**

## 0.14.7

**Entropy now changes how your attacks go: each point above 40 makes them
more likely to land unchecked and more likely to fumble.** Before, Entropy
did nothing and could not be bought, and every attack — yours and every
program's — landed unchecked 8% of the time and fumbled 5%. Now your own
Entropy moves both, up to 20% and 11% at Entropy 100, and it is offered on
the Points screens beside the other attributes. Your class's starting Entropy
counts too, so an existing character's odds shift when the save loads: a
Leech's to about 11% and 7%, a Saboteur's to about 15% and 8%, a Bastion's to
6% and 4%. Programs keep the old odds. The Attributes help page now says what
each of your six attributes does.

## 0.14.6

**Machines that feed each other now run as one production line, staffed by
one worker.** A Mining Node beside a Lathe, or a Power Conduit beside the
Winding Node it powers, is a line: a standing job on any machine in it is set
on all of them, the base roster shows it as one row naming the machine being
worked, and a single program runs it, always on the machine nearest the
finished product that can make progress and never leaving a wanted batch
half-made. Before, every machine in a chain took a worker of its own; now the
rest of the crew stays free, at the cost of throughput — a line of three
makes less than three staffed machines did. Leave a gap between machines to
split a line in two. Teardown Rigs always stand alone. The new Production
lines help page explains it.

## 0.14.5

**A battle map now tells you what its colours mean.** A key in the board's
bottom-left corner names each wash on the ground — move, cover, danger,
aim, hits — showing only the ones drawn at that moment, and the Battle maps
help page explains each. The cells a routine will hit are now white, the
aim cursor's own colour; they were a stronger shade of the danger zone's
red, so the two read as one wherever they met. A body standing in cover now
wears a small green sunrise in its top-right corner instead of a triangle
that mirrored the difficulty mark opposite it.

## 0.14.4

**A sulking program now acts on its grudge.** Once a program's grievance
reaches a sulk, its idle talk turns sour: it complains, slights and insults
more, and any gossip it passes on is ill. It will not stand idle with a
program it dislikes, refuses a post right beside a rival, and, idle beside a
machine, may spoil a unit of that machine's output. Staff nearby who see it
remember the sabotage and spread word of it, so one sulk can sour a base.
Before, a sulk only kept a program off the line. Modders can weight what a
sulker says with `sulking` in `assets/interactions/` files.

## 0.14.3

**You can now read what your programs said to each other.** When two idle
programs talk, the exchange is kept as a few lines of dialogue that name the
speaker, the listener and, often, what they talked about: another program, a
species, a structure, a job or a spot on the base. A new TALK tab, reached
with Tab after SOCIAL on a program you own, lists its recent conversations,
newest first, and a speech mark appears for a moment over a program on the base map when
it speaks. Conversations are kept in your save; older saves load with none.
Modders write the dialogue as `exchanges` in `assets/interactions/` files,
with `{speaker}`, `{listener}` and `{topic}` slots.

## 0.14.2

**Idle programs on your base now pair up and talk to each other.** Staff
with nothing to do used to stand about without any effect on one another.
Now, every so often, an idle program speaks to a neighbour: small talk, shop
talk, jokes, compliments, complaints, slights or insults, and each leaves a
memory that moves the listener's opinion of the speaker, so a base can start
a friendship or a feud on its own. A program may instead pass on gossip, a
one-hop copy of a memory it holds about a third program, which the listener
takes up as hearsay and which does not spread further. Each program now has
a Sociability, Reserved, Sociable or Chatty, shown on its SOCIAL tab, that
sets how often it speaks. Modders can add their own talk as files in
`assets/interactions/`, and a memory def can declare `spreads_as` to say how
it is gossiped. No save change.

**A program's morale now reflects where it is standing, not only what has
happened to it.** Morale used to be the sum of memories alone, so the
layout of your base and its power budget changed nothing. Five situational
thoughts now weigh on it while they hold and vanish when they stop: beside
a rival, beside a friend, unpowered, a machine running and no amenity. They
show on the memories page as rows marked "now", and their total is capped so
that situation alone cannot start a sulk. Wording and weight are files in
`assets/thoughts/`. No save change.

**Programs on your roster now have a standing with each other, shown on a
SOCIAL tab.** Press Tab on an owned program's manifest to switch between
STATS and SOCIAL. Opinion of another program falls into five bands: Enemy,
Rival, Neutral, Friend and Close. A worker avoids a rival's neighbourhood,
a brawl has witnesses, and a program that falls, is let go or is fused is
grieved by those who knew it, or celebrated by a rival or enemy. Before
this, opinions existed only as memories nobody could read as a relationship.
No save change.

**You can now add and remove affixes on weapons and armour at a Mod Bench,
and a new Affixes research tree supplies them.** Affixes used to be found
or not at all. The bench applies researched affixes for materials and
strips any affix, found or applied, with a copy holding 1 plus its fusion
tier of them. The Affixes tree is hidden until a study attempt finds each
node, and holds three new affixes: Deflecting and of Deflection, which add
Deflection (DEFL), a flat reduction to every hit taken that is not scaled
and has a hard cap, and of Introspection. Research-only affixes never drop.
Gear rating prices Deflection as soak against a reference hit. A
`dev-saves/` modding template starts with a bench and Deflecting researched.

## 0.14.1

**The Points screen and the Perks menu now show what a choice does in a
fight before you make it.** Since 0.14.0 a level-up grows no stat by
itself, so the level-up page's fight figures barely moved and nothing
showed what a stat point or a perk bought. The Points screen now shows hit
chance, damage per swing and swings to win or be downed against a typical
program of your zone, now → with your pending spend, updated on every key.
The Perks menu shows the same for one more level of the highlighted perk,
and buying one opens a page saying what it changed. The figures come from
the real fight calculation, so a spend that an emulated body ignores shows
no gain. The level-up page also gains a Mitigation row when that stat
moves.

## 0.14.0

**Levelling up now gives you six stat points to spend yourself.** Your stats
come from your attributes: Parity sets max HP, Analysis sets Atk and
Decompiler, Footprint gives HP and mitigation, Bandwidth sets max Power,
and Persistence resists status effects. A level-up banks six points, and
the new Points screen, reached from the level-up page or with `S` on the
Perks screen, previews what each point buys before you commit. Creation
spends its pool on the same screen. Four Parity and two Analysis a level
match the old automatic growth exactly; that spend also raises Extraction
by 0.01 a level, up to its 0.10 cap at level 11, which the old growth did
not. Arena fights no longer level anyone, so a staged build is measured as
built. **Saves from 0.13 do not load** (save format 33).

**Respawn raises fallen bodies on a battle map back into the fight, on your
own side.** Any wild program might carry it — beat one and extract the
routine the same way as any other hunt-only move. Cast it and up to three
of the board's grey `x` marks nearest your aim rise as temporary allies, at
three-quarters of what they had standing when they fell, drawn in a dark
red-grey so a raised body reads as what it is. They fight for the rest of
that battle only: no XP, no roster slot, gone the instant it ends, and
casting again replaces only your own side's set. A hostile carrier can
raise its own fallen the same way, and killing one of those pays you
nothing. **Spawn Priority**, a new perk, makes both a raised body and a
forked program hit harder for it.

## 0.13.247

**The policy trainer can score an existing enemy policy without training a
new one.** `train --eval <file>` fights the named weights and the uniform
baseline on the same seeds and prints both, scenario by scenario. Run
against the combat changes since August, the shipped policy still roughly
doubles the enemy's win rate over uniform play, so it stays as it is — see
`docs/measurements/2026-09-28-enemy-policy-after-combat-changes.md`. Saves
are unchanged.

## 0.13.246

**The Depot filter lists weapons, armor, modules and etched disks as one
row each.** Every piece of gear and every routine's disk used to be its own
row, which made sorting a shelf a long scroll. Now Left or Right on a
family row denies or allows all of it at once, and the row reads allowed
only while every member is. Saves are unchanged.

## 0.13.245

**A Drop Pod Terminal fires one of your base programs into a battle-map
fight.** Research Drop Pods (after Dispatch, zone 2), build the terminal,
tick POD beside the programs you trust on the Base staff table, and run
Call Reinforcements. The ticked program nearest a charged terminal lands
beside you in a green flash, loses its first turn getting its bearings,
and joins your party even when it is full. When the fight ends it goes
home to work with the experience it earned. Firing spends the terminal,
and the crew reloads it by carrying its bill over like a build — the
terminal's sheet shows how far along it is, and a recharge cannot be
called off, because nothing would re-file it.

**The Base staff table decides who does what.** One row per program, one
column per kind of job — Operate, Guard, Dig, Build. Space unchecks a
cell, `[A]` the whole column, and an unchecked job is one that program is
never handed; `<` and `>` reorder the table, which is who the scheduler
tries first. The scheduler now fills every job by priority in one pass
rather than cutting the list at the number of free hands, so a body that
can only do some jobs is no longer stranded while a job it could do goes
unworked, and a column header counts the jobs nobody could be found for.

**Auto-attack on a battle map runs your routines.** It used to only
swing; now each of your bodies runs the first routine that is ready and
affordable, and drinks a Power cell when Power is the only thing in the
way. `[U]` on your turn uses a consumable.

**Hurt staff wear a health bar on the base map**, green, then amber below
half, then the colour that means they are headed for the Repair Bay. A
job bar on the same tile takes precedence, and full-health staff wear
nothing.

## 0.13.244

**A program's manifest lists its other pages in the footer.** `[D]` opens
the dossier, which nothing on screen had mentioned, and `[R]` opens the
full memories page behind the MEMORIES box — before this, that page could
only be opened from the roster. Esc from either page comes back to the
sheet.

**The MOVES box shows a move again.** It has room for one row, and a
"+1 more" note had been taking that row, so a program with two moves
showed none. It now names the first move and puts the count in the
title: "MOVES +1".

**A mood that rounds to nothing reads `+0`, not `-0`**, on the manifest
and on the memories page.

## 0.13.243

**Towns and cities take up a square of the map sized by what they are.**
A town is 3×3; a city is 5×5, grows to 7×7 while it thrives and shrinks
to 3×3 when it starves. Every cell is the door and none lets you in, and
you can trade from anywhere beside it rather than one tile from its middle.

**Anything standing where a town grows is moved just outside it** — wild
programs, traps, nests, caravans, you, and your base's entrance. A Stack
entrance it swallows moves too and becomes a new maze, but never while
you are inside that Stack; it waits until you surface.

**Outposts can't be founded within 3 tiles of a town, and a big city's
patrols no longer stand on their own ground.** Nothing spawns inside a
town's square either.

## 0.13.242

**A long activity in the CREW pane is cut short with an ellipsis instead
of covering the program's Integrity.** The activity sits at the right end
of a crew row, so a long one — building or cutting something with a long
name — grew leftward over the INTEG figure. It now stops at twelve
characters and ends in `…` when anything was cut.

## 0.13.241

**Marking ground to dig out now asks for the tiles to floor it, and your
crew only cuts what it can floor.** Before, nothing ordered Blank Substrate
for a dig plan, so a crew could cut a hundred cells and lay no tiles at all
unless you remembered to order some yourself. Now a marked plan keeps its
own standing Blank Substrate order in your work order queue, sized to what
it will spend. It is filed at the bottom, and you can move it up. The crew
also waits to cut a wall until a tile is spare to floor it, and floors
cells already cut before it opens new ones.

## 0.13.240

**A program that couldn't find a way to somewhere to rest now tries again.**
A program in a bad enough mood walks off to unwind at an amenity. Before,
if the way there was blocked even once, it gave up until its mood recovered
on its own, which could leave a whole crew on strike long after the way was
clear. It now tries the walk again every so often, and you are told only
the first time it can't get there.

## 0.13.239

**Ground your crew digs out in the base now stays open for good.** Before,
a cut cell left without a tile turned back into rock after a while. That
could cut your programs off from their posts and from anywhere to rest,
and a crew that kept getting stranded soured into a strike nobody could
dig them out of. Your crew now cuts marked cells even when there is no
Blank Substrate in store. Laying the tile still needs one, and nothing can
be built on a cell until it is tiled.

## 0.13.238

**The depot has new art, drawn in its own colours.** Every depot tier now
shows an orange cabinet with a hazard stripe instead of the old sprite.
Map sprites are normally drawn white and tinted with their structure's
colour, which would have turned this art a murky green; a sprite file named
`<name>.colour.png` now keeps its own colours, and still darkens with the
map's shading and with damage. The naming rule is in
`assets/sprites/README.md`.

## 0.13.237

**Levelling up now opens a page showing what changed.** After the battle
results close — or on your next return to the map, when the level came from
outside a fight — a page reads back your stat gains, how you now stack up
against a typical program of the current sector (hit chance, damage per
swing, swings to win and its swings to down you), and the Perk Points and
Decompiler skill gained. Several levels at once show as one page. `P` goes
straight to Perks; `Esc` closes.

## 0.13.236

**A hostile's colour now reflects how hard it hits, not just how much it can
take.** The green-to-red tint compared a program's Integrity with yours and
all but ignored its attack, so one that hit twice as hard as you could read
Yellow beside one that could barely scratch you. It now weighs a whole
exchange — each side's damage against the other's Integrity — and counts the
programs fighting at your side. The XP a kill pays and the odds of a
decompile read the same measure; XP still measures against you alone, so a
companion never costs you any.

## 0.13.235

**A new round on the battle map is announced.** When the turn order comes
back round, `ROUND N` fades in over the top of the map, a short chime plays
and the log gets a `── round N ──` divider — before, the only sign was the
number changing in the corner of the turn strip. The banner never holds the
fight up: the next body acts underneath it.

**Hits, heals and interrupts on the battle map now show.** The red flash on
a body that is struck, the green `+` over one that is healed and the `!`
over one taking an opportunity swing were each wiped in the same frame they
appeared, so none of them had ever been visible in play. The effects layer
was told a battle-map fight was not a fight, and now asks whether one is
open.

## 0.13.234

**Every Depot now shows how full it is.** A bar along the top of the
Depot's tile fills as it takes stock — green while there is room, yellow
with a tenth or less left, red when it is full — the same three colours
the status bar's `[GRID]` figure uses.

## 0.13.233

**Stripping a downed program for materials now pays a varying amount.**
Each extraction rolls its unit count up to half again either side of what
it used to pay, so a typical kill through the starting tool pays 2 to 4
units instead of always 3 — the same on average. The extraction screen now
names the items a tool can draw out without quoting counts, and the
Teardown Rig rolls the same way. The Teardown perk and a species' own
specialty still add their flat bonus on top.

## 0.13.232

**The status bar's `[GRID]` figure now shows how close the base is to
running out of grid.** The figure is draw over supply. It is green with more
than 5 to spare, yellow at 5 or less (including exactly at capacity), and
red when the machines draw more than the base supplies — the state in which
some of them go dark. It used to be plain grey until the grid was already
short, and then amber, which read as a warning rather than a shortage.

## 0.13.231

**When a production chain or a research project is stuck because nothing
makes one of its ingredients, the message now names the machine to build.**
It used to say "Nothing is making Raw Trace within the Transcriber's reach —
it can only take what a neighbour has finished, or what a worker can fetch
off a Depot shelf", which reads as a placement puzzle when the real answer
is that the base has no Log Scraper. It now says "No Raw Trace — build a Log
Scraper to make it." When the machine does exist but stands out of reach
with no Depot to carry between them, the message names both machines and
both fixes: build one beside it, or build a Depot.

## 0.13.230

**You can found an outpost out on the surface with an Outpost Kit, post
programs to crew it, and watch it grow from raw materials to processed
and then complex ones.** Until now everything the base extracted came from
inside base space. An outpost is a foothold out in the zone: it grows while
it is crewed, stalls and then declines when it is not, and its tier sets what
it yields. The kit is unlocked by the new Outpost Founding research.

**A caravan route can now run to an outpost as well as a town.** It goes out
empty and hauls back up to a cartload of whatever the outpost has stocked. It
can be one-off or standing, and it is dispatched and cut from the same Relay
hub. You can also walk up to an outpost and carry its stock home yourself.

**Outposts can be raided when a GC Entropy Sweep hits, and a raided outpost
loses integrity and stock and can have a crew member downed.** A bigger crew
makes an outpost harder to hit, and a hostile town nearby makes it easier. An
outpost at zero integrity goes dark and sends its crew home until you repair
it. Zone 1 outposts are never raided, and the alert board says when an
outpost is stalling, declining, dark or raided.

## 0.13.229

**The green `+` over a program being mended at a Repair Bay now floats up
and fades out, and the next one starts from the patient.** Before, it
bounced up and down on the spot. Now a long repair reads as a stream of
pluses rising off the body, and two patients side by side float out of step.

## 0.13.228

**Press `N` to open an alert board listing what is blocking the base: stalled
machines, downed programs, sweeps and sieges, cut-off sites, and loads with
nowhere to go.** Before, each of these was a single line in the log that
scrolled away. Now each is kept on a board of up to 50 entries. A repeat
folds into one row counted `×N`, `x` or `d` dismisses the highlighted row,
and a badge on the status bar shows how many are unread. The board is saved
with the run.

## 0.13.227

**A Recharger Node that runs out of Power Cells now has one fetched from
any machine holding them, not only from a Depot.** Before, cells sitting in
a Power Conduit out of the Recharger's reach could never get to it once
every Depot was full: the Conduit's worker had nowhere to shelve them, and a
full Conduit makes nothing, so the grid stayed dark for good. Now a worker
walks to the Conduit and carries a cell straight across.

## 0.13.226

**Staff carrying goods to a Depot no longer get stuck at one they can't
stand next to when another Depot is free.** Before, a worker always picked
the nearest Depot, so one with its only open side blocked — often by an idle
program that couldn't move either — left the machine reading "cut off"
while a second Depot stood open nearby. Now the worker goes to the nearest
Depot it can actually walk to. A base whose only Depot is blocked still
reports the stall.

## 0.13.225

**The icon designer's palette now has a transparent swatch, first in the
row and drawn as a checker.** Before, only Backspace could erase a cell, and
nothing on screen said so; now you can pick "no colour" like any other and
paint holes with Space, or click it in the sprite editor. The editor still
opens on the first real colour, and saved icons are unchanged.

## 0.13.224

**You can now build a Wall: five Core Fragments, no research needed.** You
can't walk through one, and during a siege nothing can see past it, so a wall
is how you shape your base against raiders. Besiegers can still break a
wall down, and once it breaks it stops blocking sight. GC Entropy Sweeps
never target a wall, so a row of cheap walls can't soak up damage meant
for your machines. A siege that resolves while you are away still damages
walls, the way the raiders would have broken through them.

## 0.13.223

**From sector 2 on, the sector's wild programs besiege your base — they walk
in through the door, steal what they can carry, wreck what they cannot, and
leave when half of them are down.** Until now the only threat to the base
was the GC Entropy Sweep, which damages structures and never comes inside.
A siege builds on its own clock, roughly once an hour of play in sector 2
and sooner the deeper you are, and the log warns you when one is gathering
at the perimeter — about twelve minutes out in sector 2, and never less than
eight however deep you go.

**If you are home, you fight it on a battle map drawn from your base
itself.** The rooms and corridors you dug are the board, your machines are
obstacles the raiders can smash, and your staff defend where they stand
under their own control. A raider killed while carrying loot drops it back,
so the fight is about catching them before the door. It is always a battle
map, even with battle maps turned off. A siege in progress is kept in your
save.

**If you are away, it resolves without you**, set against your staff, your
defences and your turrets. A Turret is a new structure that fires on the
nearest besieger in range every round, and also soaks damage from a sweep.
The off-screen numbers are unmeasured: a well-staffed base can currently
beat a siege it never saw at no cost.

## 0.13.222

**A GC Entropy Sweep is a rare event you can hear coming now, instead of
something that happened every forty-odd seconds whether you noticed or
not.** A sweep used to be a 1.2% roll on every cycle, which meant one landed
about every 42 seconds of play — too often for any single one to matter, and
spread so evenly that no stretch of a run could feel safe or feel
threatened. Pressure builds toward one instead: in sector 2 a sweep comes
every fifteen to twenty-five minutes, and sooner the deeper you are.

**The base tells you one is forming, about four minutes out.** Sweep
telemetry thickens around the anchor, the line goes in the log, and the
alert stays up in the info column until the sweep arrives — long enough to
post staff at the machines you care about, patch what is already damaged, or
walk home from a shallow dive. That warning window shrinks with depth along
with the interval.

**Benching your crew no longer makes you un-raidable.** A base under the
defender floor was previously skipping the roll outright, so a base with
nobody on shift was never swept at all. The sweep now waits instead: the
pressure it built is still owed, and it arrives on the first cycle the base
can answer for itself.

**Raiders from a settlement you have wronged come far less often.** Their
rate was set at half the old ambient sweep's, and with sweeps now twenty
minutes apart it had quietly become fourteen times more frequent than the
event it was meant to be rarer than. It is half the sweep rate again.

## 0.13.221

**The pen a program under study stands in is drawn with four small red
squares now, one in each corner, instead of four red brackets.** The
brackets were right-angle outlines opening toward the middle of the tile,
and at the tighter zoom levels they read as apparatus around the body
rather than as a mark on the cell. The squares sit in exactly the same
four places, carry the same amount of red, and the body still rattles
inside them while a project is spending it.

## 0.13.220

**The key that opens your downed programs is named on the control bar now.**
`D` opens the store from the map and from the pack, and the bar along the
bottom of the log named neither — the only place it was written down was the
manual. It sits with the other screens, beside `b base` and `i pack`.

**One key fell off the end of the bar to pay for it.** The bar is one row
with no wrap, so it draws what fits and drops the rest: `x examine` is now
past the cut at 1280x720 and `e drain` at 1920x1080. Both are still in the
manual under `?`, which is where every key this bar cannot hold lives.

## 0.13.219

**You can now relocate yourself, or a body standing next to you, across a
battle map.** Teleport is a routine the research tree teaches in sector 2,
and it is the first one that aims twice: pick a body at arm's length — your
own is the common case — then pick a cell to send it to. How far it reaches
is half your level in cells, floored at one and with no ceiling, so it is a
short hop when you learn it and spans a board by the deep sectors.

**The destination has to be somewhere you can see, and somewhere the body
actually fits.** Both cursors outline the cells they will accept, drawn from
the same two questions the routine asks before it spends anything, so a cell
you are shown is never one that then refuses you. A squad needs its whole
block clear. Nothing lands on a body that is already standing there.

**It is an escape you pay for, not a free disengage.** Invoking beside a
hostile provokes a reaction like any other routine, and a reaction that cuts
it off keeps the Power and the cooldown — you are still standing where you
were. Throwing an adjacent hostile back is the other half of the routine, and
doing that breaks your own cloak where relocating yourself does not.

**Only you can run it.** A companion or a wild program holding it is refused
with a reason on the row rather than silently doing nothing, which is what a
mod dropping it into a species kit will see.

## 0.13.218

**Every program in the Grid now has five attributes you can read, and so do
you.** A program used to be its combat numbers and nothing else, which meant
two Scrappers caught in different places were the same program with different
rolls; there was no answer to "who is this one". Open a manifest and press D
for a dossier: Persistence, Entropy, Bandwidth, Footprint and Parity, each
with the old-school word it stands in for in parentheses after it, over a
build revision, a checksum and one line of where this thing came from.

**None of the five does anything yet, and the manual says so in as many
words.** They are there to be read. A number that promised an effect nothing
implements is a claim you would test and find false, so no gloss, no page and
no help line claims one — when a mechanic arrives it will be designed around
the number already on the sheet.

**A program's five are settled once, where it was found, and never move
again.** Two of one species caught on different tiles are different programs;
the same program reads the same after a save, a reload, a taming, a posting or
a breach. A fused program is a new program and is settled afresh, inheriting
neither parent's sheet. Yours come from the class you picked at creation, a
program's from its species — a Sentinel holds together where a Glitch does
not, a Sprite barely occupies the heap.

**Old saves need no migration and nothing stops loading.** A run in progress
gets its attributes the next time it loads, worked out from the same places a
fresh spawn would have used, so a program you have owned for hours reads as
what it always was rather than as something newly invented.

**Attributes are moddable like everything else.** `assets/attributes/` is five
`.ron` files; a sixth is a file drop, the directory can be deleted to get the
pre-attribute game back, and a species or class file may author its own base
for any of them.

## 0.13.217

**You can leave a honeypot on the ground and come back to a program caught in
it.** Everything you owned used to have to be beaten first, which meant a
fight you could lose for a roster slot you were only speculating on. Research
Deception, build a Decoy Bench and it compiles Honeypots out of ICE Breakers;
place one from your pack with P and a direction, and over the next few minutes
it catches a program of the kind that tile would have spawned and holds it
until you walk into it. What it catches is deliberately worse than what you
would have beaten — never a boss, never better than Optimized however deep you
are, in poorer condition than a fight would have left it, and never carrying
the routine that program was running — so it buys safety with time rather than
replacing the fight. They block you like anything else standing on a tile,
they survive a breach, and D with a direction breaks one down where it stands
and hands nothing back.

**D and a direction works out on the grid now, not only inside your base.** It
used to refuse outright anywhere else, for a reason that was true until this
release: every structure stands in base space, so out on the surface the four
directions pointed at nothing you owned. A honeypot is the first thing you own
that stands on the open grid, so the key opens in both places and the space
you are in decides what it means — your machines inside, your honeypots
outside.

## 0.13.216

Tooling only — nothing about a played game changes.

### The Sprite Forge opens from the map

The dev sprite editor's only door was the main menu, which is unreachable
once a run has started — so drawing a sprite and seeing it on the map meant
quitting to the menu, drawing, starting a new run, and walking back to
whatever the art was for. The dev keypad grows a row for it, and the keypad's
own key is bound above the hand-off to the Stack handler, so the forge now
opens on the open grid, in base space and down a Stack frame alike. Esc
leaves by the door it came through — the keypad for the new row, the main
menu for the old one — and the art is already live when you get back, since a
save reloads the sprite in the same frame it lands. The row is drawn even
with `FERAL_DEV_SPRITES` unset, per the keypad's rule that it hides none of
its rows, and refuses with a sentence rather than doing nothing, which is
what an unbound key looks like.

## 0.13.215

**Your downed programs open straight from the map, with D.** The store was
two screens deep — the pack, then D from inside it — for something that fills
up after most fights and is where a beaten program is actually spent. The
same key now opens it from the map, from your base and from down the Stack,
and Esc puts you back wherever you pressed it. It is still D inside the pack
too; one screen, two doors, one key.

**And the corner of the map says how many you are holding.** The box over the
map's top-left corner already read out what your base is researching and what
it is holding; the store is a third line under those — `held 3/10`. It costs
you nothing until the first body goes into it, and the figure turns amber at
ten, which is the point it starts turning away everything else you beat. A
full store was previously invisible: it refused the next program, said so
once in the log, and nothing on screen carried the fact afterwards.

## 0.13.214

Tooling only — nothing about a played game changes.

### The suite presses keys nobody chose

Every long test loop in the suite ticks inside one screen; nothing crossed
between them, so an arm reached only by an odd order of keypresses was
unreachable from all 6,242 tests. `soak::walk` drives a real `App` built from
each `dev-saves/` template through a pseudo-random stream of every key a
frontend can physically send, and asserts only that nothing panics. The
alphabet is uniform over the whole printable keyboard rather than weighted
towards keys the game binds, because an unlisted key is the one most likely
to reach an unguarded index, and the walk is deliberately ignorant of which
keys each mode reads — asking would be a second copy of `App::handle_key`'s
dispatch. `key_sequence` is split from the walk so that a seed replays a
failure on its own and a shorter walk is a prefix of a longer one.

It found no panic: 250,000 keypresses across the ten templates, and 10,000
in the suite itself at 1.3 seconds.

What the walk is *not* doing is on the record with it. A purely uniform walk
drowns in menus — returning to the map needs Esc at one key in 111, and a
nested popup needs several in a row — so ten templates spent 200 keys each
and advanced the world by 1 to 5 ticks between them, never reaching the
mid-run state a template exists for. `ESCAPE_AFTER` makes one stuck step in
twelve an Esc, which took them to 252 ticks across eight closing modes. Even
so, at 25,000 keys per template only 0.24% of presses advance the world, and
twenty-five times the keys bought 2.4 times the ticks: this is a fuzzer for
screen dispatch, not for a played game, and the per-template figures are
reported rather than asserted on because which template banks how many ticks
moves with any content change.

## 0.13.213

**Most of the research tree is hidden until your base finds it.** Twenty of
the twenty-seven nodes — everything past the handful that gets a base running
— no longer sit on the menu from turn one waiting to be afforded. They are off
the list and off the flow chart entirely, so what you are looking at is what
you could actually take, and the tree grows as the run does instead of being
a priced-out shopping list you read once on the first evening.

**A Research Station with nothing to work on now studies instead of standing
idle.** Its output used to land nowhere whenever no project was selected.
That output is now banked toward study attempts, and an attempt made while a
tamed program is pinned in the Station's pen uncovers a node — announced like
any other milestone, and researchable the moment it arrives, since a study
only ever turns up something whose prerequisites you already hold and whose
zone you have already reached. A study that finds nothing says so.

**The three zone-1 benches now cost a program.** Reactive Armor, Weapon
Fabrication and Routine Fabrication join every node gated at zone 2 and above
in requiring a subject pinned for study, so the chain that makes gear and
Routine Disks is bought with a tamed program rather than with time alone. The
five that get a base running from turn one — Automation, Power Grid, Isometric
Commerce, Teardown and Fortification — still ask for nothing but Research Data.

Saves written before this loads unchanged, with nothing discovered and nothing
banked: the hidden half of that run's tree hides itself and is studied back
out.

## 0.13.212

**A program pinned in a Research Station now jitters while its project is
actually running.** A settled subject wore four red brackets and then sat
perfectly still, which read the same whether the base was working on it or
merely holding it. It rattles in place now — the body alone, inside brackets
that stay put — so the pen says at a glance that something is being done to
the program standing in it.

**It goes still the moment the work does.** Only the one program the running
project is actually spending jitters, so a project that needs no subject, a
project parked waiting on a material it cannot pay for, and a second Station's
subject all leave their programs standing quietly.

## 0.13.211

**A program pinned for study is drawn again, and keeps its own glyph.** It had
been disappearing from the map the moment you selected it — the whole walk to
the Research Station and once standing in the pen — so the four red brackets
that mark a subject sat on bare floor and read as though they had replaced the
program. They are a mark on top of the glyph, not a substitute for it.

**And those brackets now appear only once the subject has settled into the
pen**, rather than the instant you pick one. A program on its way over is
simply one of your programs walking somewhere; it is under study when it
arrives, which is also the moment its project can proceed.

## 0.13.210

**Your programs stop loitering inside the Research Station.** An idle program
could wander into the Station's pen and sit there, and pinning a subject then
refused with "Something is already standing in the pen" while the Station's own
examine line still read Idle, nobody assigned — two true sentences that could
not be reconciled from the outside. A program may now walk across a building's
own floor but not stop on it, so the pen stays clear for the subject. A program
already parked on one steps off by itself, so a base that had got into this
state comes right without anything being rebuilt.

## 0.13.209

**Research now spends a program.** Every node from sector 2 up refuses to
start until you pin one of your tamed programs in the Research Station's pen,
and finishing the project spends it — the program comes back as a downed
record in your store, where extraction can take it apart. Research used to be
free base labour: one program posted on a node paid for the whole tree given
enough wall-clock, which made it a timer rather than a reason to go out and
fight for another program.

**The Research Node is now a Research Station, two cells to a side.** The
top-left cell still carries the glyph and still blocks the way; the other
three are the lab's own floor, and the corner diagonally opposite the glyph
is the pen the subject stands in. A Node already standing in an old save
keeps its single cell and is never refused after the fact — though if its
neighbours are built up, it has a pen nothing can reach, and the only thing
that says so is the refusal you get when you try to pin.

**Fusing two programs is something you research now.** Program Refactoring
unlocks it, and until then the roster's fuse option is hidden rather than
refusing. Fusion used to be available from the first minute of a run.

## 0.13.208

**Your programs no longer stand on top of each other.** Two bodies cannot
share a cell in the base now: a program walking anywhere routes around the
ones already standing there, and a crowd that has already piled up thins
itself out one step at a time. A base with a large roster used to draw a
dozen glyphs for a hundred programs, because the map has room for one glyph
to a cell and every walk stopped at the first tile that would do — which,
approached from the same side, was the same tile for everyone.

**A Repair Bay mends whoever can stand at it, and no more.** That is the
price of the rule above: seventy-one patients lying on one cell were all
touching the Bay, and once they have to spread out only four cells touch it.
A base with more patients than that builds more Bays, and a patient with
nowhere to stand goes back to milling with everyone else rather than holding
a queue — it stays a patient while it waits. A base with no Bay at all is
unchanged: a program benched there still lies where it fell.

**Deploying onto a cell a program is standing in is refused**, instead of
raising the building on top of it. The program you spend on the build is
exempt, since it is leaving anyway.

## 0.13.207

**Running out of roster slots no longer stops you capturing.** Decompiling,
adopting an orphan, buying a program and accepting a town's gift all go
through past your slots. What it costs instead is the base: once your base
is established, each program past your slots, newest first, keeps the
memory of having nowhere of its own to run, and left that way it ends up
lashing out at its colleagues, whose grudges then spread through the base.
A Data Cache or a level of Process Pool gives them room, and the memory
fades. There is still a ceiling, far above anything a base can hold
comfortably.

**The roster row on the attention list now reads "2 unslotted (5/3)"**, and
appears once you are past your slots rather than when you reach them.

**Refunding Process Pool is no longer refused** when it would leave more
programs than slots; the programs left over go unslotted.

## 0.13.206

**A base whose Recharger Nodes have all run dry now lights itself again.**
Before, with no Power Cell on any shelf, nobody was sent to make one: no
work order names Power Cells, so a Power Conduit could stand idle while the
grid sat at the Home's four for good. Now a program goes to a lit Conduit and
makes cells, its worker carries them to a Depot, and the Rechargers are fed
from there.

**When the grid is short, a Power Conduit is the last machine to go dark,
and a Mining Node the one before it.** Before, which machines were cut
depended only on where they stood, so a Compiler in the corner of a base
could take the Home's supply and leave the Conduit dark. The order is worked
out from what each machine makes, so a modded fuel maker ranks the same way
without being told to.

**Your crew holds off cutting a marked cell until the base has a Blank
Substrate to floor it with.** Before, a crew opened every marked cell and
floored only as many as it had Substrate for; the rest was bare ground that
knit back into rock, and every swing that opened it was owed again. Now each
cut claims its floor tile up front, and the crew says once when it is holding
off. Your own swings are not held.

## 0.13.205

**In a fight, you can emulate a species whose image you have learned, and
fight with its kit for ten rounds.** Emulate is a routine, unlocked by
research. Choosing it opens a picker of your learned images, each showing
the attack and mitigation you would fight with. While it holds, you swing
with that species' attacks, reach and affinities and run its routines.
You keep your own Integrity, gear, bought stat points and Decompile.
Changing back costs the turn and no Power. Only the player can emulate:
a companion given the Emulate disk is refused.

**A new extraction tool, the Image Extractor, teaches you a downed program's
image instead of drawing out items.** It unlocks alongside the Routine
Reader. An image you already hold is refused before the program is spent.
Apex (boss) species cannot be learned at all, because in the arena their
image outclassed every build it was tested against. A rolled boss of an
ordinary species still teaches its ordinary image.

**The Emulation Fidelity perk makes every emulation hit harder.** Each
level raises the emulated attack and mitigation. The figures in the image
picker already include it.

**The Emulate disk is not sold anywhere.** Installing a disk doesn't check
research, so a disk on a shelf would have skipped the research node. The
creation shelf, traders, settlements and the Stack market all leave it out.

**A new help page, Emulation, is linked from Extraction and Controls.** On
a battle map, Change Back is `V`; in a group fight it is a row on the
action list.

## 0.13.204

**Nothing changes in play.** This release prepares the code for player
emulation (todo #100), in which the player fights with a learned species'
own attacks, reach and affinities for a few rounds. The four places that
each worked out what a body fights with (its swing, its damage band, its
reach and its routine affinity) now ask one question, so emulation can
be added in one place.

## 0.13.203

**An opportunity attack on a battle map now shows a `!` over the body that
took it and plays a sound of its own.** Stepping out of a hostile's reach,
or running a routine beside one, provokes a free swing, but that swing used
to look and sound exactly like any other blow, so you couldn't tell that an
interrupt had happened. The yellow `!` pops over whoever reacted, and a
short double blip plays alongside the ordinary hit or miss.

**Compiling the most you can afford now tells you when Power is what's
short.** If the compile screen had nothing affordable, it always said "Not
enough resources", even with a full pack and an empty Power reserve. It now
gives the same answer compiling by hand gives, and names Power when that's
the problem.

**The base is no longer heard from out in the field.** Your crew cutting
rock, or two programs brawling at home, could be heard anywhere in the
world. Those sounds now play only while you're in the base, the same place
their flashes are drawn.

**The compiling progress box is now a small window instead of one that
covers most of the screen.** It holds two lines and a bar, but it used to
be as wide as the largest popups in the game.

## 0.13.202

**Five wild programs of the same kind now close ranks and fight you as one
body twice their reach, taking two swings a turn and wearing a `^` to say
what it is.** Meeting five of a kind on a battle map used to be five
separate turns against five separate health bars, which is slow to play and
easy to pick apart one body at a time. They now fold into a single squad
that fills a two-by-two block with one pooled Integrity, one place in the
turn order and two actions in it — and it weakens as you wear it down, so
the last of a squad swings for a fraction of what the first of it did. A
capture pulls one member out and leaves the rest standing, so a squad is
worth five attempts rather than one; beating one pays all five kills. Take
the fight somewhere else and the survivors walk away as individuals again.

## 0.13.201

**A boulder standing between you and whoever is shooting at you now makes
you harder to hit, and walking around it takes that protection away.** On a
battle map, a body with cover on the attacker's side of it dodges half again
as well — but only against shots from that side, so flanking is simply
stepping somewhere the rock no longer helps. Cover does nothing at arm's
length, nothing against a blast, and nothing where the shot could not be
taken at all. The hostiles read the same rule you do: a body that fights at
range will walk to a sheltered cell it can still fire from, while one that
fights up close will not stall behind a rock instead of closing. A body
sheltered from whoever is acting wears a mark in the corner of its tile, and
the cells that would shelter *you* are washed on the movement overlay before
you step.

## 0.13.200

**Walking away from something you are standing next to now costs you a free
hit, and so does running a routine under its nose.** Every body in a battle
map fight gets one of these a round, refunded when its own turn comes round,
so backing out of a melee is a decision rather than a free move. The cells
that will cost you are marked on the movement overlay before you step, and
each routine row says how many bodies it would provoke; a capture provokes
nobody. A routine cut off this way is spent — the Power and the cooldown are
gone and nothing lands. The free swing itself can never fumble, so one bad
roll cannot cascade into an exchange nobody can stop.

## 0.13.199

**Your dig crew can now finish a laid floor: pick a brush with [F] while
marking out a dig, and they paint the floor a colour and carve a pattern
into it.** Base floor was one flat grey wherever you laid it, so a room
you had built up looked exactly like the corridor you cut to reach it.
Each finished tile costs three Blank Substrate, a strip brush takes one
back off, and two of the three shipped finishes are comfortable enough
that a program standing on one remembers it fondly. Drop a file in
`assets/floors/` to add your own.

## 0.13.198

**Press R on your turn in any fight, on either battle screen, to play the
rest of it out at once and go straight to the results.** Your party fights
the way All attack ([A]) already makes it fight: plain attacks, no
routines, so skipping a fight costs fighting it worse than you would by
hand. A fight that cannot be won or lost within 200 rounds hands control
back to you with "Couldn't settle it — finish by hand."

## 0.13.197

**Sound no longer cuts out partway through a tactical battle, and each
blow on a battle map now sounds the moment it lands.** A tactical fight
used to be heard through the pacing that scrolls a normal battle's
narration, which lost its place once the message log reached its
100-line limit, so a long fight went silent until the next one began.
Battle-map blows now have a sound queue of their own; normal battles
sound exactly as before.

## 0.13.196

**Routines are now researched on their own screen, "Routine research" in
the base menu, one rung of a family at a time, and a family only appears
there once you have recovered one of its routines from a downed
program.** Nine base research nodes used to hand routines out wholesale;
they are gone, and recovering a routine no longer teaches it outright —
it discovers the family, which you then research. The screen opens once
Routine Fabrication is researched, and a routine you already know counts
as researched, so an existing save keeps everything it had.

**A program you don't own no longer shows you the names of routines you
have never seen — its sheet reads "??? — a routine you haven't seen" —
and holding Alt on the map marks the wild programs carrying one with a
`?`.** The extraction preview now counts the unfamiliar routines a
program would yield rather than naming them, and a tool refuses a program
with "nothing unfamiliar to recover" when there is nothing new to find.

**Routine research is priced by how far the routine reaches, its version
and the sector it unlocks in**, so an early single-target routine costs
about 15 and a sector-3 routine that hits everyone about 135 — close to
what the old nodes charged. The Patch family's later rungs now wait for
sector 2 alongside Hot Patch.

## 0.13.195

**Every program you own now goes by a handle of its own, like `0xed7631`,
instead of its species name, so two Wintermutes on the roster are no
longer the same word twice.** Wild programs and summons keep their
species name, and a name you give a program still wins over its handle.
The handle is worked out from the program itself rather than stored, so a
save from before this release shows handles the moment it loads. Logs and
popups print the handle with the tier, species and sector around it. The
battle roster moves the tier to a tag after the name so the handle is
never cut off, and the CREW pane shows the handle and sector alone.
Rosters now sort by species, then by when each program joined.

**Memory files can now say how much a repeated event adds each time, and
how much of a memory weighs on mood rather than on opinion.** The two new
fields, `stack_decay` and `mood`, default to what every shipped memory
already did, so no number in the game has changed. A memory file with
either field out of range is skipped with a warning, as any malformed file
is. `docs/base-staff-interactions.md` describes every way base staff
behave, in plain English, for review.

## 0.13.194

**Researching Model Inspection teaches eleven routines that attack a
hostile's judgement on the battle map: pin its choices to the obvious one,
make them erratic, read its next move off the turn strip, turn it against
its own pack, or fill the ground with decoys it chases instead of you.**
A fight on a battle map has always been decided by a scored policy that
picks an action, then a cell to act from, and nothing in the game reached
that machinery — every routine spent its effort on Integrity, Power or a
status. These do the opposite: Cold Sample takes the randomness out of a
hostile's choice, Inference Probe publishes what it has already decided,
and the two together make the next turn a thing you can read rather than
guess. Prompt Injection flips which side it believes it is on for a turn,
and whatever it kills pays out as any kill does. Hallucination seeds fakes
only that side can see, and it walks to them and swings through them until
they are gone. Heat Injection and Prompt Injection catch your own
companions too, and a caught companion plays itself until it wears off.
Six more routines and two modules, Adversarial Patch and Attention Head,
come from the same node. The routines are battle-map only, and every file
says so.

## 0.13.193

**On the Work Orders screen, `<` and `>` move the highlighted order up and
down the queue, and the queue is worked from the top down.** Before, the
only say over what the base worked first was the High/Normal/Low choice
made when an order was filed, and changing your mind meant cancelling and
refiling. That choice and its `[P]` key are gone: a new order joins the
bottom, a research project's material bill still files at the top, and an
order that cannot be worked yet hands its programs on to the next one down.
Saves with orders filed under the old choice load unchanged.

## 0.13.192

**The box in the map's top-left corner now shows the research project the
base is working, above BASE STOCK — its data earned against what it needs,
or the material it is stuck waiting for, or "none" when a Research Node
stands with nothing selected.** Which project was running, and whether it
had stalled, used to be visible only by opening the research screen from
the base menu. A project that has all its data but cannot pay its material
bill names that material instead of a figure that has stopped moving.

## 0.13.191

**Researching Memory Mapping unlocks the Index Terminal: stand beside one
and press c to take from or put into every Depot in the base, wherever it
stands.** The transfer window used to reach only the Depots touching you,
so a base with its storage spread out meant a walk to each shelf. Machine
shelves and Quarantine Racks still have to be walked to, and each Depot's
own filter still decides what it will take.

## 0.13.190

**When a research project finishes, a "Research Complete" notice names it,
describes it and lists what it unlocks — and every notice now opens in a
panel three quarters the size of the window, with the map still in view
around it.** A finished project used to announce itself only as a line in
the base log, easy to scroll past while the party was somewhere else. And
notices took over the whole window. Now the panel is the same size for
every notice, and a long unlock list or payout wraps inside it instead of
running off the edge.

## 0.13.189

**When a fight on a battle map ends, a "Fight Over" popup lists the outcome,
the salvage and the XP over the board the fight ended on, and any key
returns to the map.** A tactical fight used to finish by switching to the
full-screen battle page the other combat model uses, so the board vanished
the moment the last blow landed. Now the board stays where the fight left
it, with nobody left to act and the camera held still, and the results show
at once instead of scrolling in a line at a time.

## 0.13.188

**What the base is holding is now a list down the top-left corner of the map,
with each item's full name and amount.** It used to be a single row of
two-letter tags across the status bar, like `[CG] 12`, which you had to learn
before you could read it. The list uses small type, cuts long names short with
`…`, and counts anything past half the map's height as `+N more`. It shows on
the surface and in base space. In the Stack it is hidden, because the frame
map sits in that corner, and it is hidden on a battle map too. An open menu
now covers it, where the old status-bar row stayed visible.

## 0.13.187

**On a battle map, a body that takes a hit flashes red and throws off sparks,
and a body that is healed gets a green `+` that bounces over its head.** A
landed blow used to show only as a number going down in the log and on the
turn strip, so in a busy fight it was hard to see who had just been struck or
patched up. A hit now plays the same red flash and debris a GC Entropy Sweep
plays on a structure, on the tile of the body that was hit, and a heal shows a
`+` that bounces twice and fades. A miss, or a heal on a body already at full
Integrity, shows nothing.

## 0.13.186

**When you aim an area routine on a battle map, a yellow outline shows every
cell its centre can land on.** Before, you moved the aim cursor blind and only
found out a cell was out of range or out of sight when the routine was
refused. The outline is worked out from the same range and line-of-sight rules
that refuse a bad aim, so it cannot promise a cell the routine will reject.
While it is up, it takes the place of the blue movement outline.

## 0.13.185

**On a battle map, a program that can already hit its target stays where it
is.** Enemies, and your own party on auto-attack, used to take a step almost
every turn even when they were already in range and could see their target,
so a fight read as everyone shuffling about for no reason. A body now moves
only when it has to: its target is out of reach, or something is blocking its
line of sight.

## 0.13.184

**Research nodes and routines now say in plain words what they do.** The
research menu described its nodes in the setting's jargon — Capacitance was
"Bank a whole reserve in one cell", Address Translation "Write to the
substrate's own page tables" — and several routines read as flavour rather
than an effect, like Clock Skew's "the nearest hostile pays the drift". Every
research node and 25 routines were rewritten to say what you get: what a piece
of gear is for, when a passive fires, how long a leak or a stall lasts.

## 0.13.183

**Your Home no longer draws as a bare `H`: it wears the same portal art as
the base's doorway out on the zone map.** The Home is the base's way in and
out, and the game already calls the anchor outside "the home portal", but
inside the base it showed as a plain letter that looked like nothing else you
had seen. It now uses the anchor's `#` and its sprite, so the two sides of the
same doorway look alike. In the icon designer that art is now one row shared
by both, so editing it changes both.

## 0.13.182

**On a battle map you can tell which enemy is the silver or gold one.** A rare
program wears a coloured bar along the top of its tile on the surface map, but
the moment a fight went tactical that bar vanished, so a silver or gold spawn
looked exactly like the ordinary ones beside it. The battle board now draws
the same bar, and the difficulty earmark in the tile's corner drops below it
the way it already does on the surface map.

## 0.13.181

**A program mending beside a Repair Bay wears its green `+` above its head,
not over its face.** The mark was drawn at the same height as the program's
own letter, so the two painted on top of each other: what you saw was a bare
green `+` standing next to the Bay with nothing recognisable under it, which
read as a mark on the building. The `+` still bobs, but it now rests in the
top of the tile, clear of the program it belongs to.

## 0.13.180

**Cutting rock in your base makes a sound now, and a dig crew cutting makes
it too.** Mining was the one thing you could do down there that the game
never acknowledged: a swing into the entropy played the footstep cue, because
a bump into a wall reaches the world as a step like any other and nothing
downstream could tell the two apart. Swinging now plays a short, soft chip
instead, and the footstep is dropped for that press rather than layered under
it.

What the ear counts is a **tick of cutting**, not a swing that lands damage.
That distinction is the whole of why a crew is audible at all: a crew spends
twelve ticks per swing where you spend one, so a cue on the damage alone left
your programs chipping once every six seconds while the bar on the cell they
were working moved the whole time. Holding a direction into a wall drives the
world at about eleven ticks a second and sounds like it; a crew working at the
world's own pace sounds twice a second. The difference between the two is the
clock, not a choice about the sound.

A crew laying floor over a cell it already cut stays silent — that is the
other half of the same job, and it is not mining.

## 0.13.179

**A program's sheet no longer carries the "zone 1 — you're in 2" line under
its name.** The line was there to warn you that a companion had fallen behind
the sector you were standing in, but the number it led with was already the
digit on the program's own name — "Drone 1" — so most of the row restated what
a glance up had just told you, and what was left was a subtraction it made you
do yourself. It was rewritten first to name what would close the gap, which
fixed the repetition without making the row worth the space, and then removed.

Nothing about falling behind has changed: a program's tier is still on its
name, and a Recompile Kernel still brings it current.

## 0.13.178

**A machine, a build site and a wall being cut now show how far along the
work on them is.** The base could tell you a machine was running and that
somebody was posted to it, but never how close it was to finishing — so a
cycle three ticks from paying out and one that had just started looked
identical, and the only way to tell was to stand there and wait. Every cell
the crew is working now carries a small bar along its bottom edge: a
machine's production cycle filling and turning over, a request being raised,
a marked wall coming down.

The bar wears the colour that cell is already using, so it says how far
without saying anything new. A stalled machine's bar freezes in the same
yellow its outline is already showing, which reads as the cycle being stuck
rather than as a second thing to work out. A post with nobody on it has no
bar at all, and neither does a guard's — nothing about standing guard
advances.

## 0.13.177

**On a battle map a routine can no longer be thrown through a wall.** An
attack has always needed a clear line to what it is aimed at, but a routine
only checked the distance — and since every area routine is thrown up to six
squares, that meant any blast in the game landed in full through solid cover,
yours and theirs alike. A blast is now refused outright when you cannot see
the square you are throwing it at, and nothing is spent: no Power, no
cooldown, and the turn is still yours. What it covers once it lands is
measured from where it lands, so it no longer reaches around a corner either
— though anything standing *in* the cover is caught by it rather than
sheltered.

A wedge or a line is unaffected. Those are aimed as a direction rather than at
a square, and they already stopped at the first thing they could not see
through, so aiming one past a wall simply makes it shorter.

## 0.13.176

**You can hand a battle map over and watch it play out: press A and everyone
on your side closes and attacks on their own.** A fight you have already won
on paper still cost a keypress a body a round, with no way to say "just
finish it" — so the easy fights were the tiring ones. Your side now moves at
the pace the wild side moves at and runs no routines at all, only basic
attempts, so nothing is spent that you were saving. Any key at all takes
control back mid-fight, and it switches itself off as soon as the fight ends
— a hands-off fight is one you ask for each time, and a fight that opens
while you are not looking is never resolved for you.

## 0.13.175

**The view now sits still on the body that just swung for a quarter of a
second after the blow finishes, instead of a twentieth.** The wait before the
next body moves was the same wait a body takes between arriving somewhere and
striking — long enough to cover the blow and the slide to whoever is next,
with almost nothing left over, so the view started travelling the instant the
flash cleared. That hand-over is now its own length and a longer one; the
pause between arriving and striking is unchanged, and so is the speed a body
walks at.

## 0.13.174

**In a tactical fight the view now stays on whoever is swinging until the
blow has landed, then slides to the next body.** It used to jump the moment
an attack resolved, because the turn is handed on inside the same step that
resolves it — so the streak, the flash and the damage all played out on a
part of the board you were no longer looking at. The view now waits out the
blow before it moves, and moves by panning rather than cutting.

**The squares you can still step to are outlined.** They were already
tinted, faintly enough that you had to know where to look to see it; the
tint stays, because it has to leave the ground underneath readable, and the
edge of the reachable area is now drawn as a line you can find at a glance.
Squares you cannot enter — the one an enemy is standing on, a blocked
one — show as holes in it.

**Walking into an enemy attacks it with your weapon.** Pressing a direction
at something in the way did nothing at all before, so the last step of a
charge you had spent the whole turn making had to be finished by opening the
attack menu and aiming back at the square you were already facing. The bump
is an ordinary attack in every respect, which includes ending your turn.
Walking into one of your own is still refused — hitting your own side stays
something you have to aim at deliberately.

## 0.13.173

**Two new routines fork a temporary program that fights beside you for the
length of one battle.** Fork Program fields one body; Fork Cluster fields two
or three, each a tier below what the first would have managed. Both work in
a group fight and on a battle map, and both are priced steeply in Power with
a cooldown behind them — a whole extra combatant for the rest of a fight is
among the strongest things a routine can buy.

A forked program is not a companion. It draws its species from the whole
catalogue, takes its own stat block and moves with it, and fights on your
side without being commanded — but it never joins your roster, takes no
gear, earns no experience, costs you no roster slot, and is gone when the
battle ends however that battle ended. Its kills still pay you.

**A new repeatable perk, Scheduler, is what makes forking worth investing
in.** Unscheduled, every fork comes out Ordinary — reliably below what you
could field yourself. Each rank widens the tier a fork may roll and raises
its ceiling by one, topping out at Prismatic after four; Fork Cluster stays a
rung behind Fork Program at every rank, so the trade between numbers and
quality appears the moment you buy into it and not before.

Modders get a new `Summon` ability effect — see `assets/abilities/README.md`.

## 0.13.172

**Some weapons can now be swung from across the battle map, and every blow
is drawn travelling to what it hits.** On a battle map a swing has always
meant standing next to somebody, whatever the weapon and whatever the program
holding it. Seven weapons reach further now — the Arc Lance, Scatter Lance,
Interrupt Coil and Monofilament Whip two cells, the Plasma Router, Siege
Compiler and Broadcast Storm three — and a weapon's own page states the range
it swings from, beside the row saying what a wide swing lands on.

A wild program with a ranged move reaches two cells as well, and will now
hold that distance instead of walking into arm's length first. Cover stops a
swing at range exactly as it stops an aimed routine, so a body behind a block
is out of reach until one of you moves; standing next to somebody is
unaffected, because there is nothing between you. A weapon replaces whatever
its wielder could do bare-handed, so a program that shoots two cells swings
at arm's length while it is holding a blade.

Every basic attack now draws a streak from the swinger to each body it lands
on, at any distance — a wide swing fires one at every body it caught. At one
cell it is a short flick across a single square, which is the melee feedback
the map never had.

## 0.13.171

**Guard Page reads `[GU]` on the base stock strip now, and the manual calls
the Gear Puller by its name.** Renaming the Harness Puller two releases ago
left two loose ends behind it. A Gear Puller Carrier put on a Depot shelf
tagged `[GP]` — the same two letters Guard Page had carried all along — so
the strip showed two piles under one tag and said nothing about which of
them was filling. A tag is derived from an item's name, and a carrier takes
the name of the tool inside it, so the authored item is the only one of the
two that can be told to use different letters; Guard Page took `[GU]`.

The manual's extraction page had also gone on calling the tool a Harness
Puller throughout, which is a thing the game no longer has.

## 0.13.170

**Demolishing a building now hands back everything it was holding.** A Depot
came down with its whole shelf inside it and the units were simply gone — no
warning, no line in the log, and no confirmation step outside the one
demolishing a Home already had. The same went for the stock in a machine's
buffers and for the programs standing on a Quarantine Rack. Demolition
already gave back a share of the build cost, a rig's fitted tool, and a
program a hauler happened to be carrying at the time, so what the building
was actually holding was the one thing it destroyed.

All of it comes back to your pack now, the ingredients waiting in a machine's
input hopper included. A rack's programs come back the same way, and when
there is no room left for them you are told which ones could not be taken
rather than losing them quietly. Demolishing a Home still brings every other
structure down with it, and now returns all of their contents too.

**A GC Entropy Sweep still destroys what it takes down**, and that is
deliberate. Losing a building to a sweep is a loss; only a demolition you
chose hands the contents back, which is the rule the build-cost refund has
always followed.

## 0.13.169

**Wild programs scale with your party now, in how hard they hit and how many
of them turn up.** The field only ever read the sector you were in and how
far out you had walked, so a party that had levelled through a sector met the
same programs on the way back out that they had met on the way in, and a full
five-strong party met exactly the pack a lone runner did. What a spawn takes
now includes how far through the sector's own level band you have climbed and
how many companions are standing with you — and because the band resets when
you breach, the ground you have just arrived on still fights like the
newcomer you are.

Each program rolls its own share of that, so the field is a *spread* rather
than a mirror. The easy fights stay on the map and harder ones appear above
them, which is the difference between the world getting more dangerous and
the world simply refusing to let you get stronger. The ramp out from your
spawn point is unchanged and adds on top, as does the enemy-strength setting.

## 0.13.168

**The Teardown perk says what it actually does.** Its line in the picker read
"+1 salvage per kill", which stopped being true when a defeated program
started leaving a body to strip instead of dropping material on the spot. The
bonus has paid out at extraction ever since — a unit per level out of every
teardown, on whatever tool is fitted, at your own hands and at a Teardown Rig
alike — but nothing said so, so buying it for the kills was buying it for
something that no longer happens. The perk has also moved from Fieldcraft to
Workshop in the picker, beside Keen Scavenger and Lean Compiler, which is the
company it now keeps.

The manual's perk page said the same wrong thing and has been corrected, as
has the perk catalogue in `docs/`, which was additionally a release behind on
Lean Compiler's price.

**The Harness Puller is called the Gear Puller**, and several perk, tool and
sortie descriptions have been rewritten to read better.

## 0.13.167

**A contract now tells you how and where it is finished.** "Deliver 4 Core
Fragments" never said that a delivery is a keypress at the counter the job
was signed at, so compiling the items and putting them on a shelf did
nothing and looked like the job was broken; "Reach sector 3" named no gesture
a player could go and make, since *reach* is a verb the game does not use
anywhere else. Every job carries a third line now, under the flavour text,
saying how it is satisfied and where — and for a delivery that line goes
live when you reach the counter, naming the town or your own Broker and
counting what is in your pack. The two objective lines that used words the
game does not speak now read "Breach to sector 3" and "Carry 4 Core Fragment
at once".

Walking up to the counter with cargo a held job wants also raises a row in
the info column, so a delivery you could make right now reaches you without
opening anything. And the manual has a Broker page: there were fifteen help
pages and not one of them was about contracts, which is most of the reason
the screen was the only place the loop was ever explained.

**The board can ask for eight things it never could.** Clear nests, hold off
a GC Entropy Sweep without a scratch, bring a squad home from a sortie, trade
at a settlement, break down a downed program, beat a Stack's guardian, finish
a research project, and get a town onto good terms with you. Jobs used to
come in four shapes — kill some, fetch some, build one, go somewhere — so
most of what the game has was something the Broker could not name at all,
which is most of why a board read as filler. A deed job can also ask for
more than one of something now, so "clear three nests" is a job rather than
three separate ones.

Eight new contracts ship using them, and seven existing descriptions have
been rewritten: they used to end by restating the line directly above them,
which spent the one place a job can say *why* on saying *what* a second time.


## 0.13.166

**Breaching into sector 2 now warns you that sweeps start here.** A GC
Entropy Sweep cannot reach your base in the opening sector, and nothing said
so — the first thing most bases learned about the garbage collector was a
structure already losing Durability, with a Shield sixteen Core Fragments
away and nothing built toward it. The breach screen is followed by a second
one now, naming what a sweep does to a base and the two things that answer
it: a Shield, which soaks damage off every sweep against every structure you
own, and a Patch Node, which writes damaged structures back up across the
whole base on its own.

It fires on the breach that lands on the first swept sector and on no later
one, and it is read off the same setting the sweeps themselves are gated on,
so the two cannot come to disagree about which sector that is. Unlike the
other first-time notices it is not latched across runs: a new run starts in
the unswept sector again, so a second playthrough is warned again.


## 0.13.165

**Upgrading a structure is now done by pointing at it.** Pick "Upgrade a
structure" off the base menu and then press a direction — the machine
standing on that tile, north, south, east or west of you, goes in for its
next tier. It used to open a list of every upgradeable structure within forty
tiles, so ordering an upgrade on the Compiler you were standing in front of
meant finding its row among them. The menu row itself is unchanged: it is
offered wherever anything nearby can climb, so aiming at bare ground tells
you the tile was empty rather than doing nothing.

**The bill moved to the screen that knows which machine it is for.** The list
quoted each structure's materials down its rows; a prompt aimed at a tile
cannot, so the program picker that confirms the order now says what your crew
will fetch, counted against your pack and the base's shelves together. Aiming
at something that cannot climb — Home, or any structure with no upgrade path
— answers in the same words it always did, and spends nothing.


## 0.13.164

**Deploying a Shield, a Patch Node, a Repair Bay or a Relay no longer costs
you a program.** Filing a build order used to commit one tamed program to
almost everything you could put up, including the eleven structures no
program is ever posted to — so defending or repairing the base cost a body
that then had nothing to do inside it. Eleven structures are now free of it:
Shield, Patch Node, Repair Bay, Relay, Data Cache, Sandbox, Recharger Node,
Log Analyzer Bay, Line Driver, iso Market and Contract Broker. Materials, the
crew who raise them and the ticks they take are unchanged.

**A build costs a program exactly when the structure runs a job**, which is
what the nodes, the benches and the Teardown Rig do — the body is spent on
the machine a body will afterwards be posted to. Depots, the Quarantine Rack
and the Zone Portal were already free, and are now free for the same reason
rather than each for a reason of its own. Structure mods get this without
authoring anything: a decorative or defensive structure of your own costs no
program because it runs no job, and the flag that used to say so is gone.


## 0.13.163

**Every research node now says what it hands over before it says what it
is.** Both research views — the list on `T` and the flow chart on `G` —
draw one cyan `Unlocks:` line above each node's description, naming the
structures, items, routines and tools that node gives you. Working out
which node unlocks a particular bench used to mean reading thirty-four
paragraphs of prose, because the prose was the only thing that said so.

**That line is derived from what the node actually hands over, so it cannot
go stale.** A node repointed at a different structure re-words itself, and a
modded node gets its line without authoring one. Twenty-odd descriptions
were saying the same thing in a sentence of their own and now say what the
node *is* instead — which bench a recipe is compiled at, what a tool does,
and that a routine still has to be written onto a Routine Disk before you
can run it.


## 0.13.162

**`FERAL_DEV=1` adds a dev-console row that makes the world fight harder.**
The game only ever scaled a wild program one way — by zone, by how far from
home you were standing, and by Stack depth — so trying a run against a stiffer
world meant editing tuning constants and rebuilding. The console on `` ` ``
now carries a five-rung ladder, Standard through Critical, and a press
re-stocks the wild around you, so the change is felt where you are standing
rather than at the next spawn.

**A rung is worth half a zone, not a flat multiplier on stats.** A band means
"the ground fights like it is N zones deeper", and means the same thing at
zone 1 as at zone 9. A flat multiplier would not: every difficulty curve in
the game is linear, so x1.5 is half a zone at the start of a run and three
zones by the end of one.

**Nothing changes for a run on Standard.** The ladder has no rung below the
curve the game shipped with, Standard is exactly zero steps, and a save
written before this loads on it. `save::SAVE_FORMAT_VERSION` is untouched.


## 0.13.161

**The release notes are written for someone who does not have the source
open.** From `0.13.58` an entry was a single bold sentence and nothing else,
and those sentences named engine internals — a want, a bill, a seam — so a
reader outside the code could not tell what had actually changed. An entry
now says what is different from the outside, in the game's own words, and
then what was wrong before. The ten most recent sections are rewritten under
the new rule. Nothing in the game changed.

## 0.13.160

**A research project can finish on a small base again.** With one program and
one Research Node, the program stood at that node forever: once a project's
progress was full the node went on asking for a worker anyway, and that
request outranked the material orders the project had just filed — so the
materials were never built and the project could never complete. Abandoning
it, demolishing the node or finding a second program were the only ways out.
A node with nothing left to earn now lets its worker go.

**A project waiting on materials says so, and a full node stops repeating
itself.** A project short of something now names the item on the base panel
and points at `b`; before, a stalled project looked exactly like one quietly
working. A Research Node with nowhere to put what it extracted had been
logging "extracted 0 Research Data" every few seconds.

**The research flow chart says what the list says.** It was reading a stored
figure this release stopped keeping, so it showed neither a project's progress
nor the reason a node it was offering would be refused, and it printed its
"you can't take this" line under all thirty-four rows rather than the selected
one. Separately, the base menu had been rebuilding the whole research tree
every frame just to decide whether to offer the row.

## 0.13.159

**Research is something the base works on, not a bank you spend from.**
Picking a node makes it the run's one active project: every Research Node you
have deployed staffs itself and feeds it, the materials it needs are filed as
high-priority work orders and paid out of the base's own shelves, and picking
a node whose bill names something your base has no way to make is refused on
the spot. `A` abandons a project and keeps the progress it earned. Research
Data banked under the old system is written off when the save loads — the save
itself keeps loading, with no format bump.

## 0.13.158

**The research flow chart scrolls, so a tree bigger than the window can still
be read.** The view follows the cursor instead of trying to fit everything at
once, and each box is sized off the text in it rather than by dividing up the
pane.

**Every arrow between nodes gets its own lane.** The nine links feeding the
deepest tier were drawn on top of one another and read as a single thick bar
with stubs coming off it.

**A box at the edge of the view keeps all four sides.** The top row drew with
no top edge and the leftmost column with no left edge.

## 0.13.157

**The research flow chart is legible over the map.** It painted no backdrop of
its own, so the world showed through every box and line and nothing on the
tree could be made out.

## 0.13.156

**The research tree can be read as a flow chart.** `G` on the research screen
swaps the list for the tree drawn left to right: a box per node in the colour
its row already uses, elbowed arrows between them, and the prerequisites of
whatever is selected lit up. Arrow keys walk it, `Enter` buys, and the detail
panel down the right is built from the list's own rows, so the two views
cannot describe the same node differently.

**A research node that requires itself, round a loop, is dropped when the game
loads.** Both nodes in a loop like that can never be researched — the same
condition a node with a missing prerequisite was already dropped for.

## 0.13.155

**The deploy menu says how many of each structure you already have.** The
count sits between the name and the cost, and a row you have none of carries
nothing. It is the same figure the deploy limit is measured against, so a row
showing a count you have already filled is the one the deploy is about to
refuse.

## 0.13.154

**Two weapons hit more than one target.** The Scatter Lance sweeps a whole
enemy group and the Broadcast Storm sweeps every enemy on the field. You
attack the way you always attack; the swing is wide when the weapon's charge
is up.

**Both rate lower on the swap screen than the weapon they replace, and `[I]`
says why.** The rating prices a single swing, so a wide weapon reads weaker
there than it plays; the inspect page spells out what the swing lands on and
how often.

**On a battle map a wide swing catches your own side.** A companion standing
next to the enemy you aimed at is hit too, which is what makes a shape worth
aiming.

**Fixed: a round could end twice.** A swing that wiped out the last enemy
group and killed its own attacker left the end-of-round bookkeeping tearing
down a fight that was already over.

## 0.13.153

**A Teardown Rig holds its own tool.** Walk up to a rig in base space and
press `F` to fit a tool carrier out of your pack; `R` takes it back, and a rig
with nothing fitted does nothing. Before this, every rig stripped with
whatever tool sat in the player's own slots — so taking that tool out to use
elsewhere silently starved every rig in the base.

**Feeding a rig is the base's job now.** Put downed programs in a Quarantine
Rack and a posted worker carries them across, which leaves the store you open
with `D` as your own hands and nothing else.

## 0.13.152

**The Quarantine Rack stores downed programs.** A new base structure for the
carriers you have no room for, filled and emptied through the same `c`
transfer screen everything else moves through. A worker posted at a Teardown
Rig that has run dry walks to a rack within reach and brings one back.

## 0.13.151

**A fight reads as a break-in now, not a bar brawl.** The nouns were already
right — Integrity, routine, ICE, decompile, jack out, the Grid — but every
verb around them was ordinary melee: you tore a routine clean through for
damage, it glanced off, a body braced and recovered its guard. A swing is an
exploit attempt and Integrity is what refuses it, so an attempt lands, lands
unchecked, fumbles or is refused, and the number it moves is Integrity rather
than "damage".

**Bleed is a leak, Stun is a stall, and Exposed is unpatched.** The status
chips read `Leaking (3)` and `Stalled (1)`, and the sixteen ability
descriptions that named a status by its old word follow them. Modded ability
files need no editing: the words inside a `.ron` file were never the words on
screen.

**Two labels stopped disagreeing with the prose beside them.** The battle
table and the roster pane printed `HP` where every sentence in the game says
Integrity and the HUD strip already said `INTEG`, and one gear row on the
manifest said `DEF` where everything else says `MIT`.

**The manual's combat pages use the same words the fight does.** They were
still explaining a critical hit, a plain hit, a fumble and a miss. Mining
keeps its swing — hitting rock is what that word is for.

## 0.13.150

**A routine can take one body off the scheduler, and nothing can address it
until it acts.** Detach Single — taught by the new Process Detachment
research node — cloaks one ally: no target roll names it, no group hands it
forward as a front, and no swing on a battle map may aim at it. It is not
invulnerability, deliberately: an area routine whose shape covers its cell
still lands, the body is still a wall nothing may walk through, and the cloak
ends the moment it swings, runs anything aggressive, or takes a hit — but not
when it moves, braces, mends an ally, or is missed.

## 0.13.149

**A machine's description reads ingredient-first, and the research tree
states the conversion a node buys.** Four bench descriptions named their
product before their ingredients, the Transcriber carried a "from into"
typo, and the Armory named neither — a census now holds every assembling
structure to naming the recipe's ingredients and then its product, checked
against the recipe itself. In the research menu each node draws a cyan line
per conversion it unlocks, quantities included, derived from the recipe
rather than authored beside the description.

## 0.13.148

**The argument behind every load-bearing seam now lives in the memory graph,
and `docs/seams.md` is gone.** All 331 entries moved across as `seam:<slug>`
entities, verified byte-exact against the file before it was deleted; the
`seams` skill carries the two calls that reach one. The seventeen doc
comments that cited the file by name — sixteen in `crates/`, one in
`assets/species/README.md` — now name the seam they always meant instead.
No behaviour changes.

## 0.13.147

**A Power Cell has tiers now, and one line of them drips instead of
lumping.** Four consumables behind two research nodes: the Buffered Cell and
Capacitor Array restore more in a click and keep a supplier lit for however
many upkeep windows they declare, while the Sustain and Backfeed Cells
restore less and then feed Power back on a cadence — worth more in total than
a lump, but only to someone actually spending it. A supplier burns the
cheapest fuel it can reach, so the base keeps eating the staple it can make
in bulk and the dense cells stay worth carrying into the field.

## 0.13.146

**The reach wash is drawn for either side.** The tint showing where the body
whose turn it is may still step was gated on the turn being the player's, so
a fight showed where the party could go and never where the wild side could —
which is the half of the board a fight is planned against.

## 0.13.145

**A builder fetches the line it can get.** A build request whose bill led
with something the base could never supply held a program at the site
forever, delivered nothing under it and said nothing about any of it — which
on a Zone Portal, whose portal fragments only a Stack guardian drops, read as
the whole base having quietly stopped working.

## 0.13.144

**A hostile walks its approach one cell at a time.** A body's whole walk was
committed as a single placement, so one with room for six cells crossed all
six between two rendered frames and then swung — a teleport rather than an
approach, in the one combat model whose entire mechanic is where everybody is
standing. The cell it picks is still one decision; what is now spent a step
at a time is the path to it, through the same door the player's own arrow
keys go through. A body waits a readable beat before it sets off and after it
strikes, and covers ground at nearly four times that rate in between, so a
long approach reads as an approach without taking five seconds to watch.

**Every structure describes itself in plain English.** Thirty-six catalogue
entries rewritten from prose to what the thing does and how to use it.

**The zone portal is cheaper by two ingredients**, no longer asking for patch
routines or hardened shells on top of its portal fragments and routine disks.

**The Depot Mk3 is buildable again.** The rewrite above took its `glyph` line
with it, so the file stopped parsing and the structure dropped out of the
catalogue — never released in that state, and caught by the asset census.

## 0.13.143

**A body on a battle map can brace.** The board had attack, special and end
turn; the intrusion screen has had Defend on `d` since long before there was
a board, and a fight you can only spend a turn swinging in has no answer to a
turn you would rather survive. It is the group model's own `begin_defend`
rather than a second spelling of it, so the mitigation and the line stay one
definition — but only the mitigation crosses over: `DEFEND_AGGRO_WEIGHT`
weights an aggro slot and a board has none, so bracing is a survival play
here and not a tank one. It lasts the rest of the round, which makes it worth
most to whoever acts early and nothing at all to whoever acts last; the turn
strip is on screen, so that is a thing to read before spending the turn.

## 0.13.142

**A companion's turn on a battle map now reads as the player's.** The keybar
said "the wild side is moving" and drew no action keys and no movement wash
while the fight sat waiting for that companion to be moved — one predicate
too many, gated on the player's own body where the engine's is gated on
hostility.

## 0.13.141

**A battle map says whose turn it is.** An arrow hangs over the acting body's
head and bounces — blue for one of yours, red for one of theirs — because the
turn strip in the corner names the order and is the wrong place to look when
the question is where you are. It hangs above the tile rather than in it, so
it spends none of the three channels a tile already has: the con earmark's
corner, the HP bar's edge, and the glyph in the middle it points at. The
bounce is the raised cosine the base's staffed mark and build caret already
ride.

**A fight on a board takes the keys the abstract fight already taught.** `s`
opens the routine picker where `r` did, matching `[s]pecial` in the intrusion
screen's own action list, and the numpad steps the acting body all eight ways,
corners included.

**The aim cursor gets its own keybar.** It was showing the board's three
action keys, which do nothing while it is open, and neither of the two that
commit and cancel it.

**`assets/help/28-battle-maps.md` is the manual page for a board.** Nothing in
`assets/help/` had heard of a fight on a map.

## 0.13.140

**A staged fight can be fought on a battle map.** A `dev-arenas` scenario now
names which of the two combat models fights it, and the `arena` bin resolves a
tactical one headlessly — the only way to watch a fight on a map resolve
without a display, and the phase the tactical spec deferred until the mode
worked. `dev-arenas/tactical-full-group.ron` is `full-group.ron`'s fight on a
board, the same party and pack and seed, so the pair is the comparison: 4.0
rounds at 98% player HP against 7.3 at 93%, over 50 reps each.

Both sides are driven by the game's own AI, and a party body swings without
invoking — which is what `PartyPlan::AllAttack` already does in the group
model, so the two sets of numbers stay comparable. An `approach:` row seats
the pack on a bearing, since a staged fight spawns its opponents around the
player and so has none to read.

**A tactical scenario is bin-only.** The played arena drives rounds and a
battle map is driven a body at a time, so `[F]` on one answers with a line
naming the bin rather than opening a screen it cannot play.

## 0.13.139

**A fight can be fought on a map now, and the toggle is off by default.** The
game's first Options screen carries one switch; with it on, a pack met on the
open ground opens a grid where every body has a cell, a move allowance and a
line of sight, instead of the abstract group screen. Everything else — a nest,
a lair, a guardian or a patrol giving chase, the arena — stays abstract, and
which model a fight opens in is decided in one place.

The two models share their combat: the same ladder, bands, mitigation,
affinity, Power and cooldowns, through the same `use_ability`. What is new is
the space around them — a derived battle map with cover and rough ground, a
move-then-act turn order, routine shapes and ranges, full friendly fire, and a
hostile that decides what it will do before it decides where to stand.
Abilities that name no shape get one derived from what they target.

Off by default and opt-in on purpose: a grid fight spreads damage across every
body where the group model forces focus fire, so it hits harder and swings
wider than the same pack fought abstract, and `balance_sim` cannot see it.
`--template tactical` opens a save one keypress from a fight for comparing the
two.

## 0.13.138

**`render/base.rs` was three unrelated things wearing one name.** Its biome
and terrain painting primitives are now `render/terrain.rs`, the per-tile
marks a program or machine wears are `render/marks.rs`, and the message log
history screen — which had nothing to do with the base map and was simply
misfiled — is `render/history.rs`. What is left in `base.rs` is the three
functions that drive the map, down from roughly 1,940 lines of code to 1,198.

No behaviour change: every item moved verbatim, and the only edits are the
visibility keywords items needed once they crossed a module boundary. The
drawing seam is untouched — none of the three new files names a graphics
library, which stays `paint.rs`'s alone.

## 0.13.137

**`Game::load` and `Game::save` now name their sections instead of spelling
them out inline.** Loading a save was one 598-line function and writing one
was 391, so the two halves of a save section — the code that writes the
structures and the code that reads them back — sat hundreds of lines apart
with nothing naming either. Fifteen helpers now pair them off:
`spawn_player_from_save` against `player_save_for`, `restore_structures`
against `structure_saves_for`, and so on through nests, dig sites, build
sites, caravans, sorties, routes and cronjobs. `load` is down to 270 lines
and `save` to 134.

No behaviour change: the bodies moved verbatim, and the wall of
`insert_resource` calls stayed where it is, being length without complexity.

## 0.13.136

**A Zone Portal no longer costs a tamed program to build.** A Portal is
despawned the moment it is walked through, so the committed body died with
the doorway — and the build quality it bought is worth nothing on a structure
that runs no job.

The exemption is now a flag a structure sets for itself, `costs_no_program`,
rather than something read off `stores`: the shipped shelves and the Portal
declare it, and `stores` goes back to meaning only that a hauler may empty
into it.

## 0.13.135

**A Depot no longer costs a tamed program to build.** Every structure but
the Home committed one when the order was filed, which priced a shelf at a
body — so anything that declares `stores` is now exempt alongside the Home,
the whole researchable ladder from the first Depot to the Mk6 included. The
build is otherwise unchanged: it is still filed as a request, still paid for
in materials, and still raised by the crew.

The exemption is read off the structure's own `stores` flag rather than a
list of ids, so a mod's storage building is exempt for free.

## 0.13.134

**A test-only helper was being compiled into the game.** A scripted edit in
0.13.133 landed a new function between `#[cfg(test)]` and the one it
guarded, so `drift_idle_staff_for_test` shipped in the release binary and a
plain `cargo run` warned about it. No behaviour change.

## 0.13.133

**A program in a bad mood now takes itself somewhere to sit.** Instead of
wandering the base at random until its grudges faded, one far enough down
the ladder walks to the nearest amenity — a Sandbox, a Log Analyzer Bay,
anything with a `services:` list — stands there, and comes away fond of the
place, which is what carries its morale back up. A mild sulk leaves the
labour pool while it does, so building the first amenity is what turns a bad
mood from a posting restriction into an absence; a base with none keeps its
programs on the line, working through it at machines they do not resent.

Two older scheduling bugs turned up alongside it: a body that went off
shift, downed tools or broke off for repairs while the base's only
instruction was a *standing* job kept that posting for the rest of the run.

## 0.13.132

**Storage is now something a run earns rather than something it has** — the
Depot holds 50 instead of 200, and five research nodes stand up five more
rungs behind it, each holding twice the one below and gated a sector deeper.

## 0.13.131

**A program with nothing left now rounds on a colleague** — past refusing to
work there is a fourth rung, where a miserable base program picks whoever it
likes least within three tiles and brawls with them for four to eight beats.
Nobody dies; whoever comes out worst breaks off for repairs, the one that
started it comes away calmer, and the one that got hit remembers exactly who
did it. There is no key and no screen — the only way to see one is to run a
base badly enough that a program has nowhere else to go.

**An unmet need now moves a program's mood even when the base never had the
building** — the complaint blames nothing and names no tile, which is what
lets it count at all, so a base that never builds an amenity is no longer free
of the consequences of not building one.

**While a base is still getting started, needs do not count against it** — it
takes eight staff and eight structures before either grudge is written or any
tantrum can open. The lines are still said, because the line is the errand.

## 0.13.130

**A Depot can be told what it will accept** — `[F]` from the transfer screen opens one shelf's allow/deny list, an arrow per row, `[A]`/`[D]` for the whole catalogue and Tab between the Depots touching you, so two Depots with opposite lists sort the base between them; a refused load is carried to the next Depot instead, and back to the machine it came from if none will take it. A filter says only what may come **in** — what is already on the shelf stays there and can still be taken, and a refund the base is handing back is exempt, so a closed shelf can never destroy materials while you are out in the field.

## 0.13.129

**Research costs goods now, not just Research Data** — every node in the tree carries a material bill authored in its own `.ron`, ramping from raw Core Fragments at the roots to Trace Sniffers, Hardened Shell and Routine Disks at the deep end; the bill is paid from your pack, topped up off the shelves of anything you are standing beside, and refused whole rather than part-spent, so a Research Node running unattended is no longer the whole of the tree. A census holds every bill to what that node's own prerequisites can make, which is what found Weapon Fabrication unlocking a Fabricator it had no way to feed — it requires Routine Fabrication now.

## 0.13.128

**No routine is free to run any more** — Patch Single v1.0, Bastion Single v1.0, Bit Rot Single v1.0, Hyperthread Single v1.0 and Hard Lock Single v1.0 had inherited a Power cost of nothing when the field was renamed, and are now priced off their own ladders; Decompile pays a token 1, since it is the one routine with no cooldown to throttle it. Pricing Patch Single v1.0 is also what puts it on the map's routine list, where a heal has to be priced to be offered at all.

## 0.13.127

**Reaching a sector's level cap now announces itself** — the notice says the XP still banks into Perk Points, and that a breach is what lifts the ceiling, tiers up what your structures can become, and may open research closed to you here.

## 0.13.126

**A program now carries two build aptitudes, and the machine it is spent on runs at what it was worth.** Assembly decides how well it puts a bench or a rig together; Extraction decides how well it puts up a node. The one it does not have is the one that machine does not care about.

**A good builder leaves a machine faster than the def ships and a bad one leaves it slower** — both directions, and permanently: the figure is baked in the tick your crew finishes and never moves again, except on an upgrade, which replaces it with the new program's.

**The build picker quotes the machine you would get, in ticks, before you commit.** Each row names the aptitude that build reads, the rung the program sits on, and the cycle it would leave you — "Fabricator cycle 20 -> 18 ticks". A structure that runs no work cycle says so once, above the list, and stops pretending the choice matters.

**The picker is sorted best-first by the roll that build actually reads**, so the same roster comes out in a different order for a node than for a bench.

**Neither aptitude touches how a program fights, and the overall Potential figure still folds only the four combat rolls.** An Excellent fighter can be the worst builder you own, and the manifest and the roster now name both rungs so you can tell before you spend it. The program page paid for those two rows out of the MOVES box, which now shows one move and a "+1 more".

**A pre-feature save loads every program and every machine at neutral**, so nothing already built gets slower and no save needed a format bump.

## 0.13.125

**Deploying a structure now costs a tamed program, spent for good the moment your crew finishes it.** A picker closes out every build order and every upgrade, asking you to commit one program off your roster — deploying takes any of them, and upgrading a structure a tier takes one from at least that deep a zone, so a zone-5 program can raise anything while a zone-1 program only manages a fresh Mk1.

**Home is exempt, at every tier.** A fresh run owns no programs at all, so a founding that cost one would be unfoundable, and an upgrade to your own Home never asks either.

**The picker only offers what you can actually spend.** The program in your hand, one away on a sortie, one already down, and one carrying goods are all left off the list — and a build order can never take you to zero, so a base down to its last program has both build menus greyed and says which rule stopped it rather than refusing after you commit.

**Calling off an order gives the program back whole** — same name, level, gear and memories — and so does an upgrade order whose machine is destroyed out from under it, by a raid or by your own hand. Only a finished build spends the program for good; deconstructing what your crew already raised returns materials, never programs.

## 0.13.124

**The swap picker rates what you are already wearing.** Candidate weapons have carried a power rating since 0.13.69, but the heading naming the piece in the slot carried only a name and its stats — a column of figures with nothing to compare them against. The heading is now a row of the same shape as the rows below it, its rating in the same column.

**A long worn name no longer pushes its stats off the edge of that heading.** The line was drawn unwrapped, and the widest copy the shipped assets can build ran some thirty cells past the popup body.

## 0.13.123

**Decompile is welded into the slot it starts in.** It cannot be cleared to make room, it cannot be written onto a blank disk, and no program can be made to run it — the routine panel marks its row as fixed, so this is not something you find out by pressing it. It is how you take a program at all, and there is exactly one of it for the length of a run.

**A new run now knows no routine until it learns one.** Decompile used to sit in your known set purely so that popping it out could be undone; with the pop-out closed, the only thing that entry still did was offer the run's one unduplicable routine on the etch screen. The routine you pick at creation is the first thing you know, and the party menu's "Etch a routine disk" row stays hidden until you know something worth writing.

**A save made before this keeps whatever it has.** A run whose owner had already popped decompile out still has the empty slot, and any decompile disk left in cargo is now inert.

## 0.13.122

**A patch routine now runs out on the map, not only in a fight.** Anything that restores Integrity and costs Power — Patch Single v2.0 and v3.0, Patch Party v1.0 and v1.1, and all three Rollback tiers — is offered from the routine list under `a`, on top of still being a Special. It charges the same Power to whoever runs it, spends a turn, and repairs exactly what it would have repaired mid-fight, scaled to that program's own level and Healing affinity.

**It refuses when everyone it would land on is already whole**, before the Power is taken. In a fight a wasted turn is a real choice and the round advances anyway; out here declining costs nothing, so there is no reason to let you spend a reserve on nothing.

**Patch Single v1.0 stays a Special, because it is free.** A cooldown counts battle rounds and there are no rounds out on the map, so Power is the only thing pacing a field routine — and one that costs nothing has nothing pacing it at all. Powering down still mends the party completely; patching in the field is for being a long way out with no charge left to burn.

**Several reference pages were quoting numbers the game stopped using, and now they cannot.** The Zone Portal was listed at 10 Portal Fragments when it costs 24 and three crafted items besides; the Overseer's attack was overstated by half; every ordinary program's second routine was listed as unlocking at level 6 when it arrives at 4; and the Backplane was still going by its old name throughout the roster page, which quietly rendered its whole column as though nothing lived there. Six of the seven generated pages are now diffed against the assets they describe, field by field, and the check that does it ships alongside them.

## 0.13.121

**The base staff now keep a Recharger Node and a Line Driver fuelled.** A supplier with no Power Cell within reach is a want of its own, and a program walks one over from a shelf — where before, the only way a supplier got fed was you hand-stocking a Depot on the tile beside it and remembering to top it up.

**It is fetched before the node runs dry, not after.** The want opens the moment the last spare within reach is spent, which leaves a whole hundred-tick window for the trip, so the Grid should not go down at all while the base is holding cells.

**Feeding a supplier outranks every work order, and nothing else.** A pending build still comes first; on a base short of hands this means a machine stands idle while the lights stay on, which is the trade — a dry supplier takes the whole Grid down with it.

**A supplier spends the cell in its own hopper before the buffer beside it**, so a node a program has just stocked stops drawing down a shelf the rest of the base is spending from too.

## 0.13.120

**Ground that costs you Integrity now says so.** A step onto Null Sector or Backplane took a bite out of you in silence — the crossing line fires only when the biome *changes*, so every step after the first one inside a patch was damage with nothing to explain it, and a death by ground read as dying at random.

**An attriting step sounds like taking a hit** rather than like walking, which is the same cue a swing that lands in battle plays.

**A condition claims patches of a sector rather than the whole sector.** Null Sector and Backplane together are about three quarters of the walkable map, so a condition that claimed its biome outright made attrition the default state of the world: three steps in four cost Integrity, and death from full arrived in about thirty of them at any level. It is a fifth of the map now, in blotches large enough to see coming and walk around. An existing save picks this up the moment it loads — a condition is derived from the world seed and the zone, never stored.

## 0.13.119

**The status bar carries the base's grid at all times, as `[GRID] draw/supply`.** It turns amber the moment the base cannot cover its own draw, and it rides the fixed left block rather than the elastic centre, so a crowded base drops a stock pile to make room and never drops the grid.

**A supplier that has run out of Power Cells now says so in its own words.** "Out of fuel — no Power Cells beside it", where it used to borrow a machine's "starved — nothing is feeding it" and send you looking for an upstream node and a program that a Recharger Node does not have. It reads that way in the log, in the `B` roster and on the `i` sheet.

**A dry supplier turns red on the map.** The one machine state that wears one — it is the cause every dark machine on the base is an effect of, so it is the tile worth walking to.

**A dark machine no longer tells you to build a Recharger Node.** That is the wrong move on the base most likely to be reading it: one whose Rechargers are all standing there dry, where a fifth would go dry beside them.

**A Power Cell now runs a supplier for 100 ticks rather than 20.** Keeping the grid fed stops being a production rate you have to keep pace with; what it costs now is putting a stocked buffer where a supplier can actually reach it, which is an orthogonally adjacent tile and nothing further.

## 0.13.118

**`FERAL_DEV=1` opens every dev tool at once** — the console on `` ` ``, the
arena row and the sprite forge — and a single flag still works on its own, so
`FERAL_DEV=1 FERAL_DEV_ARENA=0` is how one is left out.

**The battle log and the map reveal stay outside the master switch**, because
`FERAL_DEV_LOG` writes a file nothing rotates and `FERAL_DEV_REVEAL` changes
what the map shows you while you play.


## 0.13.117

**A town can grow into a city while you are off doing something else.** Every
Server on the map is due to become a Mainframe somewhere between tick 3,000
and tick 12,000, on a date fixed by the world seed and the region it stands
in — so it is the same date every time you load, and two towns in one world
are not due together.

**Trading with a town brings that day forward.** Every 150 Credits moved
across its counter, in either direction, pulls its date 25 ticks earlier, up
to a cap of 2,500. The cap is deliberately less than the earliest possible
due date: no amount of money founds a city on its own, it only ever gets you
one sooner.

**A city you have stood in tells you when it happens**, once, and the map
starts drawing it `M` on the spot rather than waiting for the next load. A
place you have only heard of gets a line in the log and does not take the
screen.

**A city you neglect or anger thins out, and never stops being a city.** Its
shelf runs between the 6 rows a town draws and the 14 a busy city does; left
alone it drifts down a little every 600 ticks, and a city that is Hostile to
you drifts three times as fast. Nothing turns a Mainframe back into a
Server — the glyph, the name and the label are permanent.

**A city you have never traded with holds where it is.** Neglect is
something you have to have been present for, so the drift cannot take a city
below its starting size until you have done business there at least once.
Making one Hostile counts as having been present.

**A city's page now says how it is doing** — Starved, Steady or Thriving, one
row, and only for a city. A town has no such row, because a word that never
changes says nothing.

**Every city already standing in your save is now Steady, which is 10 shelf
rows and a 25% share of standout stock.** They previously drew 14 and 35%
flat; 14 and 35% is now what a city you keep in business works back up to.
That is the one balance change here that touches saves you already have, and
it moves in both directions from where you leave it.

**Older saves load unmodified.** Every new field is additive, so there is no
save-format bump and a save from `0.13.116` opens with every town at the
neutral middle, which is where a fresh world starts them anyway.

**Modders: `kind` in a settlement file is now the kind a place *starts* as.**
Authoring `Server` no longer means it stays one, and authoring `Mainframe`
means it begins at the middle of the range rather than at the top of it.

## 0.13.116

**A program's manifest now says what it feels and what it remembers.** Every
program on the roster — party members and base staff alike — heads a MEMORIES
box with its mood and names the two strongest things behind it, so the sheet
you open to find out what a program *is* finally answers that too.

**Mood reads as a word and a number, and both screens say it the same way.**
The `R` page's header changed from `Morale -14` to `Mood bitter (-14)`; the
bands are anchored to the point where morale stops shifting extraction, so a
retune of that term moves the words with it.

**A program you have not tamed still has no mood, and deleting
`assets/memories/` still leaves the game whole.** The box follows the memory
store rather than ownership, so a wild program drops it outright while an
owned one with no catalogue keeps it and says nothing has happened yet.

**The MOVES box gave up being full-width to pay for the new one.** A band and
two half-width boxes take the same room, so nothing was trimmed to make space
— every move, potential roll and decompile figure the sheet showed before is
still on it.

## 0.13.115

**A town that hates you now puts people on the ground between you and it.** A
settlement at `Hostile` standing near the party fields a patrol on its own
ground, up to three of them, and they are ordinary wildlife with a tether
rather than a species you have never seen.

**They notice you before you have to fight them.** A patrol gives chase when
you come within eight tiles, which is inside the range you can examine one
from — so you can see whose it is, and turn around, before it sees you.

**Repairing standing sends them home.** The moment a town stops being
Hostile its patrol stands down where it stands and goes back to wandering,
which is the way out of that band made visible.

**Killing one costs you with that town and with nobody else.** A full patrol
wiped in self-defence costs less than clearing one nest on that town's
doorstep pays back, so the ladder out of `Hostile` stays climbable while
they are in the way. Decompiling one costs nothing at all.

**They wear their town's colour in the corner of their tile**, in the one
corner nothing else on the map claims — so a patrol member still says what
it is, how dangerous it is and how rare it is at the same time.

**A patrol caught mid-chase is still chasing when you load.** Older saves
keep loading exactly as they did.

## 0.13.114

**A Teardown Rig strips downed programs while you are somewhere else.** Research
Teardown, build one, post a program to it and keep it on the grid.

**You load it from the store you already use.** `L` on the list hands it every
program you are holding, `Q` on a tool page hands it just that one, and you pick
the tool either way.

**What it leaves is ordinary materials in its output buffer**, so haulers, depots
and adjacent-take carry the yield with no rule of their own.

**Its hopper holds six against the ten your pack does**, and an over-ask takes
what fits and leaves the rest with you.

**A rig that cannot hold a whole body's worth holds the program instead**, and
reports as clogged rather than paying part of it.

**The Routine Reader and the Harness Puller are refused at the door**; a routine
and a gear copy are not materials a buffer can hold.

**A Teardown Rig is an extraction bench too**, so building and upgrading one pays
your own teardowns as well.

**Modders get `strips` on a structure def** — one number, how many programs the
hopper holds.

## 0.13.113

**A town that hates you now sends people for your stores.** A settlement at
`Hostile` standing, within half a region of your base, raids it on its own
initiative — the first raid in the game with somebody behind it, where a GC
Entropy Sweep is weather.

**Raiders take rather than break.** They carry off a share of the banked
salvage your base runs on and leave the machines standing, and the log line
names the town that sent them. Bounded at both ends, so a thin bank still
loses something and a rich one is bled rather than gutted.

**Everything that turns a sweep away turns raiders away too.** Structures
carrying raid defence and the garrison an allied neighbour stations both
count, against one number — so the hostile and friendly ends of the standing
ladder finally meet on the same axis. A maxed garrison alone softens a raid
and can never stop one; a shield network can.

**The town page says whether a hostile neighbour is near enough to trouble
you.** The distance is a per-run coin flip, and a page silent about it reads
as the band having no consequence at all.

**Towns are half as far apart.** A settlement region is 128 tiles across
rather than 256: measured over 2,000 worlds the median walk from your base to
the nearest town falls from 147 tiles to 71, and the worst quarter from 227
to 102. Every settlement radius is a fraction of the region, so they all
moved with it and the odds of a neighbour close enough to garrison are
unchanged.

**A first-town-raid notification, separate from the sweep's.** The sweep is
weather and this is a consequence; the same words would teach the wrong
lesson.

**None of this has been played.** It is green and unseen, and none of the
numbers behind it are tuned — no instrument in this repo models raids, towns
or loot.

## 0.13.112

**The manual has a page on taking a program apart.** What a kill leaves and
where it goes, the ten your store holds and what a full one turns away, the
five tools and what each of them reaches for, what the screen quotes before
you spend a body, and what a Compiler is worth standing against upgraded.

**Research Data never comes out of a downed program, through any tool.**
Research is earned by running a Research Node, and a body is not a shortcut
past it. Nothing that ships could have paid it out, so no run you have
played changes — the rule is there for what gets authored next, mods
included.

## 0.13.111

**The key bar at the foot of the screen now names `<` and `>`.** They were
the one crossing in the game with nothing on screen leading to them — the
Stack's link wears a `>` on its own cell, and your base's way out is a Home
that looks like every other structure.

**One label for every locale**, so it reads `< > ascend/descend`: `<` is up
and `>` is down whether you are stepping onto your base or into a stack.

**`hjkl move` and `. wait` come off the bar to pay for it.** The arrow keys
walk as well as `hjkl` does, so movement is the one verb you find without
being told, and `.` does nothing inside your base at all. Dropping them
bought room rather than costing it — `x examine` now survives at the
smallest supported window, where it used to fall off the end.

**None of this has been played.** It is green and unseen.

## 0.13.110

**A town can now actually turn on you.** `Hostile` sat fifty points below
neutral while the only thing in the game that lowers standing is abandoning
a job, at four points a time — thirteen abandonments at one town, undone by
any single trade or cleared nest. Nothing ever reached it, so a shut market
and a preyed-on caravan route were wired, tested and impossible to meet.

**The ladder is measured in deeds now, not in points.** Both ends sit five
deeds from neutral: five finished jobs to `Allied`, five abandoned ones to
`Hostile`. The old thresholds mirrored each other numerically while the
movers behind them did not, which is what made the bottom unreachable.

**Handing a job back still costs less than finishing one pays.** That
asymmetry was deliberate and is untouched — taking work you cannot finish
should not be worse than never reading the board.

**A town you have lost can be won back by deeds it did not ask for.** Going
`Hostile` closes the market and the board, so the jobs that took you there
are out of reach from inside it; clearing nests and collapsing Stacks near
the town is the way back up.

**A standing you have already earned may re-read.** The bands are derived on
every lookup rather than stored, so an existing save's towns re-band against
the new thresholds — no save-format change, and nothing stops loading.

**None of this has been played.** It is green and unseen.

## 0.13.109

**`.` no longer waits inside your base.** The key is bound on the zone
surface and in the Stack; out of phase it does nothing at all — no turn
spent, and no refusal either, because time in base space is time you spend
by walking it.

**The map's top border now names the anchor's two keys.** They were the one
crossing in the game with nothing on screen leading to them: the Stack's
link wears a `>` on its own cell, and base space's way out is a Home that
looks like every other structure.

**Out of phase the border reads PHASED OUT and names `>`** — for as long as
you are in there and wherever you have walked to, not only once you are
standing back on the way out.

**On the surface it reads ANCHOR and names `<`** whenever you stand on one
with a Home behind it. A dark anchor still says nothing, because there is
nothing on the other side to go to yet.

**None of this has been played.** It is green and unseen.

## 0.13.108

**A tool that pulls gear off a downed program instead of a routine.** The
Harness Puller — taught by Deep Analysis — rolls that program's own gear
drop chances and hands over whatever lands, through the same rare-tier door
a found copy walks through: a pulled item can be rare, affixed and rolled
for quality exactly like one that dropped at the kill.

**It is a second door, not a replacement.** Every existing way gear drops —
at the kill, from a nest cache, from a Stack feature cache, off the surface
boss — still pays exactly as before. Gear simply turns up more often
overall for any program you haul home and strip — and a fully upgraded
Compiler makes it dramatically more likely, not merely somewhat.

**A miss pays nothing.** No consolation scrap; the program is spent and the
time is spent whether anything comes off it or not.

**A better Compiler raises the odds.** Both the tool's own tier and the
extraction bench's tier push the chance up — a tier-1 tool worked at a
never-upgraded bench pays exactly the species' authored odds, and every
tier past that is what buys more.

**The extraction screen quotes the odds per item before you spend the
program**, the same figure the pull itself rolls against.

**None of this has been played.** It is green and unseen, like the phases
before it.
## 0.13.107

**The `extraction` template opens on the whole extraction kit**, which the
one it replaces could not: that capture predated the feature it is named for
and carried no `tools:` key at all, so it opened with the starter Salvage
Clamp alone and nothing researched.

**All four tools known, three installed and a forged carrier in the pack**,
with six downed programs from real kills spanning Ordinary to Prismatic plus
a boss — so the Tools screen, every yield preview and the extraction door
are one keypress from the opening frame rather than an hour of play away.

**It is held to that by a test**, `the_extraction_template_opens_on_the_whole
_kit`, the assertion the other three templates each already carry: a fixture
whose keys a format migration strips would still parse, still load, and still
open on nothing.

## 0.13.106

**Both settlement aid radii were dead by geometry, and are now fractions of region spacing rather than flat numbers.** Towns stand one per 256-tile region, so the garrison radius found a town near the anchor in 1.6% of worlds and route predation found one beside a trade lane in none of 2,000 — half a region and a quarter reach 39% and 18%.

**A route to your nearest market is safe by construction, and that is the design.** Its corridor is short and points away from every other town, so predation is a risk you take by hauling past somebody rather than by trading at all.

## 0.13.105

**The Compiler is where a program gets taken apart properly.** Standing one
anywhere makes an extraction quicker; every tier you upgrade it past the
first makes the same tool draw more out of the same program.

**A tool that reads routines instead of materials.** The Routine Reader —
taught by Cortex Hacking — reads a downed program for what it was running
and keeps one, favouring the earliest thing its species knows that you
don't. It teaches knowledge only: an exclusive routine still comes off a
program the one way it always has, by breaking down one you control.

**A downed program remembers what it was running.** A wild program carrying
a routine leaves that routine on the record, and the Reader offers it first.

**A sortie carries its kills home rather than teleporting them.** Programs
its squad downs ride back with it and arrive when it does.

**A trip can out-earn what you can carry, and the overflow is lost.** The
store refuses a delivery it has no room for and destroys nothing you were
already holding — but the programs it turned away are gone, and a long
sortie routinely downs more than the store's ten. Empty the store before
a squad comes home.

**None of this has been played.** It is green and unseen, like the two
phases before it.

## 0.13.104

**The compass gives a distance for every destination**, not only the ones
you have walked to. Reaching a place buys its name; how far off it is was
never something arriving taught you, and a bearing with no figure is a
direction to wander in rather than a trip you can plan.

**And it is a block in the map's top-right corner now**, under the threat
readout — an arrow, the name and the distance — instead of a line along the
map's bottom edge. The block sits over the map rather than beside it, so
picking a destination no longer costs the map any height.

## 0.13.103

**A destination and a bearing to it.** `u` opens a picker of the places the
run already knows about — the home base, every settlement recorded, every
Stack entrance — and the one you pick rides the zone map's bottom border
until you clear it.

**Two tiers, and the difference is what you have actually walked to.** A
place the engine has recorded gives a bearing and a generic noun: *a
settlement, south*. One the party has reached gives its name and a
distance: *Lowport, south, 219*.

**It surfaces what is recorded; it does not widen what gets recorded.** A
town four regions out stays invisible until the party walks near enough for
it to be materialized at all.

**Nests are not destinations**, and the compass is hidden underground and in
base space, where the party's `Position` is pinned and a live bearing would
be frozen while reading as live.

## 0.13.102

**Extraction tools are something you earn now.** Research teaches a tool,
you forge one from materials, and installing it burns the forged tool into a
slot. The Salvage Clamp you start with is no longer the only one you will
ever have.

**Two tools past the starter**, each behind the research node whose subject
it shares — a Component Stripper that pulls whole components out of a downed
process (Program Refactoring), and the Core Tap that draws the compiled core
out from under its shell (Deep Analysis).

**Tool slots grow with level**, to a ceiling of four.

**A new screen, `[T]` from the party menu.** One row per tool you know or
have installed, with the slot it sits in and how many you are carrying:
`[F]` forges, `[I]` installs, `[X]` pulls one back out.

**Pulling a tool does not hand the forged tool back** — what is in the slot
*is* the tool, the same rule an installed Routine Disk follows. You keep the
knowledge, so anything you have researched can be forged again, the starter
included.

## 0.13.101

**A `settlements` template opens the game standing on a town's doorstep**, so
the four standing bands, the aid page, dispatch and routes can be looked at
without walking 128 tiles to find a town first.

**Lowport is Allied, Tally Yard is Hostile and The Quiet Stack is Warm**, and
a Dispatch Relay stands beside the Home — raised by the crew, not written in.

**Both settlement specs are archived**, which is `INDEX.md`'s invariant; the
aid spec had been left listed as open and unmerged.

## 0.13.100

**An Allied town is worth something now, and the top of the standing ladder
stops being a plateau.** Three aid consequences, free while the band holds:

- **A friendly town keeps a detachment near your base**, softening GC
  Entropy Sweeps — ramping from Warm, and capped so that however many
  neighbours you win over, a sweep still lands for something.
- **An Allied town will spare you a program for the asking**, arriving at
  your anchor as base staff on a cooldown — labour for the crew, not a free
  companion, because progression here is still earned by fighting.
- **Its relay will carry you home, and carry you back out from yours** —
  `[T]` on the town page and on the Relay hub, for exactly the ticks the
  walk would have cost and none of the encounters.

**`[G]` asks a town for a program and `[T]` rides its relay**, both
uppercase, both on screens that already existed — no new screen ships with
this.

**The town page now says what the town is worth**, one line per aid it
actually offers, in words rather than in numbers.

**A save from 0.13.99 loads unchanged** — `save::SAVE_FORMAT_VERSION` stays
at 32, since everything new is additive behind `#[serde(default)]`.

Older releases: [CHANGELOG-0.13.md](CHANGELOG-0.13.md).
