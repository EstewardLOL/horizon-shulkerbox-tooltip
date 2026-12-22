//! Pure configuration model, TOML sync codec, view-mode resolution, and Options > Mods metadata.

pub const MOD_ID: &str = "shulkerboxtooltip";
pub const CONFIG_FILE_NAME: &str = "shulkerboxtooltip.toml";

// Setting keys (unique within mod, [a-z0-9_.-], max 64 bytes).
pub const KEY_ENABLED: &str = "enabled";
pub const KEY_PREVIEW_MODE: &str = "preview_mode";
pub const KEY_DEFAULT_VIEW: &str = "default_view";
pub const KEY_SHIFT_TOGGLES_VIEW: &str = "shift_toggles_view";
pub const KEY_COMPACT_MODIFIER: &str = "compact_modifier";
pub const KEY_LOCK_MODIFIER: &str = "lock_modifier";
pub const KEY_SHOW_HINTS: &str = "show_hints";
pub const KEY_POSITION: &str = "position";

pub const KEY_SHOW_SHULKER_BOXES: &str = "show_shulker_boxes";
pub const KEY_SHOW_BUNDLES: &str = "show_bundles";
pub const KEY_SHOW_OTHER_CONTAINERS: &str = "show_other_containers";
pub const KEY_SHOW_HEADER_COUNT: &str = "show_header_count";
pub const KEY_SHOW_EMPTY_SLOTS: &str = "show_empty_slots";
pub const KEY_SHOW_ITEM_COUNTS: &str = "show_item_counts";

pub const KEY_COLOR_THEMED: &str = "color_themed";
pub const KEY_CUSTOM_BG_COLOR: &str = "custom_bg_color";
pub const KEY_BG_OPACITY: &str = "bg_opacity";
pub const KEY_MAX_GRID_COLUMNS: &str = "max_grid_columns";
pub const KEY_HIDE_VANILLA_BUNDLE_GRID: &str = "hide_vanilla_bundle_grid";

// Setting category translation keys.
pub const CAT_GENERAL: &str = "shulkerboxtooltip.category.general";
pub const CAT_CONTAINERS: &str = "shulkerboxtooltip.category.containers";
pub const CAT_APPEARANCE: &str = "shulkerboxtooltip.category.appearance";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewMode {
    Always = 0,
    HoldShift = 1,
    Never = 2,
}

impl PreviewMode {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::HoldShift,
            2 => Self::Never,
            _ => Self::Always,
        }
    }

    #[cfg(test)]
    pub fn from_str_value(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "always" | "0" => Some(Self::Always),
            "hold_shift" | "holdshift" | "shift" | "1" => Some(Self::HoldShift),
            "never" | "2" => Some(Self::Never),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::HoldShift => "hold_shift",
            Self::Never => "never",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Compact = 0,
    Full = 1,
}

impl ViewMode {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Full,
            _ => Self::Compact,
        }
    }

    #[cfg(test)]
    pub fn from_str_value(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "compact" | "0" => Some(Self::Compact),
            "full" | "1" => Some(Self::Full),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Full => "full",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Compact => Self::Full,
            Self::Full => Self::Compact,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierKey {
    Shift = 0,
    Control = 1,
    Alt = 2,
}

impl ModifierKey {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Control,
            2 => Self::Alt,
            _ => Self::Shift,
        }
    }

    #[cfg(test)]
    pub fn from_str_value(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "shift" | "0" => Some(Self::Shift),
            "control" | "ctrl" | "1" => Some(Self::Control),
            "alt" | "2" => Some(Self::Alt),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Shift => "shift",
            Self::Control => "control",
            Self::Alt => "alt",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Shift => "Shift",
            Self::Control => "Ctrl",
            Self::Alt => "Alt",
        }
    }

    pub fn is_held(self, shift: bool, control: bool, alt: bool) -> bool {
        match self {
            Self::Shift => shift,
            Self::Control => control,
            Self::Alt => alt,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockKey {
    Control = 0,
    Alt = 1,
    Shift = 2,
    Off = 3,
}

impl LockKey {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Alt,
            2 => Self::Shift,
            3 => Self::Off,
            _ => Self::Control,
        }
    }

    #[cfg(test)]
    pub fn from_str_value(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "control" | "ctrl" | "0" => Some(Self::Control),
            "alt" | "1" => Some(Self::Alt),
            "shift" | "2" => Some(Self::Shift),
            "off" | "none" | "disabled" | "3" => Some(Self::Off),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Control => "control",
            Self::Alt => "alt",
            Self::Shift => "shift",
            Self::Off => "off",
        }
    }

    pub fn label(self) -> Option<&'static str> {
        match self {
            Self::Control => Some("Ctrl"),
            Self::Alt => Some("Alt"),
            Self::Shift => Some("Shift"),
            Self::Off => None,
        }
    }

    pub fn is_held(self, shift: bool, control: bool, alt: bool) -> bool {
        match self {
            Self::Control => control,
            Self::Alt => alt,
            Self::Shift => shift,
            Self::Off => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewPosition {
    Below = 0,
    Above = 1,
    Side = 2,
}

impl PreviewPosition {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Above,
            2 => Self::Side,
            _ => Self::Below,
        }
    }

    #[cfg(test)]
    pub fn from_str_value(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "below" | "bottom" | "0" => Some(Self::Below),
            "above" | "top" | "1" => Some(Self::Above),
            "side" | "right" | "2" => Some(Self::Side),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Below => "below",
            Self::Above => "above",
            Self::Side => "side",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub preview_mode: PreviewMode,
    pub default_view: ViewMode,
    pub shift_toggles_view: bool,
    pub compact_modifier: ModifierKey,
    pub lock_modifier: LockKey,
    pub show_hints: bool,
    pub position: PreviewPosition,

    pub show_shulker_boxes: bool,
    pub show_bundles: bool,
    pub show_other_containers: bool,
    pub show_header_count: bool,
    pub show_empty_slots: bool,
    pub show_item_counts: bool,

    pub color_themed: bool,
    pub custom_bg_color: u32,
    pub bg_opacity: f64,
    pub max_grid_columns: usize,
    pub hide_vanilla_bundle_grid: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            preview_mode: PreviewMode::Always,
            default_view: ViewMode::Compact,
            shift_toggles_view: true,
            compact_modifier: ModifierKey::Shift,
            lock_modifier: LockKey::Control,
            show_hints: false,
            position: PreviewPosition::Below,

            show_shulker_boxes: true,
            show_bundles: true,
            show_other_containers: true,
            show_header_count: true,
            show_empty_slots: true,
            show_item_counts: true,

            color_themed: true,
            custom_bg_color: 0x241B2D,
            bg_opacity: 0.94,
            max_grid_columns: 9,
            hide_vanilla_bundle_grid: true,
        }
    }
}

impl Config {
    /// Returns the active `ViewMode` if the preview should render right now, or `None` if suppressed.
    pub fn active_view(&self, shift: bool, control: bool, alt: bool) -> Option<ViewMode> {
        if !self.enabled {
            return None;
        }
        match self.preview_mode {
            PreviewMode::Never => None,
            PreviewMode::HoldShift => {
                if !shift {
                    return None;
                }
                if self.shift_toggles_view
                    && self.compact_modifier != ModifierKey::Shift
                    && self.compact_modifier.is_held(shift, control, alt)
                {
                    Some(self.default_view.toggled())
                } else {
                    Some(self.default_view)
                }
            }
            PreviewMode::Always => {
                if self.shift_toggles_view && self.compact_modifier.is_held(shift, control, alt) {
                    Some(self.default_view.toggled())
                } else {
                    Some(self.default_view)
                }
            }
        }
    }

    /// Returns whether the lock modifier key is currently held.
    pub fn lock_held(&self, shift: bool, control: bool, alt: bool) -> bool {
        self.enabled && self.lock_modifier.is_held(shift, control, alt)
    }

    /// Returns the footer hint string when `show_hints` is enabled, always matching the configured keys.
    pub fn footer_hint(&self, active_view: ViewMode, locked: bool) -> Option<String> {
        if !self.show_hints {
            return None;
        }
        if locked {
            let label = self.lock_modifier.label()?;
            return Some(format!("Locked (release {label})"));
        }

        let mut parts = Vec::new();
        if self.shift_toggles_view
            && !(self.preview_mode == PreviewMode::HoldShift
                && self.compact_modifier == ModifierKey::Shift)
        {
            let target = match active_view {
                ViewMode::Compact => "Full",
                ViewMode::Full => "Compact",
            };
            parts.push(format!("Hold {}: {target}", self.compact_modifier.label()));
        }

        if let Some(lock_label) = self.lock_modifier.label() {
            parts.push(format!("Hold {lock_label}: Lock"));
        }

        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" | "))
        }
    }

    pub fn bg_alpha(&self) -> u8 {
        (self.bg_opacity.clamp(0.3, 1.0) * 255.0).round() as u8
    }

    pub fn clamped_columns(&self) -> usize {
        self.max_grid_columns.clamp(3, 12)
    }

    /// Serialize to a clean, human-readable TOML file compatible with `config/shulkerboxtooltip.toml`.
    pub fn to_toml(&self) -> String {
        format!(
            concat!(
                "# ShulkerBoxTooltip client configuration\n",
                "# Synced automatically with Options > Mods > ShulkerBoxTooltip.\n\n",
                "[general]\n",
                "enabled = {enabled}\n",
                "preview_mode = \"{preview_mode}\"\n",
                "default_view = \"{default_view}\"\n",
                "shift_toggles_view = {shift_toggles_view}\n",
                "compact_modifier = \"{compact_modifier}\"\n",
                "lock_modifier = \"{lock_modifier}\"\n",
                "show_hints = {show_hints}\n",
                "position = \"{position}\"\n\n",
                "[containers]\n",
                "show_shulker_boxes = {show_shulker_boxes}\n",
                "show_bundles = {show_bundles}\n",
                "show_other_containers = {show_other_containers}\n",
                "show_header_count = {show_header_count}\n",
                "show_empty_slots = {show_empty_slots}\n",
                "show_item_counts = {show_item_counts}\n\n",
                "[appearance]\n",
                "color_themed = {color_themed}\n",
                "custom_bg_color = \"#{custom_bg_color:06X}\"\n",
                "bg_opacity = {bg_opacity:.2}\n",
                "max_grid_columns = {max_grid_columns}\n",
                "hide_vanilla_bundle_grid = {hide_vanilla_bundle_grid}\n"
            ),
            enabled = self.enabled,
            preview_mode = self.preview_mode.as_str(),
            default_view = self.default_view.as_str(),
            shift_toggles_view = self.shift_toggles_view,
            compact_modifier = self.compact_modifier.as_str(),
            lock_modifier = self.lock_modifier.as_str(),
            show_hints = self.show_hints,
            position = self.position.as_str(),
            show_shulker_boxes = self.show_shulker_boxes,
            show_bundles = self.show_bundles,
            show_other_containers = self.show_other_containers,
            show_header_count = self.show_header_count,
            show_empty_slots = self.show_empty_slots,
            show_item_counts = self.show_item_counts,
            color_themed = self.color_themed,
            custom_bg_color = self.custom_bg_color & 0x00FF_FFFF,
            bg_opacity = self.bg_opacity.clamp(0.3, 1.0),
            max_grid_columns = self.clamped_columns(),
            hide_vanilla_bundle_grid = self.hide_vanilla_bundle_grid,
        )
    }

    /// Fault-tolerant TOML parser: ignores comments/unknown keys and keeps defaults on invalid fields.
    #[cfg(test)]
    pub fn from_toml(text: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in text.lines() {
            let line = strip_inline_comment(raw_line).trim();
            if line.is_empty() || line.starts_with('[') {
                continue;
            }
            let Some((raw_key, raw_val)) = line.split_once('=') else {
                continue;
            };
            let key = raw_key.trim();
            let val = raw_val.trim().trim_matches('"').trim_matches('\'');

            match key {
                KEY_ENABLED => {
                    if let Some(b) = parse_bool(val) {
                        cfg.enabled = b;
                    }
                }
                KEY_PREVIEW_MODE => {
                    if let Some(v) = PreviewMode::from_str_value(val) {
                        cfg.preview_mode = v;
                    }
                }
                KEY_DEFAULT_VIEW => {
                    if let Some(v) = ViewMode::from_str_value(val) {
                        cfg.default_view = v;
                    }
                }
                KEY_SHIFT_TOGGLES_VIEW => {
                    if let Some(b) = parse_bool(val) {
                        cfg.shift_toggles_view = b;
                    }
                }
                KEY_COMPACT_MODIFIER => {
                    if let Some(v) = ModifierKey::from_str_value(val) {
                        cfg.compact_modifier = v;
                    }
                }
                KEY_LOCK_MODIFIER => {
                    if let Some(v) = LockKey::from_str_value(val) {
                        cfg.lock_modifier = v;
                    }
                }
                KEY_SHOW_HINTS => {
                    if let Some(b) = parse_bool(val) {
                        cfg.show_hints = b;
                    }
                }
                KEY_POSITION => {
                    if let Some(v) = PreviewPosition::from_str_value(val) {
                        cfg.position = v;
                    }
                }
                KEY_SHOW_SHULKER_BOXES => {
                    if let Some(b) = parse_bool(val) {
                        cfg.show_shulker_boxes = b;
                    }
                }
                KEY_SHOW_BUNDLES => {
                    if let Some(b) = parse_bool(val) {
                        cfg.show_bundles = b;
                    }
                }
                KEY_SHOW_OTHER_CONTAINERS => {
                    if let Some(b) = parse_bool(val) {
                        cfg.show_other_containers = b;
                    }
                }
                KEY_SHOW_HEADER_COUNT => {
                    if let Some(b) = parse_bool(val) {
                        cfg.show_header_count = b;
                    }
                }
                KEY_SHOW_EMPTY_SLOTS => {
                    if let Some(b) = parse_bool(val) {
                        cfg.show_empty_slots = b;
                    }
                }
                KEY_SHOW_ITEM_COUNTS => {
                    if let Some(b) = parse_bool(val) {
                        cfg.show_item_counts = b;
                    }
                }
                KEY_COLOR_THEMED => {
                    if let Some(b) = parse_bool(val) {
                        cfg.color_themed = b;
                    }
                }
                KEY_CUSTOM_BG_COLOR => {
                    if let Some(rgb) = parse_hex_color(val) {
                        cfg.custom_bg_color = rgb;
                    }
                }
                KEY_BG_OPACITY => {
                    if let Ok(n) = val.parse::<f64>()
                        && n.is_finite()
                    {
                        cfg.bg_opacity = n.clamp(0.3, 1.0);
                    }
                }
                KEY_MAX_GRID_COLUMNS => {
                    if let Ok(n) = val.parse::<f64>()
                        && n.is_finite()
                    {
                        cfg.max_grid_columns = (n.round() as isize).clamp(3, 12) as usize;
                    }
                }
                KEY_HIDE_VANILLA_BUNDLE_GRID => {
                    if let Some(b) = parse_bool(val) {
                        cfg.hide_vanilla_bundle_grid = b;
                    }
                }
                _ => {}
            }
        }
        cfg
    }
}

#[cfg(test)]
fn strip_inline_comment(line: &str) -> &str {
    let mut in_single = false;
    let mut in_double = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '#' if !in_single && !in_double => return &line[..idx],
            _ => {}
        }
    }
    line
}

#[cfg(test)]
fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
fn parse_hex_color(s: &str) -> Option<u32> {
    let trimmed = s.trim();
    let hex = trimmed
        .strip_prefix('#')
        .or_else(|| trimmed.strip_prefix("0x"))
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16)
        .ok()
        .map(|v| v & 0x00FF_FFFF)
}

/// Runtime English translations for Options > Mods > ShulkerBoxTooltip.
pub fn translations() -> Vec<(String, String)> {
    let pairs: &[(&str, &str)] = &[
        (CAT_GENERAL, "General"),
        (CAT_CONTAINERS, "Containers"),
        (CAT_APPEARANCE, "Appearance"),
        ("shulkerboxtooltip.setting.enabled", "Enable Previews"),
        (
            "shulkerboxtooltip.setting.enabled.tooltip",
            "Toggle all ShulkerBoxTooltip hover previews.",
        ),
        ("shulkerboxtooltip.setting.preview_mode", "Preview Mode"),
        (
            "shulkerboxtooltip.setting.preview_mode.tooltip",
            "Choose when container previews appear.",
        ),
        ("shulkerboxtooltip.preview_mode.always", "Always"),
        ("shulkerboxtooltip.preview_mode.hold_shift", "Hold Shift"),
        ("shulkerboxtooltip.preview_mode.never", "Never"),
        ("shulkerboxtooltip.setting.default_view", "Default View"),
        (
            "shulkerboxtooltip.setting.default_view.tooltip",
            "Compact groups identical items; Full shows the exact slot grid.",
        ),
        ("shulkerboxtooltip.default_view.compact", "Compact"),
        ("shulkerboxtooltip.default_view.full", "Full Grid"),
        (
            "shulkerboxtooltip.setting.shift_toggles_view",
            "Modifier Toggles View",
        ),
        (
            "shulkerboxtooltip.setting.shift_toggles_view.tooltip",
            "Hold the modifier key to switch between Compact and Full views.",
        ),
        (
            "shulkerboxtooltip.setting.compact_modifier",
            "View Toggle Key",
        ),
        (
            "shulkerboxtooltip.setting.compact_modifier.tooltip",
            "Modifier key used to toggle between Compact and Full views.",
        ),
        ("shulkerboxtooltip.modifier.shift", "Shift"),
        ("shulkerboxtooltip.modifier.control", "Ctrl"),
        ("shulkerboxtooltip.modifier.alt", "Alt"),
        (
            "shulkerboxtooltip.setting.lock_modifier",
            "Lock Preview Key",
        ),
        (
            "shulkerboxtooltip.setting.lock_modifier.tooltip",
            "Hold this key to lock the preview in place and hover items inside it. Release to unlock.",
        ),
        ("shulkerboxtooltip.lock.control", "Ctrl"),
        ("shulkerboxtooltip.lock.alt", "Alt"),
        ("shulkerboxtooltip.lock.shift", "Shift"),
        ("shulkerboxtooltip.lock.off", "Off"),
        ("shulkerboxtooltip.setting.show_hints", "Show Hints"),
        (
            "shulkerboxtooltip.setting.show_hints.tooltip",
            "Show keybind hints along the bottom of preview tooltips.",
        ),
        ("shulkerboxtooltip.setting.position", "Tooltip Position"),
        (
            "shulkerboxtooltip.setting.position.tooltip",
            "Where to anchor the preview card relative to the cursor.",
        ),
        ("shulkerboxtooltip.position.below", "Below"),
        ("shulkerboxtooltip.position.above", "Above"),
        ("shulkerboxtooltip.position.side", "Side"),
        (
            "shulkerboxtooltip.setting.show_shulker_boxes",
            "Show Shulker Boxes",
        ),
        (
            "shulkerboxtooltip.setting.show_shulker_boxes.tooltip",
            "Preview all 17 shulker box colors.",
        ),
        ("shulkerboxtooltip.setting.show_bundles", "Show Bundles"),
        (
            "shulkerboxtooltip.setting.show_bundles.tooltip",
            "Preview vanilla and dyed bundles.",
        ),
        (
            "shulkerboxtooltip.setting.show_other_containers",
            "Show Other Containers",
        ),
        (
            "shulkerboxtooltip.setting.show_other_containers.tooltip",
            "Preview chests, barrels, hoppers, dispensers, and other items with container data.",
        ),
        (
            "shulkerboxtooltip.setting.show_header_count",
            "Show Slot / Item Count",
        ),
        (
            "shulkerboxtooltip.setting.show_header_count.tooltip",
            "Display occupied slot count (e.g. 14/27) in the tooltip header.",
        ),
        (
            "shulkerboxtooltip.setting.show_empty_slots",
            "Show Empty Slots",
        ),
        (
            "shulkerboxtooltip.setting.show_empty_slots.tooltip",
            "Draw empty slot frames in Full Grid view.",
        ),
        (
            "shulkerboxtooltip.setting.show_item_counts",
            "Show Stack Counts",
        ),
        (
            "shulkerboxtooltip.setting.show_item_counts.tooltip",
            "Display item counts inside preview slots.",
        ),
        (
            "shulkerboxtooltip.setting.color_themed",
            "Color-Matched Window",
        ),
        (
            "shulkerboxtooltip.setting.color_themed.tooltip",
            "Tint the preview background and border to match each shulker box or bundle color.",
        ),
        (
            "shulkerboxtooltip.setting.custom_bg_color",
            "Custom Background",
        ),
        (
            "shulkerboxtooltip.setting.custom_bg_color.tooltip",
            "Background color used when Color-Matched Window is turned off.",
        ),
        ("shulkerboxtooltip.setting.bg_opacity", "Window Opacity"),
        (
            "shulkerboxtooltip.setting.bg_opacity.tooltip",
            "Opacity of the preview background panel.",
        ),
        (
            "shulkerboxtooltip.setting.max_grid_columns",
            "Grid Columns",
        ),
        (
            "shulkerboxtooltip.setting.max_grid_columns.tooltip",
            "Maximum columns per row for compact grids and bundles.",
        ),
        (
            "shulkerboxtooltip.setting.hide_vanilla_bundle_grid",
            "Hide Vanilla Bundle Grid",
        ),
        (
            "shulkerboxtooltip.setting.hide_vanilla_bundle_grid.tooltip",
            "Hide the built-in bundle tooltip grid when ShulkerBoxTooltip renders the bundle.",
        ),
    ];
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_round_trip_preserves_every_field() {
        let original = Config {
            enabled: true,
            preview_mode: PreviewMode::HoldShift,
            default_view: ViewMode::Full,
            shift_toggles_view: false,
            compact_modifier: ModifierKey::Control,
            lock_modifier: LockKey::Alt,
            show_hints: true,
            position: PreviewPosition::Side,
            show_shulker_boxes: true,
            show_bundles: false,
            show_other_containers: true,
            show_header_count: false,
            show_empty_slots: false,
            show_item_counts: true,
            color_themed: false,
            custom_bg_color: 0x1A2B3C,
            bg_opacity: 0.72,
            max_grid_columns: 6,
            hide_vanilla_bundle_grid: true,
        };
        let encoded = original.to_toml();
        let decoded = Config::from_toml(&encoded);
        assert_eq!(decoded, original);
    }

    #[test]
    fn corrupt_toml_falls_back_to_defaults_per_field() {
        let bad = r##"
            enabled = maybe
            preview_mode = "banana"
            lock_modifier = "bogus"
            custom_bg_color = "#nothex"
            bg_opacity = 9.0
            max_grid_columns = 99
            unknown_key = 42
            show_bundles = false # trailing comment
        "##;
        let parsed = Config::from_toml(bad);
        assert!(parsed.enabled);
        assert_eq!(parsed.preview_mode, PreviewMode::Always);
        assert_eq!(parsed.lock_modifier, LockKey::Control);
        assert!(!parsed.show_hints);
        assert_eq!(parsed.custom_bg_color, 0x241B2D);
        assert!((parsed.bg_opacity - 1.0).abs() < f64::EPSILON);
        assert_eq!(parsed.max_grid_columns, 12);
        assert!(!parsed.show_bundles);
    }

    #[test]
    fn active_view_respects_mode_and_modifier() {
        let cfg = Config::default();
        assert_eq!(cfg.active_view(false, false, false), Some(ViewMode::Compact));
        assert_eq!(cfg.active_view(true, false, false), Some(ViewMode::Full));

        let hold = Config {
            preview_mode: PreviewMode::HoldShift,
            compact_modifier: ModifierKey::Control,
            ..Config::default()
        };
        assert_eq!(hold.active_view(false, false, false), None);
        assert_eq!(hold.active_view(true, false, false), Some(ViewMode::Compact));
        assert_eq!(hold.active_view(true, true, false), Some(ViewMode::Full));

        let disabled = Config {
            enabled: false,
            ..Config::default()
        };
        assert_eq!(disabled.active_view(true, true, true), None);
    }

    #[test]
    fn footer_hint_respects_toggle_and_matches_configured_keys() {
        let default_cfg = Config::default();
        assert!(!default_cfg.show_hints);
        assert_eq!(default_cfg.footer_hint(ViewMode::Compact, false), None);

        let alt_cfg = Config {
            show_hints: true,
            compact_modifier: ModifierKey::Alt,
            lock_modifier: LockKey::Control,
            ..Config::default()
        };
        assert_eq!(
            alt_cfg.footer_hint(ViewMode::Compact, false),
            Some("Hold Alt: Full | Hold Ctrl: Lock".into())
        );
        assert_eq!(
            alt_cfg.footer_hint(ViewMode::Full, false),
            Some("Hold Alt: Compact | Hold Ctrl: Lock".into())
        );
        assert_eq!(
            alt_cfg.footer_hint(ViewMode::Full, true),
            Some("Locked (release Ctrl)".into())
        );

        let no_lock = Config {
            show_hints: true,
            compact_modifier: ModifierKey::Alt,
            lock_modifier: LockKey::Off,
            ..Config::default()
        };
        assert_eq!(
            no_lock.footer_hint(ViewMode::Compact, false),
            Some("Hold Alt: Full".into())
        );
    }

    #[test]
    fn lock_held_respects_enabled_and_off() {
        let cfg = Config::default();
        assert!(cfg.lock_held(false, true, false));
        assert!(!cfg.lock_held(true, false, true));

        let off = Config {
            lock_modifier: LockKey::Off,
            ..Config::default()
        };
        assert!(!off.lock_held(true, true, true));

        let disabled = Config {
            enabled: false,
            ..Config::default()
        };
        assert!(!disabled.lock_held(true, true, true));
    }
}