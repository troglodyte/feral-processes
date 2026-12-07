//! The game menu: settings, and save and quit, in one hub. Esc on the map
//! opens it, and `[O]` on the main menu does too, without the Save & quit
//! page since there is no run to leave.
//!
//! Every setting lives in `App::profile` and is written to `profile.ron` the
//! moment it changes; the renderer only reads it.

use crate::run::game_of_mut;
use crate::*;

/// Percentage points one Left/Right press moves the volume.
const VOLUME_STEP: i16 = 10;
/// Where a full volume sits, and what the profile's integer is clamped to.
const VOLUME_MAX: i16 = 100;

const GAMEPLAY: FixedPage = FixedPage {
    title: "Gameplay",
    tabs: &[HubTab::new("Gameplay", Mode::GameplayOptions)],
};
const AUDIO: FixedPage = FixedPage {
    title: "Audio",
    tabs: &[HubTab::new("Audio", Mode::AudioOptions)],
};
const GRAPHICS: FixedPage = FixedPage {
    title: "Graphics",
    tabs: &[HubTab::new("Graphics", Mode::GraphicsOptions)],
};
const SPRITES: FixedPage = FixedPage {
    title: "Sprites",
    tabs: &[HubTab::new("Sprites", Mode::SpriteOptions)],
};
const MANUAL: FixedPage = FixedPage {
    title: "Manual",
    tabs: &[HubTab::new("Manual", Mode::ManualOptions)],
};
const SAVE_AND_QUIT: FixedPage = FixedPage {
    title: "Save & quit",
    tabs: &[HubTab::new("Save & quit", Mode::QuitRunConfirm)],
};

pub(crate) struct GameMenu;

impl HubKind for GameMenu {
    fn title(&self) -> &'static str {
        "GAME MENU"
    }

    /// The Save & quit page exists only while there is a run to save.
    fn pages(&self, app: &App) -> Vec<HubPage> {
        let mut pages = vec![&GAMEPLAY, &AUDIO, &GRAPHICS, &SPRITES, &MANUAL];
        if app.game_menu_in_run {
            pages.push(&SAVE_AND_QUIT);
        }
        pages.into_iter().map(FixedPage::page).collect()
    }

    /// A remembered Save & quit page would not exist when the menu is next
    /// opened from the main menu.
    fn remembers(&self) -> bool {
        false
    }

    /// The Save & quit page's keys change while its yes/no is up, which a
    /// per-mode keybar cannot see.
    fn extra_keys(&self, app: &App) -> Vec<(&'static str, &'static str)> {
        match (app.mode(), app.hub_on_rail, app.quit_unsaved_pending) {
            (Mode::QuitRunConfirm, false, true) => vec![("y", "quit"), ("n", "stay")],
            (Mode::QuitRunConfirm, false, false) => vec![("Enter", "pick")],
            (Mode::SpriteOptions | Mode::ManualOptions, true, _) => vec![("Enter", "open")],
            _ => Vec::new(),
        }
    }

    /// Enter or Right on the Sprites or Manual rail entry opens its screen,
    /// instead of stepping onto a page with nothing to select.
    fn key(&self, app: &mut App, key: GameKey) -> bool {
        if !app.hub_on_rail || !matches!(key, GameKey::Enter | GameKey::Right) {
            return false;
        }
        match app.mode() {
            Mode::SpriteOptions => app.open_sprite_forge(),
            Mode::ManualOptions => app.open_manual(),
            _ => return false,
        }
        true
    }

    /// Back to wherever the menu was opened from.
    fn leave(&self, app: &mut App) {
        app.go(if app.game_menu_in_run {
            Mode::Playing
        } else {
            Mode::MainMenu
        });
    }
}

impl App {
    /// The manual's only door. `menu_origin` makes `close_screen` return to
    /// the Manual page, the way `open_sprite_forge` does for its picker.
    pub(crate) fn open_manual(&mut self) {
        self.menu_origin = Some(Mode::ManualOptions);
        self.go(Mode::Help);
    }

    /// Opens the menu, remembering whether a run is behind it. Recorded here
    /// rather than read off `game`, because `leave_arena` returns to the main
    /// menu with the arena's game still in place — a Save page there would
    /// write the arena fight over the player's real save.
    pub(crate) fn open_game_menu(&mut self, in_run: bool) {
        self.game_menu_in_run = in_run;
        self.open_hub(Hub::GameMenu);
    }

    /// Whether the Save & quit page is asking "quit without saving?".
    pub fn quit_unsaved_pending(&self) -> bool {
        self.quit_unsaved_pending
    }

    /// The rows of the settings page now showing.
    pub fn option_rows(&self) -> Vec<OptionRow> {
        let toggle = |key, label: &str, on| OptionRow {
            key,
            label: label.to_string(),
            value: on_off(on),
            kind: OptionKind::Toggle,
        };
        match self.mode() {
            Mode::AudioOptions => vec![OptionRow {
                key: OptionKey::Volume,
                label: "Volume".to_string(),
                value: format!("{}%", self.profile.volume_percent.min(100)),
                kind: OptionKind::Level,
            }],
            Mode::GraphicsOptions => vec![
                toggle(OptionKey::Effects, "Visual effects", self.profile.effects),
                toggle(
                    OptionKey::PerfOverlay,
                    "Frame timings",
                    self.profile.perf_overlay,
                ),
            ],
            Mode::GameplayOptions => vec![
                toggle(
                    OptionKey::TacticalBattles,
                    "Tactical surface battles",
                    self.profile.tactical_battles,
                ),
                toggle(
                    OptionKey::Guidance,
                    "Guidance messages",
                    self.profile.ftue.enabled,
                ),
                OptionRow {
                    key: OptionKey::ShowAllAgain,
                    label: "Show every guidance message again".to_string(),
                    value: String::new(),
                    kind: OptionKind::Action,
                },
            ],
            _ => Vec::new(),
        }
    }

    /// Whether the cursor is on a row Left/Right adjust. The hub's nav
    /// leaves those arrows to the screen only then, so Left still reaches
    /// the rail from a toggle.
    pub(crate) fn on_level_row(&self) -> bool {
        self.option_rows()
            .get(self.menu_selected)
            .is_some_and(|r| r.kind == OptionKind::Level)
    }

    pub(crate) fn handle_options_key(&mut self, key: GameKey) {
        let rows = self.option_rows();
        let Some(row) = rows.get(self.menu_selected) else {
            return;
        };
        match (key, row.kind) {
            (GameKey::Enter, OptionKind::Toggle | OptionKind::Action) => {
                self.toggle_option(row.key)
            }
            (GameKey::Left, OptionKind::Level) => self.step_volume(-VOLUME_STEP),
            (GameKey::Right, OptionKind::Level) => self.step_volume(VOLUME_STEP),
            _ => {
                self.scroll(key, rows.len());
            }
        }
    }

    /// Flips one toggle.
    fn toggle_option(&mut self, key: OptionKey) {
        match key {
            OptionKey::TacticalBattles => {
                self.profile.tactical_battles = !self.profile.tactical_battles;
            }
            OptionKey::Guidance => {
                let on = !self.profile.ftue.enabled;
                self.change_guidance(|g| g.set_guidance(on), |f| f.enabled = on);
                return;
            }
            OptionKey::ShowAllAgain => {
                self.change_guidance(Game::reset_guidance, |f| *f = Default::default());
                return;
            }
            OptionKey::Effects => self.profile.effects = !self.profile.effects,
            OptionKey::PerfOverlay => self.profile.perf_overlay = !self.profile.perf_overlay,
            // A Level row: `handle_options_key` sends Enter on it nowhere.
            OptionKey::Volume => return,
        }
        self.commit_settings();
    }

    /// Edits the FTUE guidance settings and writes them out.
    ///
    /// Two homes, because `Profile::ftue` is deliberately not in
    /// `keep_settings_from`: during a run the engine's copy is the truth and
    /// every flush copies it over this one, so an edit made only here would
    /// be reverted by the next earn. In a run the edit goes to the engine
    /// and `flush_profile_writes` brings it back and saves. Out of a run
    /// (the main menu, where an arena's leftover `game` is not the run)
    /// there is no engine copy to honour: edit the file's copy and save, and
    /// the next run installs it.
    fn change_guidance(
        &mut self,
        in_run: impl FnOnce(&mut Game),
        out_of_run: impl FnOnce(&mut feral_processes_engine::ftue::FtueGuidance),
    ) {
        match game_of_mut(&mut self.run) {
            Some(game) if self.game_menu_in_run => {
                in_run(game);
                self.flush_profile_writes();
            }
            _ => {
                out_of_run(&mut self.profile.ftue);
                if let Err(e) = self.profile.save(&self.profile_path) {
                    self.status_line = Some(format!("Could not write profile: {e}"));
                }
            }
        }
    }

    fn step_volume(&mut self, delta: i16) {
        let now = i16::from(self.profile.volume_percent.min(100));
        self.profile.volume_percent = (now + delta).clamp(0, VOLUME_MAX) as u8;
        self.commit_settings();
    }

    /// The one write path for a setting: the in-memory value is already
    /// changed and stays changed whatever the disk says, and `profile.ron`
    /// is written at once — nothing downstream is going to save it, and a
    /// setting that forgets itself on quit is indistinguishable from one
    /// that does not work. A failed write costs the setting's persistence
    /// and nothing else.
    fn commit_settings(&mut self) {
        if let Some(game) = game_of_mut(&mut self.run) {
            game.set_tactical_battles(self.profile.tactical_battles);
        }
        if let Err(e) = self.profile.save(&self.profile_path) {
            self.status_line = Some(format!("Could not write profile: {e}"));
        }
    }

    /// The Save & quit page: three rows, or the yes/no that follows the
    /// third.
    pub(crate) fn handle_quit_run_confirm_key(&mut self, key: GameKey) {
        if self.quit_unsaved_pending {
            self.answer_quit_unsaved(key);
            return;
        }
        let Some(picked) = self.selected_index(key, 3) else {
            return;
        };
        match picked {
            0 => {
                self.save_game();
            }
            // A failed save holds the player here with the error still on
            // screen rather than leaving anyway. Quitting after being asked
            // to save first, and dropping the run regardless, is the one
            // outcome this page exists to prevent.
            1 => {
                if self.save_game() {
                    self.leave_run();
                }
            }
            _ => {
                self.quit_unsaved_pending = true;
                // On "No", so a held Enter cannot answer it.
                self.menu_selected = 1;
            }
        }
    }

    fn answer_quit_unsaved(&mut self, key: GameKey) {
        if matches!(key, GameKey::Esc | GameKey::Left) {
            self.quit_unsaved_pending = false;
            return;
        }
        match self.yes_no(key) {
            Some(true) => self.leave_run(),
            Some(false) => self.quit_unsaved_pending = false,
            None => {}
        }
    }
}

fn on_off(value: bool) -> String {
    if value { "On" } else { "Off" }.to_string()
}
