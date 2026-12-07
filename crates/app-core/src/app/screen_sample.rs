//! One sample state per screen that holds data, for the tests and the gui's
//! census to `enter`, so neither keeps its own copy and a new `ScreenState`
//! variant is named in one place.

use crate::{
    App, DepotFilterScreen, Entity, Game, MachineRecipeScreen, Mode, RigToolScreen, ScreenState,
    SiphonScreen, SpliceRigScreen, screen,
};
use feral_processes_engine::items::ItemId;
use feral_processes_engine::views::{DepotFilterView, MachineRecipeView, RigToolView};

/// The state a screen that holds data opens with, drawn from the fresh run
/// `game` where it can be. Entities are `PLACEHOLDER`s: a painter reads the
/// view, not the entity. `None` for a mode whose row holds nothing.
#[doc(hidden)]
pub fn sample_state(mode: Mode, game: &Game) -> Option<ScreenState> {
    let recipe = |pending| {
        ScreenState::MachineRecipe(MachineRecipeScreen {
            machine: Entity::PLACEHOLDER,
            view: MachineRecipeView {
                tile: (1, 1),
                name: "machine".into(),
                current: None,
                held: 0,
                rows: Vec::new(),
            },
            pending,
        })
    };
    Some(match mode {
        Mode::RigTool => ScreenState::RigTool(RigToolScreen {
            rig: Entity::PLACEHOLDER,
            view: RigToolView {
                tile: (1, 1),
                name: "rig".into(),
                installed: None,
                candidates: Vec::new(),
                built_in: false,
            },
        }),
        Mode::DepotFilter => ScreenState::DepotFilter(DepotFilterScreen {
            depot: Entity::PLACEHOLDER,
            view: DepotFilterView {
                tile: (1, 1),
                room: 3,
                rows: Vec::new(),
            },
        }),
        Mode::MachineRecipe => recipe(None),
        Mode::MachineRecipeConfirm => recipe(Some(ItemId::from("core_fragment"))),
        Mode::SpliceRig => ScreenState::SpliceRig(SpliceRigScreen {
            view: game.implant_view(),
            confirm: None,
        }),
        Mode::Siphon => ScreenState::Siphon(SiphonScreen {
            siphon: Entity::PLACEHOLDER,
        }),
        _ => return None,
    })
}

impl App {
    /// Opens `mode` the way a test or a gui fixture should: `go` for a screen
    /// that holds nothing, `enter` with its sample for one that does.
    #[doc(hidden)]
    pub fn open_for_test(&mut self, mode: Mode) {
        if !screen(mode).holds_state {
            self.set_mode_for_test(mode);
            return;
        }
        let game = self
            .run
            .as_ref()
            .map(|run| &run.game)
            .expect("a screen that holds data is sampled from a run");
        let state = sample_state(mode, game).expect("every held mode has a sample");
        self.enter(state);
    }
}
