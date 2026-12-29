//! A wired chain for each of the two Weave processors. A new one only passes audio or plays one synth.

use std::error::Error;

use crate::audio::{Play, Timed};
use studio_plugin::builtin::{
    COMPRESSOR_ID, DELAY_ID, SYNTH_ID, TRANSIENT_ID, WEAVE_ID, WEAVE_SYNTH_ID,
};
use studio_plugin::chain::{CableEnds, Chain, MacroCurve, MacroLink, NodeId, NodeKind, Port};
use studio_plugin::{ParamId, ProcessorConfig, ProcessorId};

const CORNER: [f32; 2] = [0.0; 2];

fn node(id: &str, params: &[(u32, f64)]) -> ProcessorConfig {
    let mut config = ProcessorConfig::new(ProcessorId::new(id));
    for &(param, value) in params {
        config.state.set_param(ParamId(param), Some(value));
    }
    config
}

/// The chain a chain processor plays in its extra case, or `None` for any other processor.
pub fn wired(id: &str) -> Result<Option<Chain>, Box<dyn Error>> {
    Ok(match id {
        WEAVE_ID => Some(effects()?),
        WEAVE_SYNTH_ID => Some(instruments()?),
        _ => None,
    })
}

/// Macro, output and mix moves while it plays.
pub fn moves() -> Vec<Timed> {
    [
        (500, 0, 0.7),
        (6_100, 1, 0.4),
        (9_990, 0, 0.1),
        (12_000, 8, -4.0),
        (17_500, 9, 0.6),
    ]
    .map(|(at, id, value)| Timed {
        at,
        play: Play::Param { id, value },
    })
    .into()
}

/// A late compressor keyed by the sidechain, into a half wet delay and past it, next to a gain that
/// a macro moves.
fn effects() -> Result<Chain, Box<dyn Error>> {
    let mut chain = Chain::empty();
    let squash = chain.add_plugin(
        node(COMPRESSOR_ID, &[(0, -30.0), (6, 5.0), (7, 1.0)]),
        CORNER,
    )?;
    let echo = chain.add_plugin(node(DELAY_ID, &[(0, 60.0)]), CORNER)?;
    let gain = chain.add_plugin(node(TRANSIENT_ID, &[]), CORNER)?;
    let off = chain.add_plugin(node(DELAY_ID, &[]), CORNER)?;
    chain.set_plugin(echo, Some(0.6), None)?;
    chain.set_plugin(off, None, Some(false))?;
    for (from, to, level) in [
        (NodeId::INPUT, squash, -3.0),
        (squash, echo, 0.0),
        (squash, NodeId::OUTPUT, -9.0),
        (echo, NodeId::OUTPUT, 0.0),
        (NodeId::INPUT, gain, 0.0),
        (gain, off, 0.0),
        (off, NodeId::OUTPUT, -6.0),
    ] {
        chain.connect(CableEnds::audio(from, to), level)?;
    }
    let key = CableEnds::new(NodeId::INPUT, Port::Sidechain, squash, Port::Sidechain);
    chain.connect(key, 2.0)?;
    for (knob, node, param, min, max, curve) in [
        (0, gain, 3, 0.2, 0.8, MacroCurve::Smooth),
        (1, echo, 1, 0.1, 0.9, MacroCurve::SlowStart),
    ] {
        chain.link_macro(MacroLink {
            knob,
            node,
            param: ParamId(param),
            min,
            max,
            curve,
        })?;
    }
    Ok(chain)
}

/// Two synths, one behind a key filter and one into a late compressor.
fn instruments() -> Result<Chain, Box<dyn Error>> {
    let mut chain = Chain::empty();
    let keys = chain.free_id();
    let kind = NodeKind::Keys {
        low: 0,
        high: 59,
        transpose: 12,
    };
    chain.insert(keys, kind, CORNER)?;
    let high = chain.add_plugin(node(SYNTH_ID, &[(0, 1.0)]), CORNER)?;
    let low = chain.add_plugin(node(SYNTH_ID, &[(0, 2.0)]), CORNER)?;
    let squash = chain.add_plugin(node(COMPRESSOR_ID, &[(6, 8.0)]), CORNER)?;
    for (from, to) in [
        (NodeId::INPUT, keys),
        (keys, high),
        (NodeId::INPUT, low),
        (keys, NodeId::OUTPUT),
    ] {
        chain.connect(CableEnds::notes(from, to), 0.0)?;
    }
    for (from, to, level) in [
        (high, NodeId::OUTPUT, -4.0),
        (low, squash, 0.0),
        (squash, NodeId::OUTPUT, 1.5),
    ] {
        chain.connect(CableEnds::audio(from, to), level)?;
    }
    chain.link_macro(MacroLink {
        knob: 0,
        node: low,
        param: ParamId(5),
        min: 0.9,
        max: 0.3,
        curve: MacroCurve::FastStart,
    })?;
    Ok(chain)
}
