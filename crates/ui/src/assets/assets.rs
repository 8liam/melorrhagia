//! Asset source that puts the icons drawn in blood before the component bundle.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

use super::config::BLOOD_ICONS;

/// Pass to `application().with_assets(..)` so every icon the app draws resolves.
#[derive(Clone, Copy, Debug, Default)]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match BLOOD_ICONS.iter().find(|(name, _)| *name == path) {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(bytes))),
            None => gpui::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = gpui::assets::Assets.list(path)?;
        let ours = BLOOD_ICONS.iter().map(|(name, _)| *name);
        paths.extend(ours.filter(|name| name.starts_with(path)).map(Into::into));
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
