//! Plugins that look installed, so the pictures do not depend on what the
//! computer has.

use studio_host_common::{PluginDescriptor, PluginFormat, PluginKind};
use studio_hosting::{CatalogEntry, PluginCatalog};

const PLUGINS: [(PluginFormat, &str, &str, PluginKind, &str); 5] = [
    (
        PluginFormat::Clap,
        "Artery",
        "Haema Audio",
        PluginKind::Instrument,
        "Synth",
    ),
    (
        PluginFormat::Clap,
        "Capillary",
        "Haema Audio",
        PluginKind::Effect,
        "Delay",
    ),
    (
        PluginFormat::Vst3,
        "Plasma",
        "Serum and Sons",
        PluginKind::Instrument,
        "Sampler",
    ),
    (
        PluginFormat::Vst3,
        "Ventricle",
        "Serum and Sons",
        PluginKind::Effect,
        "Compressor",
    ),
    (
        PluginFormat::Vst3,
        "Tourniquet",
        "",
        PluginKind::Effect,
        "Limiter",
    ),
];
const BROKEN: &str = "/Plugins/Embolism.vst3";
const REASON: &str = "the plugin crashed while it was scanned";

/// Five plugins and one that could not be scanned.
pub(super) fn catalog() -> PluginCatalog {
    let found = PLUGINS
        .into_iter()
        .map(|(format, name, vendor, kind, category)| CatalogEntry {
            format,
            path: format!("/Plugins/{name}").into(),
            modified: 0,
            result: Ok(vec![PluginDescriptor {
                format,
                format_id: name.to_lowercase(),
                name: name.to_owned(),
                vendor: vendor.to_owned(),
                version: String::new(),
                kind,
                category: category.to_owned(),
                path: format!("/Plugins/{name}").into(),
            }]),
        });
    let broken = CatalogEntry {
        format: PluginFormat::Vst3,
        path: BROKEN.into(),
        modified: 0,
        result: Err(REASON.to_owned()),
    };
    PluginCatalog {
        entries: found.chain([broken]).collect(),
    }
}
