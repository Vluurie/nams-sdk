use std::ptr::from_ref;

use crate::bindings::UI::{Layer::cUIRect, cUICtrlImpl, cUIParts};
use crate::bindings::funcgen::Funcs::{cUIParts_GetBoundingRect, cUIParts_GetImageDisplaySize};
use crate::gameext::ui::handle::PartRef;

#[derive(Clone, Copy, Debug, Default)]
pub struct UIBounds {
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
}

impl UIBounds {
    /// A rectangle spanning `min_x..=max_x` and `min_y..=max_y`.
    pub fn new(min_x: f32, max_x: f32, min_y: f32, max_y: f32) -> Self {
        Self {
            min_x,
            max_x,
            min_y,
            max_y,
        }
    }

    /// A rectangle with its smaller corner at (`x`, `y`), `width` wide and `height` high.
    pub fn from_pos_size(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            min_x: x,
            max_x: x + width,
            min_y: y,
            max_y: y + height,
        }
    }

    /// `max_x - min_x`, negative when the x edges are swapped.
    pub fn width(&self) -> f32 {
        self.max_x - self.min_x
    }

    /// `max_y - min_y`, negative when the y edges are swapped.
    pub fn height(&self) -> f32 {
        self.max_y - self.min_y
    }

    /// The point halfway between the edges.
    pub fn center(&self) -> (f32, f32) {
        (
            (self.min_x + self.max_x) / 2.0,
            (self.min_y + self.max_y) / 2.0,
        )
    }

    /// Whether (`x`, `y`) lies inside the rectangle or on its edge.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.min_x && x <= self.max_x && y >= self.min_y && y <= self.max_y
    }

    /// Whether the two rectangles overlap or touch.
    pub fn intersects(&self, other: &UIBounds) -> bool {
        self.min_x <= other.max_x
            && self.max_x >= other.min_x
            && self.min_y <= other.max_y
            && self.max_y >= other.min_y
    }

    /// The smallest rectangle holding both rectangles.
    pub fn union(&self, other: &UIBounds) -> UIBounds {
        UIBounds {
            min_x: self.min_x.min(other.min_x),
            max_x: self.max_x.max(other.max_x),
            min_y: self.min_y.min(other.min_y),
            max_y: self.max_y.max(other.max_y),
        }
    }

    /// The rectangle grown by `margin` on every side; a negative margin shrinks it.
    pub fn expand(&self, margin: f32) -> UIBounds {
        UIBounds {
            min_x: self.min_x - margin,
            max_x: self.max_x + margin,
            min_y: self.min_y - margin,
            max_y: self.max_y + margin,
        }
    }

    /// Whether the rectangle has a positive width and height.
    pub fn is_valid(&self) -> bool {
        self.max_x > self.min_x && self.max_y > self.min_y
    }

    /// The rectangle of a UI rect: its left and right edges as the x range, its top and bottom edges as `min_y` and `max_y`.
    pub fn from_game_rect(rect: &cUIRect) -> Self {
        // Game uses top < bottom (top of screen has smaller Y)
        // We need min_y < max_y for hit testing
        Self {
            min_x: rect.left,
            max_x: rect.right,
            min_y: rect.top,
            max_y: rect.bottom,
        }
    }
}

impl PartRef<'_> {
    /// The part's rect in UI space, which is as many pixels as the render resolution: its
    /// layer's extent at its world position, grown by its children's.
    pub fn bounds(&self) -> UIBounds {
        let mut rect: cUIRect = unsafe { std::mem::zeroed() };
        // SAFETY: the view proves a live part; the lookup only reads it and writes `rect`.
        unsafe { cUIParts_GetBoundingRect(from_ref(self.part()).cast_mut(), &mut rect) };
        UIBounds::from_game_rect(&rect)
    }
}

impl cUIParts {
    /// The part's rect in UI space as the last transform update placed it: its layer's extent at its world position, grown by every child's rect, hidden ones included, and a container's by the root parts of the parsed controller it links; a mask part's covers its own extent only.
    pub fn get_bounding_rect(&mut self) -> UIBounds {
        let mut rect: cUIRect = unsafe { std::mem::zeroed() };

        unsafe {
            cUIParts_GetBoundingRect(self, &mut rect);
        }

        UIBounds::from_game_rect(&rect)
    }

    /// The rect of [`Self::get_bounding_rect`] as a UI rect.
    pub fn get_bounding_rect_raw(&mut self) -> cUIRect {
        let mut rect: cUIRect = unsafe { std::mem::zeroed() };

        unsafe {
            cUIParts_GetBoundingRect(self, &mut rect);
        }

        rect
    }

    /// Whether (`x`, `y`) in UI space lies inside or on the rect of [`Self::get_bounding_rect`].
    pub fn hit_test(&mut self, x: f32, y: f32) -> bool {
        self.get_bounding_rect().contains(x, y)
    }

    /// The width and height an image part draws at: the screen size in fullscreen render mode, the source size less the crop when it crops a loaded texture, else its layer's size; `None` for other parts.
    pub fn get_display_size(&mut self) -> Option<(f32, f32)> {
        let mut size = crate::bindings::Math::cVec4::zero();

        let result = unsafe { cUIParts_GetImageDisplaySize(self, &mut size) };

        if result.get() { Some((size.x, size.y)) } else { None }
    }
}

impl cUICtrlImpl {
    /// The union of [`cUIParts::get_bounding_rect`] over the parts whose own visible flag is set and whose rect has a positive size; all zero when there are none or before the parse.
    pub fn get_combined_bounds(&mut self) -> UIBounds {
        let mut result = UIBounds::default();
        let mut first = true;

        for part in self.iter_parts_mut() {
            if !part.is_visible() {
                continue;
            }

            let bounds = part.get_bounding_rect();
            if !bounds.is_valid() {
                continue;
            }

            if first {
                result = bounds;
                first = false;
            } else {
                result = result.union(&bounds);
            }
        }

        result
    }

    /// The highest-index part whose own visible flag is set and whose rect holds (`x`, `y`) in UI space; `None` when none does or before the parse.
    pub fn pick_part_at_mut(&mut self, x: f32, y: f32) -> Option<&mut cUIParts> {
        let count = self.get_parts_count();
        let base = self.partsArray;

        for i in (0..count).rev() {
            let part = unsafe { &mut *base.add(i) };
            if part.is_visible() && part.hit_test(x, y) {
                return Some(part);
            }
        }
        None
    }

    /// Every part, in index order, whose own visible flag is set and whose rect holds (`x`, `y`) in UI space; empty before the parse.
    pub fn get_parts_at_mut(&mut self, x: f32, y: f32) -> Vec<&mut cUIParts> {
        let count = self.get_parts_count();
        let mut result = Vec::new();

        let base = self.partsArray;

        for i in 0..count {
            let Some(part) = (unsafe { base.add(i).as_mut() }) else {
                break;
            };
            if part.is_visible() && part.hit_test(x, y) {
                result.push(part);
            }
        }
        result
    }
}
