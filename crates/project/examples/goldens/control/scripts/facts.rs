//! The ids in a project that commands can name.

use studio_core::Project;

/// What is in the project that a script is at, for commands that name real things.
#[derive(Default)]
pub(super) struct Facts {
    /// Channels with the id of their processor, empty for samplers and the rest.
    pub(super) channels: Vec<(u64, String)>,
    pub(super) effects: Vec<(u64, String)>,
    pub(super) patterns: Vec<u64>,
    pub(super) tracks: Vec<u64>,
    /// Clips and whether each plays audio.
    pub(super) clips: Vec<(u64, bool)>,
    pub(super) notes: Vec<u64>,
    pub(super) automation: Vec<u64>,
    pub(super) controllers: Vec<(u64, bool)>,
    pub(super) markers: Vec<u64>,
    pub(super) samples: Vec<u64>,
    pub(super) takes: bool,
}

impl Facts {
    pub(super) fn of(project: &Project) -> Self {
        let clips = &project.playlist.clips;
        Self {
            channels: project
                .channels
                .iter()
                .map(|channel| {
                    let id = channel
                        .processor()
                        .map(|config| config.processor.as_str().to_owned());
                    (channel.id.0.into(), id.unwrap_or_default())
                })
                .collect(),
            effects: project
                .mixer
                .tracks
                .iter()
                .flat_map(|track| &track.effects)
                .map(|slot| (slot.id.0, slot.processor.processor.as_str().to_owned()))
                .collect(),
            patterns: project
                .patterns
                .iter()
                .map(|item| item.id.0.into())
                .collect(),
            tracks: project
                .playlist
                .tracks
                .iter()
                .map(|item| item.id.0.into())
                .collect(),
            clips: clips
                .iter()
                .map(|clip| {
                    (
                        clip.id.0,
                        matches!(clip.source, studio_core::ClipSource::Audio { .. }),
                    )
                })
                .collect(),
            notes: project
                .patterns
                .iter()
                .flat_map(|pattern| &pattern.lanes)
                .flat_map(|lane| &lane.notes)
                .map(|note| note.id.0)
                .collect(),
            automation: project
                .automation
                .iter()
                .map(|item| item.id.0.into())
                .collect(),
            controllers: project
                .controllers
                .iter()
                .map(|item| (item.id.0.into(), item.as_peak().is_some()))
                .collect(),
            markers: project
                .playlist
                .markers
                .iter()
                .map(|item| item.id.0)
                .collect(),
            takes: !project.takes.is_empty(),
            samples: project.samples.iter().map(|item| item.id.0).collect(),
        }
    }
}
