//! The split of the workspace into the editor pane and the results pane.

use egui::Rect;

/// The part of the width that the editor pane takes at first.
pub const DEFAULT_SPLIT_RATIO: f32 = 0.5;

/// Width of the divider between the panes.
const DIVIDER_WIDTH: f32 = 12.0;

/// Smallest width of the editor pane.
const MIN_LEFT_PANE_WIDTH: f32 = 260.0;

/// Smallest width of the results pane: its row of tabs fits.
const MIN_RIGHT_PANE_WIDTH: f32 = 380.0;

/// The rectangles of the two panes and of the divider between them.
#[derive(Debug, Clone, Copy)]
pub struct SplitLayout {
    /// The editor pane.
    pub left_rect: Rect,
    /// The divider.
    pub divider_rect: Rect,
    /// The results pane.
    pub right_rect: Rect,
    /// Width of the editor pane.
    pub left_width: f32,
    /// Width of the two panes together.
    content_width: f32,
    /// Smallest width of the editor pane in this workspace.
    min_left: f32,
    /// Largest width of the editor pane in this workspace.
    max_left: f32,
}

impl SplitLayout {
    /// Splits `rect` so that the editor pane takes `ratio` of the width,
    /// within the smallest widths of the panes.
    #[must_use]
    pub fn new(rect: Rect, ratio: f32) -> Self {
        let divider_width = DIVIDER_WIDTH.min(rect.width()).max(0.0);
        let content_width = (rect.width() - divider_width).max(0.0);
        let min_left = MIN_LEFT_PANE_WIDTH.min(content_width * 0.5);
        let min_right = MIN_RIGHT_PANE_WIDTH.min((content_width - min_left).max(0.0));
        let max_left = (content_width - min_right).max(min_left);
        let left_width = (content_width * ratio.clamp(0.0, 1.0)).clamp(min_left, max_left);
        let divider_min_x = rect.min.x + left_width;
        let divider_max_x = divider_min_x + divider_width;
        Self {
            left_rect: Rect::from_min_max(rect.min, egui::pos2(divider_min_x, rect.max.y)),
            divider_rect: Rect::from_min_max(
                egui::pos2(divider_min_x, rect.min.y),
                egui::pos2(divider_max_x, rect.max.y),
            ),
            right_rect: Rect::from_min_max(egui::pos2(divider_max_x, rect.min.y), rect.max),
            left_width,
            content_width,
            min_left,
            max_left,
        }
    }

    /// The ratio that gives the editor pane the width `left_width`.
    #[must_use]
    pub fn ratio_for_left_width(self, left_width: f32) -> f32 {
        if self.content_width <= 0.0 {
            return DEFAULT_SPLIT_RATIO;
        }
        (left_width.clamp(self.min_left, self.max_left) / self.content_width).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use egui::{Rect, pos2};

    use super::SplitLayout;

    #[test]
    fn split_keeps_the_smallest_widths_of_the_panes() {
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1012.0, 600.0));
        let even = SplitLayout::new(rect, 0.5);
        assert!((even.left_width - 500.0).abs() < 0.01);
        let narrow = SplitLayout::new(rect, 0.0);
        assert!((narrow.left_width - 260.0).abs() < 0.01);
        let wide = SplitLayout::new(rect, 1.0);
        assert!((wide.right_rect.width() - 380.0).abs() < 0.01);
        assert!((wide.ratio_for_left_width(5000.0) - 0.62).abs() < 0.01);
    }
}
