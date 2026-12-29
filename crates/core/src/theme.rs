//! The app's color theme as the user picks it. The palettes live in studio-ui.

use serde::{Deserialize, Serialize};

/// A theme the user can pick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeChoice {
    /// A black room where everything dried except what is alive.
    #[default]
    #[serde(alias = "dark")]
    Clot,
    /// Dark red ink on warm off-white cloth.
    #[serde(alias = "light")]
    Gauze,
    /// Raw meat red, with marks lighter or darker than it.
    #[serde(alias = "classic")]
    Flesh,
    /// Deep wine and purple black.
    #[serde(alias = "lagoon")]
    Vein,
    /// Clot or Gauze, whichever the operating system uses now.
    System,
}

impl ThemeChoice {
    /// Every choice, in menu order.
    pub const ALL: [Self; 5] = [
        Self::Clot,
        Self::Gauze,
        Self::Flesh,
        Self::Vein,
        Self::System,
    ];
}

/// How much of the blood in the interface moves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bleeding {
    /// Nothing moves.
    Dry,
    /// Slow drips from the playhead and the meters.
    Seep,
    /// Pulses on the beat, runs down the panels and spatter when the master
    /// clips.
    #[default]
    Hemorrhage,
}

impl Bleeding {
    /// Every choice, in menu order.
    pub const ALL: [Self; 3] = [Self::Dry, Self::Seep, Self::Hemorrhage];
}
