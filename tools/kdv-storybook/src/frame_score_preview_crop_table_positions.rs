use super::PreviewCrop;
const MIN_RUN: usize = 3;
const MAX_GAP: usize = 4;
const RGBA_BYTES: usize = 4;
const RGB_BYTES: usize = 3;
const TABLE_RED: u8 = 32;
const TABLE_GREEN: u8 = 45;
const TABLE_BLUE: u8 = 57;
const MIN_STARTS: usize = 3;
pub(super) fn stable_table_header_fill_starts(rows: impl Iterator<Item = bool>) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut run_start = None;
    let mut last_end = None;
    for (y, occupied) in rows.chain(std::iter::once(false)).enumerate() {
        if occupied {
            run_start.get_or_insert(y);
            continue;
        }
        let Some(start) = run_start.take().filter(|start| y - start >= MIN_RUN) else {
            continue;
        };
        if last_end.is_none_or(|end| start - end > MAX_GAP) {
            starts.push(start);
        }
        last_end = Some(y - 1);
    }
    starts
}
pub(super) fn linux_reference_table_gap() -> Result<f32, Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(
        "assets/reference/katana/preview_crops/table-positions-linux-scale1.png",
    )?;
    let rows = reference
        .rgba
        .chunks(reference.width * RGBA_BYTES)
        .map(|row| {
            row.as_chunks::<RGBA_BYTES>()
                .0
                .iter()
                .filter(|pixel| pixel[..RGB_BYTES] == [TABLE_RED, TABLE_GREEN, TABLE_BLUE])
                .count()
                > 100
        });
    let starts = stable_table_header_fill_starts(rows);
    if starts.len() < MIN_STARTS {
        return Err(format!("Linux reference table headers missing: {starts:?}").into());
    }
    Ok((starts[2] - starts[0]) as f32)
}
