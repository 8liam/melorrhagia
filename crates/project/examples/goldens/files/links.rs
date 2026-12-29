//! What controllers do to projects.

use std::error::Error;
use std::fmt::Write as _;

use serde::Serialize;
use serde_json::json;
use studio_core::{AutomationTarget, EffectSlot, LinkTarget, Project};
use studio_plugin::{ParamDescriptor, ProcessSetup, ProcessorConfig, ProcessorId, Registry};
use studio_project::{link_current, link_edit, link_plain};

use crate::random::Random;

const LINK_CASES: usize = 2000;

#[derive(Serialize)]
pub struct Link {
    demo: usize,
    target: String,
    /// The processor whose parameter it is, empty for none.
    processor: String,
    position: f64,
    to: String,
}

/// Every kind of link target at random positions.
pub fn links(demos: &[Project], random: &mut Random) -> Result<Vec<Link>, Box<dyn Error>> {
    let registry = Registry::with_builtins();
    let mut links = Vec::new();
    for _ in 0..LINK_CASES {
        let demo = random.below(demos.len());
        let project = &demos[demo];
        let channel = &project.channels[random.below(project.channels.len())];
        let track = random.below(project.mixer.tracks.len() + 1);
        let to = random.below(4);
        let slots: Vec<&EffectSlot> = project
            .mixer
            .tracks
            .iter()
            .flat_map(|track| &track.effects)
            .collect();
        let slot = slots[random.below(slots.len())];
        let mut processor = String::new();
        let target = match random.below(8) {
            0 => {
                json!({"Channel": {"channel": channel.id, "param": random.pick(&["Volume", "Pan"])}})
            }
            1 => json!({"MixerTrack": {"track": track, "param": random.pick(&["Volume", "Pan"])}}),
            2 => json!({"SendLevel": {"track": track, "to": to}}),
            3 => json!({"MixerSend": {"track": track, "to": to}}),
            4 => {
                json!({"EffectSlot": {"slot": slot.id, "param": random.pick(&["Enabled", "Mix"])}})
            }
            5 => json!("Tempo"),
            6 => json!({"Transport": random.pick(&["Play", "Stop", "Record"])}),
            _ => {
                let (owner, id) = match channel.processor() {
                    Some(config) if random.flag() => {
                        (json!({"Channel": channel.id}), &config.processor)
                    }
                    _ => (json!({"Effect": slot.id}), &slot.processor.processor),
                };
                id.as_str().clone_into(&mut processor);
                let params = params_of(&registry, id)?;
                let param = params[random.below(params.len())].id;
                json!({"Processor": {"owner": owner, "param": param}})
            }
        };
        let Ok(parsed) = serde_json::from_value::<LinkTarget>(target.clone()) else {
            return Err(format!("no link target: {target}").into());
        };
        let param = if processor.is_empty() {
            None
        } else {
            let LinkTarget::Value(AutomationTarget::Processor { param, .. }) = parsed else {
                return Err("not a parameter".into());
            };
            params_of(&registry, &ProcessorId::new(processor.as_str()))?
                .into_iter()
                .find(|known| known.id == param)
        };
        let position = f64::from(random.within(-0.2, 1.2));
        let bits = |value: Option<f64>| {
            value.map_or_else(|| "none".to_owned(), |v| format!("{:016x}", v.to_bits()))
        };
        let mut to = format!(
            "{} {}",
            bits(link_plain(project, parsed, param.as_ref())),
            bits(link_current(project, parsed, param.as_ref()))
        );
        if let Some((edit, plain)) = link_edit(project, parsed, position, param.as_ref()) {
            write!(
                to,
                " {} {}",
                bits(Some(plain)),
                serde_json::to_string(&edit)?
            )?;
        }
        links.push(Link {
            demo,
            target: serde_json::to_string(&parsed)?,
            processor,
            position,
            to,
        });
    }
    Ok(links)
}

fn params_of(
    registry: &Registry,
    id: &ProcessorId,
) -> Result<Vec<ParamDescriptor>, Box<dyn Error>> {
    let setup = ProcessSetup {
        sample_rate: 48_000,
        max_block_frames: 64,
    };
    let instance = registry.instantiate(&ProcessorConfig::new(id.clone()), &setup)?;
    Ok(instance.controller.params().to_vec())
}
