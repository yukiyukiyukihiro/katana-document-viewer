use super::{Window, item, reopen, screenshot, wait_for};
use crate::verify_constants::*;
use gpui::VisualTestAppContext;
use image::RgbaImage;
use std::{path::Path, time::Instant};

const PAPER_WHITE: u8 = 250;
const MIN_INK_PIXELS: usize = 16;
const MIN_PAPER_FRACTION: u32 = 4;
const COLOR_CHANNELS: usize = 3;

pub(super) fn check(cx: &mut VisualTestAppContext, window: Window, inputs: &Path) {
    for file in ["kdv-zed-document.docx", "kdv-zed-slide.pptx"] {
        let opened = Instant::now();
        reopen(cx, window, &inputs.join(file));
        wait_for(cx, window, |view| item(view, 0, SINGLE_ITEM_COUNT));
        assert_rendered_text(&screenshot(cx, window), file);
        let kind = file.rsplit_once('.').unwrap().1;
        println!(
            "first-frame-ms.{kind}={}",
            opened.elapsed().as_secs_f64() * 1000.
        );
    }
}

pub(super) fn check_first(cx: &mut VisualTestAppContext, window: Window, file: &str) {
    wait_for(cx, window, |view| item(view, 0, SINGLE_ITEM_COUNT));
    assert_rendered_text(&screenshot(cx, window), file);
}

fn assert_rendered_text(image: &RgbaImage, file: &str) {
    let paper = paper_region(image);
    let (count, bounds) = ink_pixels(image, paper);
    println!(
        "Office pixels {file}: image={}x{}, paper={paper:?}, ink={bounds:?}, count={count}",
        image.width(),
        image.height()
    );
    assert!(
        count >= MIN_INK_PIXELS,
        "expected rendered text inside the paper for {file}"
    );
}

fn paper_region(image: &RgbaImage) -> Region {
    let paper = image
        .enumerate_pixels()
        .filter(|(_, _, pixel)| {
            pixel.0[..COLOR_CHANNELS]
                .iter()
                .all(|channel| *channel >= PAPER_WHITE)
        })
        .map(|(x, y, _)| Region::point(x, y))
        .reduce(Region::union)
        .expect("no white paper rendered in the Office preview");
    assert!(paper.right - paper.left >= image.width() / MIN_PAPER_FRACTION);
    assert!(paper.bottom - paper.top >= image.height() / MIN_PAPER_FRACTION);
    paper
}

fn ink_pixels(image: &RgbaImage, paper: Region) -> (usize, Option<Region>) {
    image
        .enumerate_pixels()
        .filter(|(x, y, pixel)| {
            paper.contains(*x, *y)
                && pixel.0[..COLOR_CHANNELS]
                    .iter()
                    .all(|channel| *channel < TEXT_DARKNESS)
        })
        .fold((0, None), |(count, bounds), (x, y, _)| {
            let point = Region::point(x, y);
            (
                count + 1,
                Some(bounds.map_or(point, |bounds: Region| bounds.union(point))),
            )
        })
}

#[derive(Clone, Copy, Debug)]
struct Region {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

impl Region {
    const fn point(x: u32, y: u32) -> Self {
        Self {
            left: x,
            top: y,
            right: x,
            bottom: y,
        }
    }

    fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    fn contains(self, x: u32, y: u32) -> bool {
        (self.left..=self.right).contains(&x) && (self.top..=self.bottom).contains(&y)
    }
}
