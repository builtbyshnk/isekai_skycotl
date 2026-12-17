use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString, assets::AllAssets};

const SKY_AVATAR_ICON_PNG: &[u8] = include_bytes!("../assets/images/sky-avatar-icon.png");
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icons/icon.png");

pub struct IsekaiAssets;

impl AssetSource for IsekaiAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match path {
            "" => Ok(None),
            "images/sky-avatar-icon.png" => Ok(Some(Cow::Borrowed(SKY_AVATAR_ICON_PNG))),
            "images/app-icon.png" => Ok(Some(Cow::Borrowed(APP_ICON_PNG))),
            _ => AllAssets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut items = AllAssets.list(path)?;
        for extra in ["images/sky-avatar-icon.png", "images/app-icon.png"] {
            if extra.starts_with(path) {
                items.push(extra.into());
            }
        }
        Ok(items)
    }
}
