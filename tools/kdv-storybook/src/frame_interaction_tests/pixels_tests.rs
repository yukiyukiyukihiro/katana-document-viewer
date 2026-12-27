use super::*;

const HIT_SCROLL_MARGIN: usize = 96;

pub(super) fn hit_scroll_y(hit: &UiTreeHostActionHit) -> usize {
    hit.rect.y.saturating_sub(HIT_SCROLL_MARGIN)
}

pub(super) fn preview_color_count(canvas: &Canvas, color: u32) -> usize {
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel == color)
        .count()
}

pub(super) fn preview_diff_pixel_count(left: &Canvas, right: &Canvas) -> usize {
    left.pixels()
        .iter()
        .zip(right.pixels().iter())
        .enumerate()
        .filter(|(index, (left_pixel, right_pixel))| {
            inside_preview(*index, left.width()) && left_pixel != right_pixel
        })
        .count()
}

fn preview_ranges(canvas: &Canvas) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
    use crate::layout::PREVIEW_CONTENT_INSET as INSET;
    let columns = SIDEBAR_WIDTH + INSET..canvas.width().saturating_sub(INSET);
    let rows = HEADER_HEIGHT + INSET..canvas.height().saturating_sub(INSET);
    (columns, rows)
}

pub(super) fn preview_hover_diff_by_expected_target_rect(
    left: &Canvas,
    right: &Canvas,
    bounds: &(usize, usize, usize, usize),
) -> (usize, usize) {
    let width = left.width();
    let (left_offset, top_offset, width_offset, height_offset) = *bounds;
    let (columns, rows) = preview_ranges(left);
    let mut inside = 0usize;
    let mut outside = 0usize;
    for (index, (left_pixel, right_pixel)) in
        left.pixels().iter().zip(right.pixels().iter()).enumerate()
    {
        let x = index % width;
        let y = index / width;
        if !columns.contains(&x) || !rows.contains(&y) {
            continue;
        }
        if left_pixel == right_pixel {
            continue;
        }
        let in_target_x = x >= left_offset && x < left_offset.saturating_add(width_offset);
        let in_target_y = y >= top_offset && y < top_offset.saturating_add(height_offset);
        if in_target_x && in_target_y {
            inside += 1;
        } else {
            outside += 1;
        }
    }
    (inside, outside)
}

pub(super) fn preview_color_count_in_rect(
    canvas: &Canvas,
    color: u32,
    rect: (usize, usize, usize, usize),
) -> usize {
    canvas
        .pixels()
        .iter()
        .enumerate()
        .filter(|(index, pixel)| {
            let x = index % canvas.width();
            let y = index / canvas.width();
            **pixel == color && x >= rect.0 && x < rect.2 && y >= rect.1 && y < rect.3
        })
        .count()
}

pub(super) fn preview_diff_bounds(
    left: &Canvas,
    right: &Canvas,
) -> Option<(usize, usize, usize, usize, usize)> {
    let width = left.width();
    let height = left.height();
    let mut min_x = width;
    let mut max_x = 0usize;
    let mut min_y = height;
    let mut max_y = 0usize;
    let mut count = 0usize;

    for (index, (left_pixel, right_pixel)) in
        left.pixels().iter().zip(right.pixels().iter()).enumerate()
    {
        if left_pixel == right_pixel {
            continue;
        }
        let x = index % width;
        let y = index / width;
        count += 1;
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    if count == 0 {
        None
    } else {
        Some((min_x, max_x, min_y, max_y, count))
    }
}
