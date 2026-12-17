use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString, assets::AllAssets};

const SKY_AVATAR_ICON_PNG: &[u8] = include_bytes!("../assets/images/sky-avatar-icon.png");
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icons/icon.png");

const BUNDLED_FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/Lexend.ttf"),
    include_bytes!("../assets/fonts/Inter.ttf"),
    include_bytes!("../assets/fonts/Montserrat.ttf"),
    include_bytes!("../assets/fonts/Nunito.ttf"),
    include_bytes!("../assets/fonts/Outfit.ttf"),
    include_bytes!("../assets/fonts/WorkSans.ttf"),
    include_bytes!("../assets/fonts/SourceSans3.ttf"),
];

pub fn register_bundled_fonts(cx: &gpui_kit::App) {
    let fonts = BUNDLED_FONTS
        .iter()
        .map(|bytes| Cow::Borrowed(*bytes))
        .collect();
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        eprintln!("Failed to register bundled fonts: {err}");
    }
}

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
