//! UI is a pure view layer: it reads state, draws, and returns `UiAction`
//! intents. It never mutates game state — `Game::apply_action` dispatches.

pub mod hud;
pub mod legibility;
pub mod menu;
pub mod warren;

use crate::state::creatures::Job;
use macroquad_toolkit::grid::TilePos;

pub const LOGICAL_WIDTH: f32 = 1280.0;
pub const LOGICAL_HEIGHT: f32 = 720.0;

/// What a world click means right now.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UiMode {
    #[default]
    Inspect,
    /// Placing a ghost of this building kind (id into `buildings.json`).
    Build(String),
    /// Toggling dig designations on rock.
    Dig,
}

impl UiMode {
    /// Building is a one-shot map action; return to inspection after a valid
    /// placement so the next tap can select a building.
    pub fn after_successful_placement(self) -> Self {
        match self {
            Self::Build(_) => Self::Inspect,
            mode => mode,
        }
    }
}

/// The single non-modal management drawer that is open above the world.
/// Keeping this exclusive makes the map the default composition instead of
/// stacking every ledger around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudPanel {
    Food,
    Jobs,
    Build,
    Objective,
    Tutorial,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    StartWarren,
    /// Ask for confirmation before replacing an existing campaign save.
    RequestNewWarren,
    /// Close the new-warren confirmation without changing the save.
    CancelNewWarren,
    BackToMenu,
    /// Move one idle goblin into this job.
    Assign(Job),
    /// Move one goblin out of this job into the idle pool.
    Unassign(Job),
    AttractBeetle,
    AttractSalamander,
    AttractSlimeJanitor,
    AttractBatCourier,
    /// Breed a special creature (species id: "hobgoblin"/"overseer") at the
    /// Breeding Pit.
    Breed(String),
    ToggleShrineFeeding(TilePos),
    CycleStorageGood(TilePos),
    ActivateOutpost(TilePos),
    /// Rotate the outbound cargo fill order for an awakened worm route.
    CycleOutpostCargo(TilePos),
    /// Buy the one-time expanded cargo hold for an awakened worm route.
    UpgradeOutpost(TilePos),
    /// Buy the one-time expanded crew camp for an awakened worm route.
    UpgradeOutpostCrew(TilePos),
    /// Install the one-time survey rig for an awakened worm route.
    UpgradeOutpostSurvey(TilePos),
    UpgradeOutpostResonator(TilePos),
    /// Calibrate the one-time Charter-gated deep survey for an awakened route.
    UpgradeOutpostDeepSurvey(TilePos),
    /// Install the one-time Relay-gated Signal Cache on an awakened route.
    UpgradeOutpostSignalCache(TilePos),
    /// Install the one-time Convoy-gated Worm Road Waypoint.
    UpgradeOutpostWaypoint(TilePos),
    /// Cycle the number of new scouts sent on an awakened worm route.
    CycleOutpostCrew(TilePos),
    /// Pause or resume remote scouting without closing the worm route.
    ToggleOutpostExpedition(TilePos),
    /// Toggle automatic cargo-only returns when an awakened hold is full.
    ToggleOutpostAutoReturn(TilePos),
    /// Toggle automatic food-only resupply for an awakened remote crew.
    ToggleOutpostAutoResupply(TilePos),
    /// Toggle automatic standard outbound loading for an awakened route.
    ToggleOutpostAutoLoad(TilePos),
    TransitToOutpost(TilePos),
    TransitToShrine(TilePos),
    /// Return an outpost's cargo while leaving its remote crew in place.
    TransitCargoToShrine(TilePos),
    DismissVictory,
    DismissFactory,
    DismissWorm,
    SkipTutorial,
    /// Toggle a tool mode (clicking the active mode returns to Inspect).
    SetMode(UiMode),
    /// Open or close one of the compact management drawers above the map.
    ToggleHudPanel(HudPanel),
    /// Open or close the post-awakening route ledger.
    ToggleRoutes,
    /// Cycle the global automatic route policy order in the route ledger.
    CycleAutoRoutePriority,
    /// Select a building from a HUD shortcut such as the route ledger.
    SelectBuilding(TilePos),
    /// Close the expanded compact inspection sheet.
    ClearSelection,
    /// The player clicked this world tile with the active tool.
    WorldClick(TilePos),
    /// Queue an equipment craft (item id) at the blacksmith at this tile.
    QueueOrder(TilePos, String),
    Save,
    /// Ask for confirmation before replacing the active Warren with a save.
    RequestLoad,
    /// Close the active-run load confirmation without loading.
    CancelLoad,
    Load,
    /// Open/close the settings panel on the title menu.
    ToggleSettings,
    ToggleFullscreen,
    /// Open/close the revisitable warren field guide.
    ToggleHelp,
    /// Open/close the recent-events view from the field guide.
    ToggleEventLog,
    /// Review an older page of the bounded recent-event history.
    EventLogOlder,
    /// Return toward the newest page of the bounded recent-event history.
    EventLogNewer,
    /// Pause or resume the fixed-timestep simulation while leaving the HUD
    /// and camera interactive.
    TogglePause,
    /// Nudge the sound volume by this many 10% steps.
    AdjustVolume(i8),
    /// Zoom the warren camera around the screen centre.
    ZoomCamera(i8),
    ExitGame,
}

/// One frame of HUD output.
pub struct HudFrame {
    pub actions: Vec<UiAction>,
    /// True when the pointer is over HUD chrome — world clicks should be
    /// ignored while true.
    pub pointer_over_ui: bool,
}
