use gpui_kit::{
    App, Hsla, Rgba, WindowAppearance,
    component::{Theme, ThemeMode},
    px,
};

use crate::domain::settings::{AccentColor, AppSettings, AppThemeMode};

#[derive(Debug, Clone, Copy)]
pub struct AccentPalette {
    pub swatch: Hsla,
    pub light_primary: Hsla,
    pub light_primary_fg: Hsla,
    pub light_ring: Hsla,
    pub light_sidebar_primary: Hsla,
    pub light_sidebar_primary_fg: Hsla,
    pub dark_primary: Hsla,
    pub dark_primary_fg: Hsla,
    pub dark_ring: Hsla,
    pub dark_sidebar_primary: Hsla,
    pub dark_sidebar_primary_fg: Hsla,
}

#[derive(Debug, Clone, Copy)]
pub struct SemanticExtraColors {
    pub card: Hsla,
    pub card_foreground: Hsla,
    pub page_background: Hsla,
    pub calendar_poppy: Hsla,
    pub calendar_teal: Hsla,
    pub calendar_violet: Hsla,
    pub calendar_poppy_fg: Hsla,
    pub calendar_teal_fg: Hsla,
    pub calendar_violet_fg: Hsla,
    pub sidebar_primary: Hsla,
    pub sidebar_primary_fg: Hsla,
}

/// Converts CSS OKLCH `(l, c, h_deg, alpha)` into GPUI `Hsla`.
pub fn oklch(l: f32, c: f32, h_deg: f32, alpha: f32) -> Hsla {
    let h_rad = h_deg.to_radians();
    let a = c * h_rad.cos();
    let b = c * h_rad.sin();

    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;

    let l3 = l_ * l_ * l_;
    let m3 = m_ * m_ * m_;
    let s3 = s_ * s_ * s_;

    let r_lin = 4.076_741_7 * l3 - 3.307_711_6 * m3 + 0.230_969_94 * s3;
    let g_lin = -1.268_438 * l3 + 2.609_757_4 * m3 - 0.341_319_38 * s3;
    let b_lin = -0.004_196_086_3 * l3 - 0.703_418_6 * m3 + 1.707_614_7 * s3;

    let to_srgb = |x: f32| -> f32 {
        let clamped = x.clamp(0.0, 1.0);
        if clamped <= 0.003_130_8 {
            12.92 * clamped
        } else {
            1.055 * clamped.powf(1.0 / 2.4) - 0.055
        }
    };

    Hsla::from(Rgba {
        r: to_srgb(r_lin),
        g: to_srgb(g_lin),
        b: to_srgb(b_lin),
        a: alpha.clamp(0.0, 1.0),
    })
}

pub fn accent_palette(accent: AccentColor) -> AccentPalette {
    match accent {
        AccentColor::Mira => AccentPalette {
            swatch: oklch(0.511, 0.096, 186.391, 1.0),
            light_primary: oklch(0.511, 0.096, 186.391, 1.0),
            light_primary_fg: oklch(0.984, 0.014, 180.72, 1.0),
            light_ring: oklch(0.737, 0.021, 106.9, 1.0),
            light_sidebar_primary: oklch(0.6, 0.118, 184.704, 1.0),
            light_sidebar_primary_fg: oklch(0.984, 0.014, 180.72, 1.0),
            dark_primary: oklch(0.437, 0.078, 188.216, 1.0),
            dark_primary_fg: oklch(0.984, 0.014, 180.72, 1.0),
            dark_ring: oklch(0.58, 0.031, 107.3, 1.0),
            dark_sidebar_primary: oklch(0.704, 0.14, 182.503, 1.0),
            dark_sidebar_primary_fg: oklch(0.277, 0.046, 192.524, 1.0),
        },
        AccentColor::Blue => AccentPalette {
            swatch: oklch(0.55, 0.19, 259.0, 1.0),
            light_primary: oklch(0.55, 0.19, 259.0, 1.0),
            light_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            light_ring: oklch(0.68, 0.13, 255.0, 1.0),
            light_sidebar_primary: oklch(0.6, 0.18, 257.0, 1.0),
            light_sidebar_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            dark_primary: oklch(0.62, 0.2, 258.0, 1.0),
            dark_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            dark_ring: oklch(0.57, 0.16, 258.0, 1.0),
            dark_sidebar_primary: oklch(0.67, 0.18, 258.0, 1.0),
            dark_sidebar_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
        },
        AccentColor::Violet => AccentPalette {
            swatch: oklch(0.54, 0.22, 292.0, 1.0),
            light_primary: oklch(0.54, 0.22, 292.0, 1.0),
            light_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            light_ring: oklch(0.66, 0.16, 292.0, 1.0),
            light_sidebar_primary: oklch(0.6, 0.2, 292.0, 1.0),
            light_sidebar_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            dark_primary: oklch(0.66, 0.21, 292.0, 1.0),
            dark_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            dark_ring: oklch(0.6, 0.17, 292.0, 1.0),
            dark_sidebar_primary: oklch(0.7, 0.2, 292.0, 1.0),
            dark_sidebar_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
        },
        AccentColor::Rose => AccentPalette {
            swatch: oklch(0.58, 0.22, 15.0, 1.0),
            light_primary: oklch(0.58, 0.22, 15.0, 1.0),
            light_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            light_ring: oklch(0.67, 0.15, 15.0, 1.0),
            light_sidebar_primary: oklch(0.63, 0.2, 15.0, 1.0),
            light_sidebar_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            dark_primary: oklch(0.66, 0.2, 15.0, 1.0),
            dark_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            dark_ring: oklch(0.6, 0.16, 15.0, 1.0),
            dark_sidebar_primary: oklch(0.7, 0.19, 15.0, 1.0),
            dark_sidebar_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
        },
        AccentColor::Amber => AccentPalette {
            swatch: oklch(0.68, 0.16, 68.0, 1.0),
            light_primary: oklch(0.68, 0.16, 68.0, 1.0),
            light_primary_fg: oklch(0.18, 0.02, 70.0, 1.0),
            light_ring: oklch(0.73, 0.11, 68.0, 1.0),
            light_sidebar_primary: oklch(0.72, 0.15, 68.0, 1.0),
            light_sidebar_primary_fg: oklch(0.18, 0.02, 70.0, 1.0),
            dark_primary: oklch(0.73, 0.16, 68.0, 1.0),
            dark_primary_fg: oklch(0.18, 0.02, 70.0, 1.0),
            dark_ring: oklch(0.63, 0.12, 68.0, 1.0),
            dark_sidebar_primary: oklch(0.76, 0.15, 68.0, 1.0),
            dark_sidebar_primary_fg: oklch(0.18, 0.02, 70.0, 1.0),
        },
        AccentColor::Emerald => AccentPalette {
            swatch: oklch(0.58, 0.16, 155.0, 1.0),
            light_primary: oklch(0.58, 0.16, 155.0, 1.0),
            light_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            light_ring: oklch(0.7, 0.12, 155.0, 1.0),
            light_sidebar_primary: oklch(0.64, 0.15, 155.0, 1.0),
            light_sidebar_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            dark_primary: oklch(0.66, 0.16, 155.0, 1.0),
            dark_primary_fg: oklch(0.12, 0.02, 155.0, 1.0),
            dark_ring: oklch(0.58, 0.12, 155.0, 1.0),
            dark_sidebar_primary: oklch(0.7, 0.15, 155.0, 1.0),
            dark_sidebar_primary_fg: oklch(0.12, 0.02, 155.0, 1.0),
        },
        AccentColor::Cyan => AccentPalette {
            swatch: oklch(0.61, 0.14, 205.0, 1.0),
            light_primary: oklch(0.61, 0.14, 205.0, 1.0),
            light_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            light_ring: oklch(0.72, 0.11, 205.0, 1.0),
            light_sidebar_primary: oklch(0.66, 0.14, 205.0, 1.0),
            light_sidebar_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            dark_primary: oklch(0.7, 0.14, 205.0, 1.0),
            dark_primary_fg: oklch(0.12, 0.02, 205.0, 1.0),
            dark_ring: oklch(0.6, 0.11, 205.0, 1.0),
            dark_sidebar_primary: oklch(0.74, 0.13, 205.0, 1.0),
            dark_sidebar_primary_fg: oklch(0.12, 0.02, 205.0, 1.0),
        },
        AccentColor::Slate => AccentPalette {
            swatch: oklch(0.44, 0.035, 260.0, 1.0),
            light_primary: oklch(0.44, 0.035, 260.0, 1.0),
            light_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            light_ring: oklch(0.66, 0.035, 260.0, 1.0),
            light_sidebar_primary: oklch(0.5, 0.04, 260.0, 1.0),
            light_sidebar_primary_fg: oklch(0.985, 0.0, 0.0, 1.0),
            dark_primary: oklch(0.74, 0.04, 260.0, 1.0),
            dark_primary_fg: oklch(0.16, 0.01, 260.0, 1.0),
            dark_ring: oklch(0.6, 0.035, 260.0, 1.0),
            dark_sidebar_primary: oklch(0.78, 0.04, 260.0, 1.0),
            dark_sidebar_primary_fg: oklch(0.16, 0.01, 260.0, 1.0),
        },
    }
}

pub fn resolve_is_dark(mode: AppThemeMode, cx: &App) -> bool {
    match mode {
        AppThemeMode::Dark => true,
        AppThemeMode::Light => false,
        AppThemeMode::System => matches!(
            cx.window_appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ),
    }
}

pub fn extra_colors(settings: &AppSettings, cx: &App) -> SemanticExtraColors {
    let is_dark = resolve_is_dark(settings.theme, cx);
    let accent = accent_palette(settings.appearance.accent_color);

    if is_dark {
        SemanticExtraColors {
            card: oklch(0.228, 0.013, 107.4, 1.0),
            card_foreground: oklch(0.988, 0.003, 106.5, 1.0),
            page_background: oklch(0.182, 0.008, 107.2, 1.0),
            calendar_poppy: oklch(0.72, 0.18, 35.0, 1.0),
            calendar_teal: oklch(0.7, 0.11, 210.0, 1.0),
            calendar_violet: oklch(0.7, 0.16, 298.0, 1.0),
            calendar_poppy_fg: oklch(0.18, 0.02, 35.0, 1.0),
            calendar_teal_fg: oklch(0.14, 0.02, 210.0, 1.0),
            calendar_violet_fg: oklch(0.16, 0.02, 298.0, 1.0),
            sidebar_primary: accent.dark_sidebar_primary,
            sidebar_primary_fg: accent.dark_sidebar_primary_fg,
        }
    } else {
        SemanticExtraColors {
            card: oklch(1.0, 0.0, 0.0, 1.0),
            card_foreground: oklch(0.153, 0.006, 107.1, 1.0),
            page_background: oklch(0.992, 0.001, 106.5, 1.0),
            calendar_poppy: oklch(0.63, 0.21, 35.0, 1.0),
            calendar_teal: oklch(0.56, 0.13, 210.0, 1.0),
            calendar_violet: oklch(0.54, 0.19, 298.0, 1.0),
            calendar_poppy_fg: oklch(0.99, 0.0, 0.0, 1.0),
            calendar_teal_fg: oklch(0.99, 0.0, 0.0, 1.0),
            calendar_violet_fg: oklch(0.99, 0.0, 0.0, 1.0),
            sidebar_primary: accent.light_sidebar_primary,
            sidebar_primary_fg: accent.light_sidebar_primary_fg,
        }
    }
}

pub fn apply_appearance(settings: &AppSettings, cx: &mut App) {
    let is_dark = resolve_is_dark(settings.theme, cx);
    let mode = if is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let accent = accent_palette(settings.appearance.accent_color);
    let extra = extra_colors(settings, cx);

    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.mode = mode;
        theme.radius = px(10.0);
        theme.radius_lg = px(14.0);
        theme.font_size = px(14.0);
        theme.font_family = settings.appearance.font_family.font_name().into();

        if is_dark {
            let bg = oklch(0.153, 0.006, 107.1, 1.0);
            let fg = oklch(0.988, 0.003, 106.5, 1.0);
            let card = oklch(0.228, 0.013, 107.4, 1.0);
            let secondary = oklch(0.274, 0.006, 286.033, 1.0);
            let secondary_fg = oklch(0.985, 0.0, 0.0, 1.0);
            let muted = oklch(0.286, 0.016, 107.4, 1.0);
            let muted_fg = oklch(0.737, 0.021, 106.9, 1.0);
            let border = oklch(1.0, 0.0, 0.0, 0.10);
            let input = oklch(1.0, 0.0, 0.0, 0.15);
            let danger = oklch(0.704, 0.191, 22.216, 1.0);

            theme.background = bg;
            theme.foreground = fg;
            theme.popover = card;
            theme.popover_foreground = fg;
            theme.group_box = card;
            theme.group_box_foreground = fg;
            theme.primary = accent.dark_primary;
            theme.primary_foreground = accent.dark_primary_fg;
            theme.primary_hover = accent.dark_primary.opacity(0.9);
            theme.primary_active = accent.dark_primary.opacity(0.8);
            theme.button_primary = accent.dark_primary;
            theme.button_primary_foreground = accent.dark_primary_fg;
            theme.button_primary_hover = accent.dark_primary.opacity(0.9);
            theme.button_primary_active = accent.dark_primary.opacity(0.8);
            theme.secondary = secondary;
            theme.secondary_foreground = secondary_fg;
            theme.secondary_hover = secondary.opacity(0.85);
            theme.secondary_active = secondary.opacity(0.75);
            theme.button_secondary = secondary;
            theme.button_secondary_foreground = secondary_fg;
            theme.button_secondary_hover = secondary.opacity(0.85);
            theme.button_secondary_active = secondary.opacity(0.75);
            theme.muted = muted;
            theme.muted_foreground = muted_fg;
            theme.accent = muted;
            theme.accent_foreground = fg;
            theme.danger = danger;
            theme.danger_foreground = fg;
            theme.border = border;
            theme.input = input;
            theme.ring = accent.dark_ring;
            theme.sidebar = card;
            theme.sidebar_foreground = fg;
            theme.sidebar_primary = extra.sidebar_primary;
            theme.sidebar_primary_foreground = extra.sidebar_primary_fg;
            theme.sidebar_accent = muted;
            theme.sidebar_accent_foreground = fg;
            theme.sidebar_border = border;
            theme.title_bar = card;
            theme.title_bar_border = border;
            theme.progress_bar = accent.dark_primary;
            theme.slider_bar = accent.dark_primary;
            theme.slider_thumb = fg;
            theme.switch = muted;
            theme.switch_thumb = fg;
            theme.tab_bar = muted;
            theme.tab_active = card;
            theme.tab_active_foreground = fg;
            theme.tab_foreground = muted_fg;
            theme.colors.list = card;
            theme.list_hover = muted;
            theme.list_active = accent.dark_primary.opacity(0.18);
            theme.list_active_border = accent.dark_primary;
        } else {
            let bg = oklch(1.0, 0.0, 0.0, 1.0);
            let fg = oklch(0.153, 0.006, 107.1, 1.0);
            let secondary = oklch(0.967, 0.001, 286.375, 1.0);
            let secondary_fg = oklch(0.21, 0.006, 285.885, 1.0);
            let muted = oklch(0.966, 0.005, 106.5, 1.0);
            let muted_fg = oklch(0.58, 0.031, 107.3, 1.0);
            let accent_fg = oklch(0.228, 0.013, 107.4, 1.0);
            let border = oklch(0.93, 0.007, 106.5, 1.0);
            let danger = oklch(0.577, 0.245, 27.325, 1.0);
            let sidebar = oklch(0.988, 0.003, 106.5, 1.0);

            theme.background = bg;
            theme.foreground = fg;
            theme.popover = bg;
            theme.popover_foreground = fg;
            theme.group_box = bg;
            theme.group_box_foreground = fg;
            theme.primary = accent.light_primary;
            theme.primary_foreground = accent.light_primary_fg;
            theme.primary_hover = accent.light_primary.opacity(0.9);
            theme.primary_active = accent.light_primary.opacity(0.8);
            theme.button_primary = accent.light_primary;
            theme.button_primary_foreground = accent.light_primary_fg;
            theme.button_primary_hover = accent.light_primary.opacity(0.9);
            theme.button_primary_active = accent.light_primary.opacity(0.8);
            theme.secondary = secondary;
            theme.secondary_foreground = secondary_fg;
            theme.secondary_hover = muted;
            theme.secondary_active = border;
            theme.button_secondary = secondary;
            theme.button_secondary_foreground = secondary_fg;
            theme.button_secondary_hover = muted;
            theme.button_secondary_active = border;
            theme.muted = muted;
            theme.muted_foreground = muted_fg;
            theme.accent = muted;
            theme.accent_foreground = accent_fg;
            theme.danger = danger;
            theme.danger_foreground = bg;
            theme.border = border;
            theme.input = border;
            theme.ring = accent.light_ring;
            theme.sidebar = sidebar;
            theme.sidebar_foreground = fg;
            theme.sidebar_primary = extra.sidebar_primary;
            theme.sidebar_primary_foreground = extra.sidebar_primary_fg;
            theme.sidebar_accent = muted;
            theme.sidebar_accent_foreground = accent_fg;
            theme.sidebar_border = border;
            theme.title_bar = sidebar;
            theme.title_bar_border = border;
            theme.progress_bar = accent.light_primary;
            theme.slider_bar = accent.light_primary;
            theme.slider_thumb = bg;
            theme.switch = border;
            theme.switch_thumb = bg;
            theme.tab_bar = muted;
            theme.tab_active = bg;
            theme.tab_active_foreground = fg;
            theme.tab_foreground = muted_fg;
            theme.colors.list = bg;
            theme.list_hover = muted;
            theme.list_active = accent.light_primary.opacity(0.12);
            theme.list_active_border = accent.light_primary;
        }

        theme.chart_1 = oklch(0.855, 0.138, 181.071, 1.0);
        theme.chart_2 = oklch(0.704, 0.14, 182.503, 1.0);
        theme.chart_3 = oklch(0.6, 0.118, 184.704, 1.0);
        theme.chart_4 = oklch(0.511, 0.096, 186.391, 1.0);
        theme.chart_5 = oklch(0.437, 0.078, 188.216, 1.0);
    });
}
