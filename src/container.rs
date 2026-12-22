//! Container classification and Minecraft dye-matched tooltip color palettes.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerKind {
    ShulkerBox,
    Bundle,
    OtherContainer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContainerStyle {
    pub bg_rgb: u32,
    pub border_top_rgb: u32,
    pub border_bottom_rgb: u32,
    pub slot_bg_rgb: u32,
    pub slot_shadow_rgb: u32,
    pub slot_highlight_rgb: u32,
    pub accent_rgb: u32,
    pub default_slots: usize,
}

impl ContainerStyle {
    pub const fn new(bg: u32, border_top: u32, border_bottom: u32, accent: u32, slots: usize) -> Self {
        Self {
            bg_rgb: bg,
            border_top_rgb: border_top,
            border_bottom_rgb: border_bottom,
            slot_bg_rgb: darken(bg, 0.72),
            slot_shadow_rgb: darken(bg, 0.42),
            slot_highlight_rgb: lighten(bg, 1.32),
            accent_rgb: accent,
            default_slots: slots,
        }
    }

    pub fn with_override_bg(self, custom_bg_rgb: u32) -> Self {
        Self {
            bg_rgb: custom_bg_rgb & 0x00FF_FFFF,
            border_top_rgb: lighten(custom_bg_rgb, 1.45),
            border_bottom_rgb: darken(custom_bg_rgb, 0.65),
            slot_bg_rgb: darken(custom_bg_rgb, 0.72),
            slot_shadow_rgb: darken(custom_bg_rgb, 0.42),
            slot_highlight_rgb: lighten(custom_bg_rgb, 1.32),
            accent_rgb: 0xDDD0FF,
            default_slots: self.default_slots,
        }
    }
}

const fn darken(rgb: u32, factor: f32) -> u32 {
    let r = (((rgb >> 16) & 0xFF) as f32 * factor) as u32;
    let g = (((rgb >> 8) & 0xFF) as f32 * factor) as u32;
    let b = ((rgb & 0xFF) as f32 * factor) as u32;
    ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF)
}

const fn lighten(rgb: u32, factor: f32) -> u32 {
    let r = (((rgb >> 16) & 0xFF) as f32 * factor) as u32;
    let g = (((rgb >> 8) & 0xFF) as f32 * factor) as u32;
    let b = ((rgb & 0xFF) as f32 * factor) as u32;
    let r = if r > 255 { 255 } else { r };
    let g = if g > 255 { 255 } else { g };
    let b = if b > 255 { 255 } else { b };
    (r << 16) | (g << 8) | b
}

/// Strip `minecraft:` prefix for fast matching; leaves mod namespaces intact.
fn vanilla_path(item_id: &str) -> Option<&str> {
    item_id.strip_prefix("minecraft:")
}

/// Returns `(ContainerKind, ContainerStyle)` for known container items, or `None` if this
/// item can only be treated as a generic container when it carries `minecraft:container` data.
pub fn classify_item(item_id: &str) -> Option<(ContainerKind, ContainerStyle)> {
    let path = vanilla_path(item_id)?;

    // Shulker boxes (undyed + all 16 dyes).
    if let Some(style) = shulker_style(path) {
        return Some((ContainerKind::ShulkerBox, style));
    }

    // Bundles (undyed + all 16 dyes in 1.21.2+ / 26.3).
    if let Some(style) = bundle_style(path) {
        return Some((ContainerKind::Bundle, style));
    }

    // Known vanilla container items that may carry `minecraft:container` data.
    if let Some(slots) = known_other_container_slots(path) {
        return Some((ContainerKind::OtherContainer, other_container_style(path, slots)));
    }

    None
}

/// Fallback style for any modded/unknown item that carries `minecraft:container` NBT.
pub fn fallback_container_style(slot_count: usize) -> ContainerStyle {
    ContainerStyle::new(0x2E2A26, 0x7A6F62, 0x453D35, 0xE6D5BE, slot_count)
}

/// Fallback style for any modded/unknown item that carries `minecraft:bundle_contents` NBT.
pub fn fallback_bundle_style() -> ContainerStyle {
    ContainerStyle::new(0x3B2A1E, 0xA8764C, 0x5C3F28, 0xF0D2B2, 0)
}

fn dye_palette(dye: &str) -> Option<(u32, u32, u32, u32)> {
    // (bg, border_top, border_bottom, accent)
    Some(match dye {
        "white" => (0x545658, 0xE2E6E6, 0x8F9496, 0xFFFFFF),
        "orange" => (0x5C2C12, 0xF29436, 0x994916, 0xFFD1A3),
        "magenta" => (0x4D1E4B, 0xD260CC, 0x802E7C, 0xF7B8F4),
        "light_blue" => (0x1B4157, 0x5FC4E8, 0x2B7496, 0xBDEFFF),
        "yellow" => (0x5B4A14, 0xF8D34B, 0x9E7E1A, 0xFFF0AD),
        "lime" => (0x2B4D16, 0x84D131, 0x4A7E1C, 0xCCFF9E),
        "pink" => (0x5C3144, 0xF296BC, 0x9E5070, 0xFFD1E5),
        "gray" => (0x262A2D, 0x6F777D, 0x3D4247, 0xCFD5D9),
        "light_gray" => (0x3D3E3D, 0xADAFAA, 0x686A66, 0xE6E8E5),
        "cyan" => (0x144147, 0x3BA6AD, 0x1F6C73, 0xAEF2F5),
        "purple" => (0x341B4D, 0x9A56CF, 0x562B7E, 0xE0C2FF),
        "blue" => (0x1C2552, 0x536CC9, 0x2C3B82, 0xC2CFFF),
        "brown" => (0x3B2518, 0x8F5E3F, 0x5A3A26, 0xDFC1AE),
        "green" => (0x263B17, 0x6C9A3A, 0x3E5E20, 0xC4E6A0),
        "red" => (0x4D1917, 0xCF4640, 0x802521, 0xFFC2BF),
        "black" => (0x19181E, 0x545063, 0x2C2A36, 0xC9C5D9),
        _ => return None,
    })
}

fn shulker_style(path: &str) -> Option<ContainerStyle> {
    if path == "shulker_box" {
        return Some(ContainerStyle::new(
            0x3D2940, 0x9B6AA3, 0x59395E, 0xE8C8EE, 27,
        ));
    }
    let dye = path.strip_suffix("_shulker_box")?;
    let (bg, top, bot, accent) = dye_palette(dye)?;
    Some(ContainerStyle::new(bg, top, bot, accent, 27))
}

fn bundle_style(path: &str) -> Option<ContainerStyle> {
    if path == "bundle" {
        return Some(fallback_bundle_style());
    }
    let dye = path.strip_suffix("_bundle")?;
    let (bg, top, bot, accent) = dye_palette(dye)?;
    Some(ContainerStyle::new(bg, top, bot, accent, 0))
}

fn known_other_container_slots(path: &str) -> Option<usize> {
    Some(match path {
        "chest" | "trapped_chest" | "barrel" | "ender_chest" => 27,
        "dispenser" | "dropper" | "crafter" => 9,
        "hopper" | "brewing_stand" => 5,
        "furnace" | "blast_furnace" | "smoker" => 3,
        "chiseled_bookshelf" => 6,
        _ => return None,
    })
}

fn other_container_style(path: &str, slots: usize) -> ContainerStyle {
    match path {
        "ender_chest" => ContainerStyle::new(0x16292B, 0x458A85, 0x1E4242, 0x9AF0E8, slots),
        "hopper" | "dispenser" | "dropper" => {
            ContainerStyle::new(0x2B2B2E, 0x7A7A82, 0x43434A, 0xDADAE2, slots)
        }
        "furnace" | "blast_furnace" | "smoker" => {
            ContainerStyle::new(0x2D2724, 0x8F6D59, 0x4A3A31, 0xFFD4B8, slots)
        }
        "brewing_stand" => ContainerStyle::new(0x2B241E, 0xA88450, 0x57442B, 0xFFE3B0, slots),
        _ => fallback_container_style(slots),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_17_shulker_boxes() {
        let dyes = [
            "white",
            "orange",
            "magenta",
            "light_blue",
            "yellow",
            "lime",
            "pink",
            "gray",
            "light_gray",
            "cyan",
            "purple",
            "blue",
            "brown",
            "green",
            "red",
            "black",
        ];
        assert!(matches!(
            classify_item("minecraft:shulker_box"),
            Some((ContainerKind::ShulkerBox, s)) if s.default_slots == 27
        ));
        for dye in dyes {
            let id = format!("minecraft:{dye}_shulker_box");
            let found = classify_item(&id);
            assert!(
                matches!(found, Some((ContainerKind::ShulkerBox, s)) if s.default_slots == 27),
                "missing shulker box: {id}"
            );
        }
    }

    #[test]
    fn classifies_bundles_and_other_containers() {
        assert!(matches!(
            classify_item("minecraft:bundle"),
            Some((ContainerKind::Bundle, _))
        ));
        assert!(matches!(
            classify_item("minecraft:cyan_bundle"),
            Some((ContainerKind::Bundle, _))
        ));
        assert!(matches!(
            classify_item("minecraft:hopper"),
            Some((ContainerKind::OtherContainer, s)) if s.default_slots == 5
        ));
        assert!(matches!(
            classify_item("minecraft:dispenser"),
            Some((ContainerKind::OtherContainer, s)) if s.default_slots == 9
        ));
        assert_eq!(classify_item("minecraft:diamond_sword"), None);
    }

    #[test]
    fn override_bg_keeps_slot_count_and_changes_bg() {
        let base = classify_item("minecraft:red_shulker_box").unwrap().1;
        let overridden = base.with_override_bg(0x112233);
        assert_eq!(overridden.bg_rgb, 0x112233);
        assert_eq!(overridden.default_slots, 27);
    }
}