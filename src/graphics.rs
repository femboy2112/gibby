//! A genuine LibGibson raster consumer, with no terminal-cell conversion.
//! The small opaque brand plane is a bridge probe, not the future compositor.

use gibson::raster::RgbRaster;

pub const BG: (u8, u8, u8) = (16, 19, 27);
pub const ACCENT: (u8, u8, u8) = (167, 139, 250);

pub fn brand_plane() -> RgbRaster {
    let mut plane = RgbRaster::new(96, 64);
    plane.clear(BG);
    for offset in -3..=3 {
        plane.line(12 + offset, 12, 32 + offset, 32, ACCENT);
        plane.line(32 + offset, 32, 12 + offset, 52, ACCENT);
        plane.line(45, 51 + offset, 76, 51 + offset, ACCENT);
    }
    for (x, y) in [(12., 12.), (32., 32.), (12., 52.), (45., 51.), (76., 51.)] {
        plane.disc(x, y, 3.0, ACCENT);
    }
    plane
}

pub fn packed_rgb(plane: &RgbRaster) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(plane.pixels().len() * 3);
    for &(r, g, b) in plane.pixels() {
        bytes.extend([r, g, b]);
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_gibson_pixels_preserved() {
        let plane = brand_plane();
        assert_eq!((plane.width(), plane.height()), (96, 64));
        assert_eq!(plane.get(0, 0), Some(BG));
        assert_eq!(plane.get(32, 32), Some(ACCENT));
        let rgb = packed_rgb(&plane);
        assert_eq!(rgb.len(), 96 * 64 * 3);
        let offset = (32 * 96 + 32) * 3;
        assert_eq!(&rgb[offset..offset + 3], &[167, 139, 250]);
        assert_eq!(&rgb[..3], &[16, 19, 27]);
    }
}
