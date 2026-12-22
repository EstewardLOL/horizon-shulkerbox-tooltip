//! GUI drawing routines for the ShulkerBoxTooltip preview card.

use mod_api::{DrawContext, ItemStack};

use crate::container::ContainerStyle;
use crate::layout::{GridLayout, format_count};

pub fn argb(rgb: u32, alpha: u8) -> u32 {
    ((alpha as u32) << 24) | (rgb & 0x00FF_FFFF)
}

/// A resolved item ready to draw inside one preview slot cell.
#[derive(Clone)]
pub struct RenderItem {
    pub stack: ItemStack,
    pub total_count: u64,
}

pub struct CardContent<'a> {
    pub title: &'a str,
    pub title_argb: u32,
    pub badge: Option<&'a str>,
    pub hint: Option<&'a str>,
    pub empty_label: Option<&'a str>,
    pub style: ContainerStyle,
    pub bg_alpha: u8,
    pub show_item_counts: bool,
    pub show_empty_slots: bool,
    pub locked: bool,
    pub hovered_cell: Option<usize>,
    pub items: &'a [RenderItem],
    pub layout: &'a GridLayout,
}

/// Draw the complete color-matched preview card with shadow, gradient border, beveled slots,
/// real item icons, stack count labels, lock indicator, and hovered-slot highlight.
pub fn draw_preview_card(draw: &mut dyn DrawContext, content: &CardContent<'_>) {
    let [x, y, w, h] = content.layout.panel_rect;
    let s = content.style;
    let bg = argb(s.bg_rgb, content.bg_alpha);
    let border_top = if content.locked {
        argb(s.accent_rgb, 0xFF)
    } else {
        argb(s.border_top_rgb, 0xF5)
    };
    let border_bottom = argb(s.border_bottom_rgb, 0xF5);
    let outer_edge = argb(0x0B0810, content.bg_alpha.saturating_add(16));

    // Soft outer drop shadow.
    draw.fill([x + 1.0, y + 1.0, w, h], 0x5500_0000);

    // Outer dark frame (gives clean rounded-corner tooltip feel).
    draw.fill([x, y - 1.0, w, h + 2.0], outer_edge);
    draw.fill([x - 1.0, y, w + 2.0, h], outer_edge);

    // Main tinted background fill.
    draw.fill([x, y, w, h], bg);

    // Inner color-matched 1px gradient frame (brighter top edge while locked).
    draw.fill([x + 1.0, y + 1.0, w - 2.0, 1.0], border_top);
    draw.fill([x + 1.0, y + h - 2.0, w - 2.0, 1.0], border_bottom);
    draw.fill_gradient([x + 1.0, y + 2.0, 1.0, h - 4.0], border_top, border_bottom);
    draw.fill_gradient(
        [x + w - 2.0, y + 2.0, 1.0, h - 4.0],
        border_top,
        border_bottom,
    );

    // Title & optional count badge.
    draw.text(
        content.title,
        content.layout.header_pos,
        content.title_argb,
        true,
    );
    if let (Some(badge), Some(pos)) = (content.badge, content.layout.badge_pos) {
        draw.text(badge, pos, argb(s.accent_rgb, 0xFF), true);
    }

    // Empty label (when container has no items to show).
    if let (Some(empty), Some(pos)) = (content.empty_label, content.layout.empty_text_pos) {
        draw.text(empty, pos, 0xFFA0_A0A0, true);
    }

    // Slot grid.
    let slot_bg = argb(s.slot_bg_rgb, 0xE8);
    let slot_shadow = argb(s.slot_shadow_rgb, 0xF0);
    let slot_highlight = argb(s.slot_highlight_rgb, 0xC8);

    for (cell_idx, cell) in content.layout.cells.iter().enumerate() {
        let occupied = cell.item_index.is_some();
        if !occupied && !content.show_empty_slots {
            continue;
        }
        let [fx, fy, fw, fh] = cell.frame_rect;

        // Recessed Minecraft-style slot frame.
        draw.fill([fx, fy, fw, fh], slot_bg);
        draw.fill([fx, fy, fw, 1.0], slot_shadow);
        draw.fill([fx, fy, 1.0, fh], slot_shadow);
        draw.fill([fx, fy + fh - 1.0, fw, 1.0], slot_highlight);
        draw.fill([fx + fw - 1.0, fy, 1.0, fh], slot_highlight);

        if let Some(item_idx) = cell.item_index
            && let Some(item) = content.items.get(item_idx)
        {
            if content.show_item_counts {
                let count_str = format_count(item.total_count);
                match count_str.as_deref() {
                    Some(text) => draw.gui_draw_item_with(&item.stack, cell.icon_at, Some(text)),
                    None => draw.gui_draw_item_with(&item.stack, cell.icon_at, Some("")),
                }
            } else {
                draw.gui_draw_item_with(&item.stack, cell.icon_at, Some(""));
            }
        }

        // Translucent hover highlight when inspecting an item inside a locked preview.
        if content.hovered_cell == Some(cell_idx) {
            draw.fill([fx + 1.0, fy + 1.0, fw - 2.0, fh - 2.0], 0x44FF_FFFF);
        }
    }

    // Subtle footer hint (only shown when Show Hints is ON).
    if let (Some(hint), Some(pos)) = (content.hint, content.layout.hint_pos) {
        draw.text(hint, pos, 0xFF9E_9EA8, true);
    }
}