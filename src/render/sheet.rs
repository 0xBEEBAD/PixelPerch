//! Many small pictures on a few larger ones. A picture of its own takes at
//! least 64 KB of graphics memory, however small it is: the icons of all apps
//! took 19 MB, on sheets they take 4.

use std::cell::Cell;
use std::rc::Rc;

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_U;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::core::Result;

use super::device::RenderDevice;
use super::image::upload_pbgra;
use crate::layout::RectF;

/// A sheet has this many rows and columns: 64 places, one bit each.
const ACROSS: u32 = 8;
/// Clear pixels around each picture, or its neighbours show at its edges.
const EDGE: u32 = 1;

/// A picture on a sheet, or one of its own.
#[derive(Clone)]
pub struct Picture {
    pub on: ID2D1Bitmap1,
    /// Where on it (px); all of it when `None`.
    pub at: Option<RectF>,
    _place: Option<Rc<Taken>>,
}

/// A place on a sheet, free again once nobody has its picture any more.
struct Taken {
    places: Rc<Cell<u64>>,
    bit: u32,
}

impl Drop for Taken {
    fn drop(&mut self) {
        self.places.set(self.places.get() & !(1 << self.bit));
    }
}

struct Sheet {
    bitmap: ID2D1Bitmap1,
    /// How wide and high its pictures are at most (px).
    side: u32,
    places: Rc<Cell<u64>>,
}

#[derive(Default)]
pub struct Sheets(Vec<Sheet>);

impl From<ID2D1Bitmap1> for Picture {
    fn from(on: ID2D1Bitmap1) -> Picture {
        Picture { on, at: None, _place: None }
    }
}

/// `px` (`w` by `h`) in the corner of a place `side` wide, with clear pixels
/// around it.
fn framed(px: &[u8], w: u32, h: u32, side: u32) -> Vec<u8> {
    let mut out = vec![0u8; (side * side * 4) as usize];
    for (y, row) in px.chunks_exact((w * 4) as usize).take(h as usize).enumerate() {
        let at = (((y as u32 + EDGE) * side + EDGE) * 4) as usize;
        out[at..at + row.len()].copy_from_slice(row);
    }
    out
}

impl Sheets {
    /// Puts a picture (premultiplied BGRA, `w` by `h`) on a sheet of those up
    /// to `side` px wide and high. A larger one gets a picture of its own.
    pub fn add(&mut self, dev: &RenderDevice, side: u32, w: u32, h: u32, px: &[u8]) -> Result<Picture> {
        if w > side || h > side || w * h == 0 || px.len() < (w * h * 4) as usize {
            return upload_pbgra(dev, w, h, px).map(Picture::from);
        }
        let step = side + 2 * EDGE;
        let free = self.0.iter().position(|s| s.side == side && s.places.get() != u64::MAX);
        let k = match free {
            Some(k) => k,
            None => {
                let whole = step * ACROSS;
                let bitmap = upload_pbgra(dev, whole, whole, &vec![0; (whole * whole * 4) as usize])?;
                self.0.push(Sheet { bitmap, side, places: Rc::default() });
                self.0.len() - 1
            }
        };
        let sheet = &self.0[k];
        let bit = sheet.places.get().trailing_ones();
        let (x, y) = (bit % ACROSS * step, bit / ACROSS * step);
        let to = D2D_RECT_U { left: x, top: y, right: x + step, bottom: y + step };
        unsafe { sheet.bitmap.CopyFromMemory(Some(&to), framed(px, w, h, step).as_ptr().cast(), step * 4)? };
        // Passed on at once: until then the driver keeps a buffer for each.
        if let Ok(c) = unsafe { dev.d3d.GetImmediateContext() } {
            unsafe { c.Flush() };
        }
        sheet.places.set(sheet.places.get() | 1 << bit);
        let at = RectF { x: (x + EDGE) as f32, y: (y + EDGE) as f32, w: w as f32, h: h as f32 };
        Ok(Picture { on: sheet.bitmap.clone(), at: Some(at), _place: Some(Rc::new(Taken { places: sheet.places.clone(), bit })) })
    }

    /// Lets go of the sheets with nothing on them.
    pub fn tidy(&mut self) {
        self.0.retain(|s| s.places.get() != 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_share_sheets_and_their_places_are_used_again() {
        let _queue = crate::ui_thread().unwrap();
        let dev = RenderDevice::new().unwrap();
        let px = [9u8, 9, 9, 255].repeat(16 * 16);
        let mut s = Sheets::default();
        let mut all: Vec<Picture> = (0..70).map(|_| s.add(&dev, 16, 16, 16, &px).unwrap()).collect();
        assert_eq!(s.0.len(), 2, "64 on the first, the rest on another");
        let mut places: Vec<_> = all[..64].iter().map(|p| p.at.map(|r| (r.x as i32, r.y as i32)).unwrap()).collect();
        places.sort_unstable();
        places.dedup();
        assert_eq!(places.len(), 64, "each has a place of its own");
        let was = all[5].at;
        let copy = all[5].clone();
        all.remove(5);
        assert_ne!(s.add(&dev, 16, 16, 16, &px).unwrap().at, was, "somebody still has it");
        drop(copy);
        assert_eq!(s.add(&dev, 16, 16, 16, &px).unwrap().at, was, "now it is free");
        all.clear();
        s.tidy();
        assert!(s.0.is_empty());
        assert!(s.add(&dev, 16, 20, 16, &[0; 20 * 16 * 4]).unwrap().at.is_none(), "too large: one of its own");
    }

    #[test]
    fn a_picture_has_clear_pixels_around_it() {
        let out = framed(&[7u8; 2 * 2 * 4], 2, 2, 4);
        let solid: Vec<usize> = (0..16).filter(|i| out[i * 4 + 3] != 0).collect();
        assert_eq!(solid, [5, 6, 9, 10]);
    }
}
