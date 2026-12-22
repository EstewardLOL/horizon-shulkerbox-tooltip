//! ShulkerBoxTooltip for Horizon (Minecraft 26.3, Nightly 2026-12-20 / c666da0).
//! Client-side sandboxed WebAssembly `.hmod` mod.

mod config;
mod container;
mod layout;
mod render;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use mod_api::{
    ClientHost, Compound, ConfigPath, Flow, Hooks, ItemResource, ItemStack, Registrar,
    RegistrationContext, RenderTooltipGatherComponentsEvent, RenderTooltipPreEvent,
    ScreenClosingEvent, ScreenRenderPostEvent, SettingChangedEvent, SettingSpec, SettingValue, Tag,
    Text, TooltipDisplay, TooltipElement, TooltipImageSource,
};

use config::{
    CAT_APPEARANCE, CAT_CONTAINERS, CAT_GENERAL, CONFIG_FILE_NAME, Config, KEY_BG_OPACITY,
    KEY_COLOR_THEMED, KEY_COMPACT_MODIFIER, KEY_CUSTOM_BG_COLOR, KEY_DEFAULT_VIEW, KEY_ENABLED,
    KEY_HIDE_VANILLA_BUNDLE_GRID, KEY_LOCK_MODIFIER, KEY_MAX_GRID_COLUMNS, KEY_POSITION,
    KEY_PREVIEW_MODE, KEY_SHIFT_TOGGLES_VIEW, KEY_SHOW_BUNDLES, KEY_SHOW_EMPTY_SLOTS,
    KEY_SHOW_HEADER_COUNT, KEY_SHOW_HINTS, KEY_SHOW_ITEM_COUNTS, KEY_SHOW_OTHER_CONTAINERS,
    KEY_SHOW_SHULKER_BOXES, LockKey, MOD_ID, ModifierKey, PreviewMode, PreviewPosition, ViewMode,
};
use container::{ContainerKind, ContainerStyle};
use layout::{GridLayout, LayoutRequest, build_grid_layout, grid_dimensions, group_items};
use render::{CardContent, RenderItem, draw_preview_card};

#[derive(Clone)]
struct LockedPreview {
    screen_id: String,
    screen_menu: Option<String>,
    title: String,
    title_argb: u32,
    badge: Option<String>,
    empty_label: Option<&'static str>,
    active_view: ViewMode,
    style: ContainerStyle,
    items: Vec<RenderItem>,
    layout: GridLayout,
}

#[derive(Default)]
struct Mod {
    config: Mutex<Config>,
    config_file_initialized: AtomicBool,
    locked: Mutex<Option<LockedPreview>>,
}

enum ExtractedContents {
    /// Fixed-slot container (`minecraft:container`), preserving exact slot indices.
    Slotted {
        capacity: usize,
        slots: Vec<(usize, ItemStack)>,
    },
    /// Sequential bundle list (`minecraft:bundle_contents`).
    Sequential(Vec<ItemStack>),
}

impl ExtractedContents {
    fn is_empty(&self) -> bool {
        match self {
            Self::Slotted { slots, .. } => slots.is_empty(),
            Self::Sequential(items) => items.is_empty(),
        }
    }
}

impl Mod {
    /// Always reads live settings from Options > Mods so UI changes apply immediately
    /// (preventing stale modifier labels or cached toggles), and creates the TOML file once.
    fn current_config(&self, host: &dyn ClientHost) -> Config {
        let cfg = read_settings_from_host(host);
        if !self.config_file_initialized.swap(true, Ordering::AcqRel) {
            ensure_config_file(host, &cfg);
        }
        if let Ok(mut guard) = self.config.lock() {
            *guard = cfg.clone();
        }
        cfg
    }

    fn clear_lock(&self) {
        if let Ok(mut guard) = self.locked.lock() {
            *guard = None;
        }
    }

    fn should_show_container(&self, cfg: &Config, kind: ContainerKind) -> bool {
        match kind {
            ContainerKind::ShulkerBox => cfg.show_shulker_boxes,
            ContainerKind::Bundle => cfg.show_bundles,
            ContainerKind::OtherContainer => cfg.show_other_containers,
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        // --- General ---
        let _ = r.register_setting(
            SettingSpec::toggle(KEY_ENABLED, "shulkerboxtooltip.setting.enabled", true)
                .tooltip("shulkerboxtooltip.setting.enabled.tooltip"),
        );
        let _ = r.categorize_setting(KEY_ENABLED, CAT_GENERAL);

        let _ = r.register_setting(
            SettingSpec::choice(
                KEY_PREVIEW_MODE,
                "shulkerboxtooltip.setting.preview_mode",
                [
                    "shulkerboxtooltip.preview_mode.always",
                    "shulkerboxtooltip.preview_mode.hold_shift",
                    "shulkerboxtooltip.preview_mode.never",
                ],
                0,
            )
            .tooltip("shulkerboxtooltip.setting.preview_mode.tooltip"),
        );
        let _ = r.categorize_setting(KEY_PREVIEW_MODE, CAT_GENERAL);

        let _ = r.register_setting(
            SettingSpec::choice(
                KEY_DEFAULT_VIEW,
                "shulkerboxtooltip.setting.default_view",
                [
                    "shulkerboxtooltip.default_view.compact",
                    "shulkerboxtooltip.default_view.full",
                ],
                0,
            )
            .tooltip("shulkerboxtooltip.setting.default_view.tooltip"),
        );
        let _ = r.categorize_setting(KEY_DEFAULT_VIEW, CAT_GENERAL);

        let _ = r.register_setting(
            SettingSpec::toggle(
                KEY_SHIFT_TOGGLES_VIEW,
                "shulkerboxtooltip.setting.shift_toggles_view",
                true,
            )
            .tooltip("shulkerboxtooltip.setting.shift_toggles_view.tooltip"),
        );
        let _ = r.categorize_setting(KEY_SHIFT_TOGGLES_VIEW, CAT_GENERAL);

        let _ = r.register_setting(
            SettingSpec::choice(
                KEY_COMPACT_MODIFIER,
                "shulkerboxtooltip.setting.compact_modifier",
                [
                    "shulkerboxtooltip.modifier.shift",
                    "shulkerboxtooltip.modifier.control",
                    "shulkerboxtooltip.modifier.alt",
                ],
                0,
            )
            .tooltip("shulkerboxtooltip.setting.compact_modifier.tooltip"),
        );
        let _ = r.categorize_setting(KEY_COMPACT_MODIFIER, CAT_GENERAL);
        let _ = r.show_setting_when_choice(
            KEY_COMPACT_MODIFIER,
            KEY_SHIFT_TOGGLES_VIEW,
            SettingValue::Toggle(true),
        );

        let _ = r.register_setting(
            SettingSpec::choice(
                KEY_LOCK_MODIFIER,
                "shulkerboxtooltip.setting.lock_modifier",
                [
                    "shulkerboxtooltip.lock.control",
                    "shulkerboxtooltip.lock.alt",
                    "shulkerboxtooltip.lock.shift",
                    "shulkerboxtooltip.lock.off",
                ],
                0,
            )
            .tooltip("shulkerboxtooltip.setting.lock_modifier.tooltip"),
        );
        let _ = r.categorize_setting(KEY_LOCK_MODIFIER, CAT_GENERAL);

        let _ = r.register_setting(
            SettingSpec::toggle(KEY_SHOW_HINTS, "shulkerboxtooltip.setting.show_hints", false)
                .tooltip("shulkerboxtooltip.setting.show_hints.tooltip"),
        );
        let _ = r.categorize_setting(KEY_SHOW_HINTS, CAT_GENERAL);

        let _ = r.register_setting(
            SettingSpec::choice(
                KEY_POSITION,
                "shulkerboxtooltip.setting.position",
                [
                    "shulkerboxtooltip.position.below",
                    "shulkerboxtooltip.position.above",
                    "shulkerboxtooltip.position.side",
                ],
                0,
            )
            .tooltip("shulkerboxtooltip.setting.position.tooltip"),
        );
        let _ = r.categorize_setting(KEY_POSITION, CAT_GENERAL);

        // --- Containers ---
        let _ = r.register_setting(
            SettingSpec::toggle(
                KEY_SHOW_SHULKER_BOXES,
                "shulkerboxtooltip.setting.show_shulker_boxes",
                true,
            )
            .tooltip("shulkerboxtooltip.setting.show_shulker_boxes.tooltip"),
        );
        let _ = r.categorize_setting(KEY_SHOW_SHULKER_BOXES, CAT_CONTAINERS);

        let _ = r.register_setting(
            SettingSpec::toggle(
                KEY_SHOW_BUNDLES,
                "shulkerboxtooltip.setting.show_bundles",
                true,
            )
            .tooltip("shulkerboxtooltip.setting.show_bundles.tooltip"),
        );
        let _ = r.categorize_setting(KEY_SHOW_BUNDLES, CAT_CONTAINERS);

        let _ = r.register_setting(
            SettingSpec::toggle(
                KEY_SHOW_OTHER_CONTAINERS,
                "shulkerboxtooltip.setting.show_other_containers",
                true,
            )
            .tooltip("shulkerboxtooltip.setting.show_other_containers.tooltip"),
        );
        let _ = r.categorize_setting(KEY_SHOW_OTHER_CONTAINERS, CAT_CONTAINERS);

        let _ = r.register_setting(
            SettingSpec::toggle(
                KEY_SHOW_HEADER_COUNT,
                "shulkerboxtooltip.setting.show_header_count",
                true,
            )
            .tooltip("shulkerboxtooltip.setting.show_header_count.tooltip"),
        );
        let _ = r.categorize_setting(KEY_SHOW_HEADER_COUNT, CAT_CONTAINERS);

        let _ = r.register_setting(
            SettingSpec::toggle(
                KEY_SHOW_EMPTY_SLOTS,
                "shulkerboxtooltip.setting.show_empty_slots",
                true,
            )
            .tooltip("shulkerboxtooltip.setting.show_empty_slots.tooltip"),
        );
        let _ = r.categorize_setting(KEY_SHOW_EMPTY_SLOTS, CAT_CONTAINERS);

        let _ = r.register_setting(
            SettingSpec::toggle(
                KEY_SHOW_ITEM_COUNTS,
                "shulkerboxtooltip.setting.show_item_counts",
                true,
            )
            .tooltip("shulkerboxtooltip.setting.show_item_counts.tooltip"),
        );
        let _ = r.categorize_setting(KEY_SHOW_ITEM_COUNTS, CAT_CONTAINERS);

        // --- Appearance ---
        let _ = r.register_setting(
            SettingSpec::toggle(
                KEY_COLOR_THEMED,
                "shulkerboxtooltip.setting.color_themed",
                true,
            )
            .tooltip("shulkerboxtooltip.setting.color_themed.tooltip"),
        );
        let _ = r.categorize_setting(KEY_COLOR_THEMED, CAT_APPEARANCE);

        let _ = r.register_setting(
            SettingSpec::color(
                KEY_CUSTOM_BG_COLOR,
                "shulkerboxtooltip.setting.custom_bg_color",
                0x241B2D,
            )
            .tooltip("shulkerboxtooltip.setting.custom_bg_color.tooltip"),
        );
        let _ = r.categorize_setting(KEY_CUSTOM_BG_COLOR, CAT_APPEARANCE);
        let _ = r.show_setting_when_choice(
            KEY_CUSTOM_BG_COLOR,
            KEY_COLOR_THEMED,
            SettingValue::Toggle(false),
        );

        let _ = r.register_setting(
            SettingSpec::range(
                KEY_BG_OPACITY,
                "shulkerboxtooltip.setting.bg_opacity",
                0.3,
                1.0,
                0.02,
                0.94,
            )
            .tooltip("shulkerboxtooltip.setting.bg_opacity.tooltip"),
        );
        let _ = r.categorize_setting(KEY_BG_OPACITY, CAT_APPEARANCE);

        let _ = r.register_setting(
            SettingSpec::range(
                KEY_MAX_GRID_COLUMNS,
                "shulkerboxtooltip.setting.max_grid_columns",
                3.0,
                12.0,
                1.0,
                9.0,
            )
            .tooltip("shulkerboxtooltip.setting.max_grid_columns.tooltip"),
        );
        let _ = r.categorize_setting(KEY_MAX_GRID_COLUMNS, CAT_APPEARANCE);

        let _ = r.register_setting(
            SettingSpec::toggle(
                KEY_HIDE_VANILLA_BUNDLE_GRID,
                "shulkerboxtooltip.setting.hide_vanilla_bundle_grid",
                true,
            )
            .tooltip("shulkerboxtooltip.setting.hide_vanilla_bundle_grid.tooltip"),
        );
        let _ = r.categorize_setting(KEY_HIDE_VANILLA_BUNDLE_GRID, CAT_APPEARANCE);
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _event: &mut mod_api::ClientSetupEvent) {
        let _ = host.set_translations("en_us", &config::translations());
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, _event: &mut SettingChangedEvent<'_>) {
        let updated = read_settings_from_host(host);
        if let Ok(mut guard) = self.config.lock() {
            *guard = updated.clone();
        }
        self.config_file_initialized.store(true, Ordering::Release);
        save_config_file(host, &updated);
    }

    fn screen_closing(&self, _host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        self.clear_lock();
    }

    fn render_tooltip_gather_components(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderTooltipGatherComponentsEvent<'_>,
    ) -> Flow {
        if !host.on(MOD_ID) {
            return Flow::Continue;
        }
        let cfg = self.current_config(host);
        if !cfg.enabled || !cfg.show_bundles || !cfg.hide_vanilla_bundle_grid {
            return Flow::Continue;
        }
        let mods = host.modifiers();
        if cfg
            .active_view(mods.shift(), mods.control(), mods.alt())
            .is_none()
        {
            return Flow::Continue;
        }

        let item_id = event.stack.item().id(host);
        let is_bundle = matches!(
            container::classify_item(&item_id),
            Some((ContainerKind::Bundle, _))
        ) || find_component(event.stack, "minecraft:bundle_contents").is_some();

        if is_bundle {
            event.elements.retain(|el| {
                !matches!(
                    el,
                    TooltipElement::Image(img) if matches!(img.source, TooltipImageSource::Bundle(_))
                )
            });
        }
        Flow::Continue
    }

    fn render_tooltip_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderTooltipPreEvent<'_>,
    ) -> Flow {
        if !host.on(MOD_ID) {
            self.clear_lock();
            return Flow::Continue;
        }

        let cfg = self.current_config(host);
        let mods = host.modifiers();
        let lock_held = cfg.lock_held(mods.shift(), mods.control(), mods.alt());

        // If a preview is already locked and the lock key is still held, suppress background tooltips
        // so `screen_render_post` owns the locked card and inner-item hover tooltips cleanly.
        if lock_held {
            let has_lock = self.locked.lock().is_ok_and(|g| g.is_some());
            if has_lock {
                return Flow::Cancel;
            }
        } else {
            self.clear_lock();
        }

        let Some(stack) = event.stack else {
            return Flow::Continue;
        };

        let Some(active_view) = cfg.active_view(mods.shift(), mods.control(), mods.alt()) else {
            return Flow::Continue;
        };

        let item_id = stack.item().id(host);
        let classified = container::classify_item(&item_id);
        let display = TooltipDisplay::for_stack(stack);

        let (kind, base_style) = match classified {
            Some((k, s)) => (k, s),
            None => {
                // Allow unknown/modded items that carry container or bundle NBT data.
                if find_component(stack, "minecraft:container").is_some() {
                    (
                        ContainerKind::OtherContainer,
                        container::fallback_container_style(27),
                    )
                } else if find_component(stack, "minecraft:bundle_contents").is_some() {
                    (ContainerKind::Bundle, container::fallback_bundle_style())
                } else {
                    return Flow::Continue;
                }
            }
        };

        if !self.should_show_container(&cfg, kind) {
            return Flow::Continue;
        }

        // Respect hidden component flags from minecraft:tooltip_display.
        let component_name = match kind {
            ContainerKind::Bundle => "minecraft:bundle_contents",
            ContainerKind::ShulkerBox | ContainerKind::OtherContainer => "minecraft:container",
        };
        if !display.shows(component_name) {
            return Flow::Continue;
        }

        let contents = extract_contents(host, stack, kind, base_style.default_slots);

        // Only hijack "OtherContainer" tooltips when they actually contain data (skip empty chests).
        if matches!(kind, ContainerKind::OtherContainer) && contents.is_empty() {
            return Flow::Continue;
        }

        let style = if cfg.color_themed {
            base_style
        } else {
            base_style.with_override_bg(cfg.custom_bg_color)
        };

        let (render_items, cols, rows, slot_items, badge_text) = match (&contents, active_view) {
            (ExtractedContents::Slotted { capacity, slots }, ViewMode::Full) => {
                let items: Vec<RenderItem> = slots
                    .iter()
                    .map(|(_, s)| RenderItem {
                        total_count: u64::from(s.count()),
                        stack: s.clone(),
                    })
                    .collect();
                let total_cells = (*capacity).max(1);
                let mut cell_map = vec![None; total_cells];
                for (item_idx, (slot_idx, _)) in slots.iter().enumerate() {
                    if *slot_idx < total_cells {
                        cell_map[*slot_idx] = Some(item_idx);
                    }
                }
                let forced_cols = if total_cells == 27 || total_cells == 9 {
                    Some(9)
                } else if total_cells <= 5 {
                    Some(total_cells)
                } else {
                    Some(cfg.clamped_columns())
                };
                let (cols, rows) = if slots.is_empty() {
                    (0, 0)
                } else {
                    grid_dimensions(total_cells, cfg.clamped_columns(), forced_cols)
                };
                let badge = if cfg.show_header_count {
                    Some(format!("{}/{capacity}", slots.len()))
                } else {
                    None
                };
                (items, cols, rows, cell_map, badge)
            }
            (ExtractedContents::Slotted { capacity, slots }, ViewMode::Compact) => {
                let grouped = group_items(
                    slots.iter().map(|(_, s)| (s.clone(), u64::from(s.count()))),
                    |a, b| a.is_stackable_with(b),
                );
                let items: Vec<RenderItem> = grouped
                    .into_iter()
                    .map(|(s, total)| RenderItem {
                        stack: s,
                        total_count: total,
                    })
                    .collect();
                let (cols, rows) = grid_dimensions(items.len(), cfg.clamped_columns(), None);
                let cell_map: Vec<Option<usize>> = (0..items.len()).map(Some).collect();
                let badge = if cfg.show_header_count {
                    Some(format!("{}/{capacity}", slots.len()))
                } else {
                    None
                };
                (items, cols, rows, cell_map, badge)
            }
            (ExtractedContents::Sequential(raw_items), ViewMode::Full) => {
                let items: Vec<RenderItem> = raw_items
                    .iter()
                    .map(|s| RenderItem {
                        total_count: u64::from(s.count()),
                        stack: s.clone(),
                    })
                    .collect();
                let (cols, rows) = grid_dimensions(items.len(), cfg.clamped_columns(), None);
                let cell_map: Vec<Option<usize>> = (0..items.len()).map(Some).collect();
                let badge = if cfg.show_header_count {
                    let sum: u64 = items.iter().map(|i| i.total_count).sum();
                    Some(format!("{sum}"))
                } else {
                    None
                };
                (items, cols, rows, cell_map, badge)
            }
            (ExtractedContents::Sequential(raw_items), ViewMode::Compact) => {
                let grouped = group_items(
                    raw_items.iter().map(|s| (s.clone(), u64::from(s.count()))),
                    |a, b| a.is_stackable_with(b),
                );
                let items: Vec<RenderItem> = grouped
                    .into_iter()
                    .map(|(s, total)| RenderItem {
                        stack: s,
                        total_count: total,
                    })
                    .collect();
                let (cols, rows) = grid_dimensions(items.len(), cfg.clamped_columns(), None);
                let cell_map: Vec<Option<usize>> = (0..items.len()).map(Some).collect();
                let badge = if cfg.show_header_count {
                    let sum: u64 = items.iter().map(|i| i.total_count).sum();
                    Some(format!("{sum}"))
                } else {
                    None
                };
                (items, cols, rows, cell_map, badge)
            }
        };

        let (title, title_argb) = match event.elements.first() {
            Some(TooltipElement::Text(t, color)) => {
                let plain = host
                    .text_string(t)
                    .unwrap_or_else(|_| host.hover_name(stack));
                let argb = if *color == u32::MAX || (*color >> 24) == 0 {
                    0xFFFF_FFFF
                } else {
                    *color
                };
                (plain, argb)
            }
            _ => (host.hover_name(stack), 0xFFFF_FFFF),
        };

        let empty_label = if contents.is_empty() {
            Some("Empty")
        } else {
            None
        };
        let hint = if !contents.is_empty() {
            cfg.footer_hint(active_view, lock_held)
        } else {
            None
        };

        let title_w = event.draw.text_width(&title);
        let badge_w = badge_text.as_deref().map(|b| event.draw.text_width(b));
        let hint_w = hint.as_deref().map(|h| event.draw.text_width(h));
        let empty_label_w = empty_label.map(|e| event.draw.text_width(e));

        let layout = build_grid_layout(LayoutRequest {
            title_w,
            badge_w,
            hint_w,
            empty_label_w,
            cols,
            rows,
            slot_items,
            anchor_x: event.place.x as f32,
            anchor_y: event.place.y as f32,
            screen_w: event.screen_width as f32,
            screen_h: event.screen_height as f32,
            position: cfg.position,
        });

        // If the lock modifier is held, snapshot this card so `screen_render_post` renders it
        // in place and lets the player hover inner items to inspect their full tooltips.
        if lock_held && !contents.is_empty() {
            if let Some(screen) = host.current_screen() {
                if let Ok(mut guard) = self.locked.lock() {
                    *guard = Some(LockedPreview {
                        screen_id: screen.id,
                        screen_menu: screen.menu,
                        title,
                        title_argb,
                        badge: badge_text,
                        empty_label,
                        active_view,
                        style,
                        items: render_items,
                        layout,
                    });
                }
                return Flow::Cancel;
            }
        }

        draw_preview_card(
            event.draw,
            &CardContent {
                title: &title,
                title_argb,
                badge: badge_text.as_deref(),
                hint: hint.as_deref(),
                empty_label,
                style,
                bg_alpha: cfg.bg_alpha(),
                show_item_counts: cfg.show_item_counts,
                show_empty_slots: cfg.show_empty_slots && active_view == ViewMode::Full,
                locked: false,
                hovered_cell: None,
                items: &render_items,
                layout: &layout,
            },
        );

        // Always replace the vanilla container text tooltip with our preview card.
        Flow::Cancel
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if !host.on(MOD_ID) {
            self.clear_lock();
            return;
        }
        let cfg = self.current_config(host);
        let mods = host.modifiers();
        if !cfg.lock_held(mods.shift(), mods.control(), mods.alt()) {
            self.clear_lock();
            return;
        }

        let locked = match self.locked.lock() {
            Ok(guard) => guard.clone(),
            Err(_) => return,
        };
        let Some(locked) = locked else {
            return;
        };

        // Clear immediately if the player moved to a different screen or menu.
        if locked.screen_id != event.screen.id
            || locked.screen_menu.as_deref() != event.screen.menu
        {
            self.clear_lock();
            return;
        }

        let hovered = locked.layout.hovered_occupied_cell(event.screen.mouse);
        let hint = cfg.footer_hint(locked.active_view, true);

        draw_preview_card(
            event.draw,
            &CardContent {
                title: &locked.title,
                title_argb: locked.title_argb,
                badge: locked.badge.as_deref(),
                hint: hint.as_deref(),
                empty_label: locked.empty_label,
                style: locked.style,
                bg_alpha: cfg.bg_alpha(),
                show_item_counts: cfg.show_item_counts,
                show_empty_slots: cfg.show_empty_slots && locked.active_view == ViewMode::Full,
                locked: true,
                hovered_cell: hovered.map(|(cell_idx, _)| cell_idx),
                items: &locked.items,
                layout: &locked.layout,
            },
        );

        // Draw the full vanilla tooltip for whichever inner item the mouse is hovering.
        if let Some((_, item_idx)) = hovered
            && let Some(item) = locked.items.get(item_idx)
        {
            let advanced = host.gui_options().advanced_item_tooltips;
            let creative = event.screen.id == "creative";
            if let Some(elements) = ItemResource::of(&item.stack).tooltip(host, advanced, creative)
            {
                let lines: Vec<Text> = elements
                    .into_iter()
                    .filter_map(|el| match el {
                        TooltipElement::Text(t, _) => Some(t),
                        TooltipElement::Image(_) => None,
                    })
                    .collect();
                if !lines.is_empty() {
                    let _ = event.draw.gui_tooltip(&lines, event.screen.mouse);
                }
            }
        }
    }
}

fn find_component<'a>(stack: &'a ItemStack, id: &str) -> Option<&'a Tag> {
    let patch = stack.components()?.as_nbt();
    let removal = format!("!{id}");
    if patch.iter().any(|(k, _)| k.to_string_lossy() == removal) {
        return None;
    }
    patch
        .iter()
        .find(|(k, _)| k.to_string_lossy() == id)
        .map(|(_, tag)| tag)
}

fn tag_to_usize(tag: &Tag) -> Option<usize> {
    let v = match tag {
        Tag::Byte(b) => i64::from(*b),
        Tag::Short(s) => i64::from(*s),
        Tag::Int(i) => i64::from(*i),
        Tag::Long(l) => *l,
        _ => return None,
    };
    usize::try_from(v).ok()
}

fn compound_get<'a>(compound: &'a Compound, target: &str) -> Option<&'a Tag> {
    compound
        .iter()
        .find(|(k, _)| k.to_string_lossy() == target)
        .map(|(_, v)| v)
}

fn extract_contents(
    host: &dyn ClientHost,
    stack: &ItemStack,
    kind: ContainerKind,
    default_capacity: usize,
) -> ExtractedContents {
    match kind {
        ContainerKind::Bundle => {
            let mut items = Vec::new();
            if let Some(Tag::List(entries)) = find_component(stack, "minecraft:bundle_contents") {
                for entry in entries.iter().take(256) {
                    if let Tag::Compound(item_nbt) = entry
                        && let Some(inner) = ItemStack::from_nbt(host, item_nbt)
                    {
                        items.push(inner);
                    }
                }
            }
            ExtractedContents::Sequential(items)
        }
        ContainerKind::ShulkerBox | ContainerKind::OtherContainer => {
            let mut slots = Vec::new();
            let mut max_slot = default_capacity;
            if let Some(Tag::List(entries)) = find_component(stack, "minecraft:container") {
                for (fallback_idx, entry) in entries.iter().take(256).enumerate() {
                    let Tag::Compound(entry_nbt) = entry else {
                        continue;
                    };
                    let slot_idx = compound_get(entry_nbt, "slot")
                        .and_then(tag_to_usize)
                        .unwrap_or(fallback_idx);
                    if let Some(Tag::Compound(item_nbt)) = compound_get(entry_nbt, "item")
                        && let Some(inner) = ItemStack::from_nbt(host, item_nbt)
                    {
                        max_slot = max_slot.max(slot_idx.saturating_add(1));
                        slots.push((slot_idx, inner));
                    }
                }
            }
            slots.sort_by_key(|(idx, _)| *idx);
            ExtractedContents::Slotted {
                capacity: max_slot.max(1),
                slots,
            }
        }
    }
}

fn read_settings_from_host(host: &dyn ClientHost) -> Config {
    let d = Config::default();
    Config {
        enabled: host.setting_bool(KEY_ENABLED).unwrap_or(d.enabled),
        preview_mode: host
            .setting_choice(KEY_PREVIEW_MODE)
            .map(|i| PreviewMode::from_index(i as usize))
            .unwrap_or(d.preview_mode),
        default_view: host
            .setting_choice(KEY_DEFAULT_VIEW)
            .map(|i| ViewMode::from_index(i as usize))
            .unwrap_or(d.default_view),
        shift_toggles_view: host
            .setting_bool(KEY_SHIFT_TOGGLES_VIEW)
            .unwrap_or(d.shift_toggles_view),
        compact_modifier: host
            .setting_choice(KEY_COMPACT_MODIFIER)
            .map(|i| ModifierKey::from_index(i as usize))
            .unwrap_or(d.compact_modifier),
        lock_modifier: host
            .setting_choice(KEY_LOCK_MODIFIER)
            .map(|i| LockKey::from_index(i as usize))
            .unwrap_or(d.lock_modifier),
        show_hints: host.setting_bool(KEY_SHOW_HINTS).unwrap_or(d.show_hints),
        position: host
            .setting_choice(KEY_POSITION)
            .map(|i| PreviewPosition::from_index(i as usize))
            .unwrap_or(d.position),
        show_shulker_boxes: host
            .setting_bool(KEY_SHOW_SHULKER_BOXES)
            .unwrap_or(d.show_shulker_boxes),
        show_bundles: host
            .setting_bool(KEY_SHOW_BUNDLES)
            .unwrap_or(d.show_bundles),
        show_other_containers: host
            .setting_bool(KEY_SHOW_OTHER_CONTAINERS)
            .unwrap_or(d.show_other_containers),
        show_header_count: host
            .setting_bool(KEY_SHOW_HEADER_COUNT)
            .unwrap_or(d.show_header_count),
        show_empty_slots: host
            .setting_bool(KEY_SHOW_EMPTY_SLOTS)
            .unwrap_or(d.show_empty_slots),
        show_item_counts: host
            .setting_bool(KEY_SHOW_ITEM_COUNTS)
            .unwrap_or(d.show_item_counts),
        color_themed: host
            .setting_bool(KEY_COLOR_THEMED)
            .unwrap_or(d.color_themed),
        custom_bg_color: host
            .setting_color(KEY_CUSTOM_BG_COLOR)
            .unwrap_or(d.custom_bg_color),
        bg_opacity: host
            .setting_f64(KEY_BG_OPACITY)
            .unwrap_or(d.bg_opacity)
            .clamp(0.3, 1.0),
        max_grid_columns: host
            .setting_f64(KEY_MAX_GRID_COLUMNS)
            .map(|v| (v.round() as isize).clamp(3, 12) as usize)
            .unwrap_or(d.max_grid_columns),
        hide_vanilla_bundle_grid: host
            .setting_bool(KEY_HIDE_VANILLA_BUNDLE_GRID)
            .unwrap_or(d.hide_vanilla_bundle_grid),
    }
}

fn ensure_config_file(host: &dyn ClientHost, cfg: &Config) {
    if let Ok(path) = ConfigPath::new(CONFIG_FILE_NAME)
        && host.config_files().read(&path).is_err()
    {
        let _ = host.config_files().write(&path, cfg.to_toml().as_bytes());
    }
}

fn save_config_file(host: &dyn ClientHost, cfg: &Config) {
    if let Ok(path) = ConfigPath::new(CONFIG_FILE_NAME) {
        let _ = host.config_files().write(&path, cfg.to_toml().as_bytes());
    }
}