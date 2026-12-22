//! Pure grid layout, item grouping, count formatting, hit-testing, and screen-clamping geometry.

use crate::config::PreviewPosition;

pub const PAD_X: f32 = 6.0;
pub const PAD_Y: f32 = 6.0;
pub const HEADER_HEIGHT: f32 = 12.0;
pub const HEADER_GAP: f32 = 3.0;
pub const HINT_HEIGHT: f32 = 10.0;
pub const HINT_GAP: f32 = 3.0;
pub const SLOT_STEP: f32 = 18.0;
pub const SCREEN_MARGIN: f32 = 4.0;
pub const CURSOR_OFFSET_X: f32 = 12.0;
pub const CURSOR_OFFSET_Y: f32 = 12.0;

#[derive(Clone, Debug, PartialEq)]
pub struct SlotCell {
    /// Outer slot frame `[x, y, w, h]` in GUI pixels (18x18).
    pub frame_rect: [f32; 4],
    /// Top-left position `[x, y]` for the 16x16 item icon.
    pub icon_at: [f32; 2],
    /// Index into the caller's renderable item list, if occupied.
    pub item_index: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GridLayout {
    pub panel_rect: [f32; 4],
    pub header_pos: [f32; 2],
    pub badge_pos: Option<[f32; 2]>,
    pub hint_pos: Option<[f32; 2]>,
    pub empty_text_pos: Option<[f32; 2]>,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<SlotCell>,
}

impl GridLayout {
    /// Returns the index into `cells` (and its `item_index`) for the occupied slot under `point`.
    pub fn hovered_occupied_cell(&self, point: [f32; 2]) -> Option<(usize, usize)> {
        self.cells.iter().enumerate().find_map(|(cell_idx, cell)| {
            let item_idx = cell.item_index?;
            if point_in_rect(point, cell.frame_rect) {
                Some((cell_idx, item_idx))
            } else {
                None
            }
        })
    }
}

pub fn point_in_rect([px, py]: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    px >= x && px < x + w && py >= y && py < y + h
}

/// Format an item stack count cleanly for a 16x16 slot overlay.
/// Returns `None` for `1` (matching vanilla) or `0`.
pub fn format_count(count: u64) -> Option<String> {
    match count {
        0 | 1 => None,
        2..=999 => Some(count.to_string()),
        1_000..=9_999 => {
            let tenths = count / 100;
            if tenths % 10 == 0 {
                Some(format!("{}k", tenths / 10))
            } else {
                Some(format!("{}.{}k", tenths / 10, tenths % 10))
            }
        }
        10_000..=999_999 => Some(format!("{}k", count / 1_000)),
        _ => Some(format!("{}m", count / 1_000_000)),
    }
}

/// Group items sequentially using caller-supplied stack equality predicate.
/// Returns `(representative, summed_count)` in first-seen order.
pub fn group_items<T>(
    items: impl IntoIterator<Item = (T, u64)>,
    mut can_merge: impl FnMut(&T, &T) -> bool,
) -> Vec<(T, u64)> {
    let mut grouped: Vec<(T, u64)> = Vec::new();
    for (item, count) in items {
        if count == 0 {
            continue;
        }
        if let Some((_, existing)) = grouped.iter_mut().find(|(rep, _)| can_merge(rep, &item)) {
            *existing = existing.saturating_add(count);
        } else {
            grouped.push((item, count));
        }
    }
    grouped
}

/// Compute grid dimensions `(cols, rows)` for a given cell count and column cap.
pub fn grid_dimensions(
    cell_count: usize,
    max_cols: usize,
    force_width: Option<usize>,
) -> (usize, usize) {
    if cell_count == 0 {
        return (0, 0);
    }
    let cols = if let Some(forced) = force_width {
        forced.max(1)
    } else {
        cell_count.min(max_cols.max(1))
    };
    let rows = cell_count.div_ceil(cols);
    (cols, rows)
}

/// Compute the top-left corner `[x, y]` of a `w x h` preview panel anchored to `(anchor_x, anchor_y)`,
/// clamped cleanly inside the viewport `[SCREEN_MARGIN, screen_w - w - SCREEN_MARGIN]`.
pub fn place_panel(
    anchor_x: f32,
    anchor_y: f32,
    panel_w: f32,
    panel_h: f32,
    screen_w: f32,
    screen_h: f32,
    position: PreviewPosition,
) -> [f32; 2] {
    let (mut x, mut y) = match position {
        PreviewPosition::Below => (anchor_x + CURSOR_OFFSET_X, anchor_y + CURSOR_OFFSET_Y),
        PreviewPosition::Above => (anchor_x + CURSOR_OFFSET_X, anchor_y - panel_h - 8.0),
        PreviewPosition::Side => (anchor_x + CURSOR_OFFSET_X + 6.0, anchor_y - 4.0),
    };

    // Flip horizontally if overflowing right edge when anchored near right side of screen.
    if x + panel_w + SCREEN_MARGIN > screen_w && anchor_x - panel_w - CURSOR_OFFSET_X >= SCREEN_MARGIN
    {
        x = anchor_x - panel_w - CURSOR_OFFSET_X;
    }

    // Flip vertically if overflowing bottom edge.
    if y + panel_h + SCREEN_MARGIN > screen_h && anchor_y - panel_h - 8.0 >= SCREEN_MARGIN {
        y = anchor_y - panel_h - 8.0;
    }

    let max_x = (screen_w - panel_w - SCREEN_MARGIN).max(SCREEN_MARGIN);
    let max_y = (screen_h - panel_h - SCREEN_MARGIN).max(SCREEN_MARGIN);
    [x.clamp(SCREEN_MARGIN, max_x), y.clamp(SCREEN_MARGIN, max_y)]
}

#[derive(Clone, Debug)]
pub struct LayoutRequest {
    pub title_w: f32,
    pub badge_w: Option<f32>,
    pub hint_w: Option<f32>,
    pub empty_label_w: Option<f32>,
    pub cols: usize,
    pub rows: usize,
    pub slot_items: Vec<Option<usize>>,
    pub anchor_x: f32,
    pub anchor_y: f32,
    pub screen_w: f32,
    pub screen_h: f32,
    pub position: PreviewPosition,
}

/// Build the complete positioned `GridLayout` ready for drawing.
pub fn build_grid_layout(req: LayoutRequest) -> GridLayout {
    let grid_w = req.cols as f32 * SLOT_STEP;
    let grid_h = req.rows as f32 * SLOT_STEP;

    let header_w = match req.badge_w {
        Some(bw) => req.title_w + 10.0 + bw,
        None => req.title_w,
    };
    let hint_w = req.hint_w.unwrap_or(0.0);
    let empty_w = req.empty_label_w.unwrap_or(0.0);

    let content_w = header_w.max(grid_w).max(hint_w).max(empty_w).max(40.0);

    let has_grid = req.cols > 0 && req.rows > 0;
    let has_empty = !has_grid && req.empty_label_w.is_some();
    let has_hint = req.hint_w.is_some();

    let mut content_h = HEADER_HEIGHT;
    if has_grid {
        content_h += HEADER_GAP + grid_h;
    } else if has_empty {
        content_h += HEADER_GAP + HINT_HEIGHT;
    }
    if has_hint {
        content_h += HINT_GAP + HINT_HEIGHT;
    }

    let panel_w = content_w + PAD_X * 2.0;
    let panel_h = content_h + PAD_Y * 2.0;

    let [px, py] = place_panel(
        req.anchor_x,
        req.anchor_y,
        panel_w,
        panel_h,
        req.screen_w,
        req.screen_h,
        req.position,
    );

    let header_pos = [px + PAD_X, py + PAD_Y + 1.0];
    let badge_pos = req
        .badge_w
        .map(|bw| [px + panel_w - PAD_X - bw, py + PAD_Y + 1.0]);

    let mut cursor_y = py + PAD_Y + HEADER_HEIGHT;
    let mut cells = Vec::new();
    let mut empty_text_pos = None;

    if has_grid {
        cursor_y += HEADER_GAP;
        let grid_origin_x = px + PAD_X + ((content_w - grid_w) * 0.5).floor();
        for (idx, item_index) in req.slot_items.into_iter().enumerate() {
            let col = idx % req.cols;
            let row = idx / req.cols;
            if row >= req.rows {
                break;
            }
            let fx = grid_origin_x + col as f32 * SLOT_STEP;
            let fy = cursor_y + row as f32 * SLOT_STEP;
            cells.push(SlotCell {
                frame_rect: [fx, fy, SLOT_STEP, SLOT_STEP],
                icon_at: [fx + 1.0, fy + 1.0],
                item_index,
            });
        }
        cursor_y += grid_h;
    } else if has_empty {
        cursor_y += HEADER_GAP;
        empty_text_pos = Some([px + PAD_X, cursor_y]);
        cursor_y += HINT_HEIGHT;
    }

    let hint_pos = if has_hint {
        cursor_y += HINT_GAP;
        Some([px + PAD_X, cursor_y])
    } else {
        None
    };

    GridLayout {
        panel_rect: [px, py, panel_w, panel_h],
        header_pos,
        badge_pos,
        hint_pos,
        empty_text_pos,
        cols: req.cols,
        rows: req.rows,
        cells,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_stack_counts_cleanly() {
        assert_eq!(format_count(0), None);
        assert_eq!(format_count(1), None);
        assert_eq!(format_count(64), Some("64".into()));
        assert_eq!(format_count(999), Some("999".into()));
        assert_eq!(format_count(1000), Some("1k".into()));
        assert_eq!(format_count(1728), Some("1.7k".into()));
        assert_eq!(format_count(12_345), Some("12k".into()));
    }

    #[test]
    fn groups_identical_items_preserving_first_seen_order() {
        let input = vec![
            ("stone", 64u64),
            ("dirt", 32u64),
            ("stone", 16u64),
            ("oak_log", 0u64),
            ("dirt", 32u64),
        ];
        let grouped = group_items(input, |a, b| a == b);
        assert_eq!(grouped, vec![("stone", 80), ("dirt", 64)]);
    }

    #[test]
    fn grid_dimensions_handles_empty_and_full() {
        assert_eq!(grid_dimensions(0, 9, None), (0, 0));
        assert_eq!(grid_dimensions(4, 9, None), (4, 1));
        assert_eq!(grid_dimensions(11, 9, None), (9, 2));
        assert_eq!(grid_dimensions(27, 9, Some(9)), (9, 3));
    }

    #[test]
    fn panel_clamps_inside_screen_bounds() {
        let [x, y] = place_panel(470.0, 260.0, 180.0, 80.0, 480.0, 270.0, PreviewPosition::Below);
        assert!(x >= SCREEN_MARGIN && x + 180.0 <= 480.0 - SCREEN_MARGIN);
        assert!(y >= SCREEN_MARGIN && y + 80.0 <= 270.0 - SCREEN_MARGIN);
    }

    #[test]
    fn builds_full_27_slot_layout_and_hit_tests_occupied_cells() {
        let mut slots = vec![None; 27];
        slots[0] = Some(0);
        slots[26] = Some(1);
        let layout = build_grid_layout(LayoutRequest {
            title_w: 80.0,
            badge_w: Some(28.0),
            hint_w: Some(72.0),
            empty_label_w: None,
            cols: 9,
            rows: 3,
            slot_items: slots,
            anchor_x: 100.0,
            anchor_y: 80.0,
            screen_w: 640.0,
            screen_h: 360.0,
            position: PreviewPosition::Below,
        });
        assert_eq!(layout.cells.len(), 27);
        assert_eq!(layout.cells[0].item_index, Some(0));
        assert_eq!(layout.cells[26].item_index, Some(1));
        let [fx, fy, _, _] = layout.cells[0].frame_rect;
        assert_eq!(layout.hovered_occupied_cell([fx + 5.0, fy + 5.0]), Some((0, 0)));
        let [ex, ey, _, _] = layout.cells[1].frame_rect;
        assert_eq!(layout.hovered_occupied_cell([ex + 5.0, ey + 5.0]), None);
        assert_eq!(
            layout.cells[0].icon_at,
            [
                layout.cells[0].frame_rect[0] + 1.0,
                layout.cells[0].frame_rect[1] + 1.0
            ]
        );
    }
}