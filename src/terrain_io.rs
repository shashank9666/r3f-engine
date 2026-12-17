use crate::landscape::SIDE;
use image::{DynamicImage, ImageBuffer, ImageFormat, ImageReader, Luma};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

fn decode_height(sample: u16) -> f32 {
    let offset = f32::from(sample) - 32768.;
    if offset < 0. {
        8. * offset / 32768.
    } else {
        14. * offset / 32767.
    }
}

fn encode_height(height: f32) -> u16 {
    let value = if height < 0. {
        32768. + height.clamp(-8., 0.) / 8. * 32768.
    } else {
        32768. + height.clamp(0., 14.) / 14. * 32767.
    };
    value.round() as u16
}

pub fn read_png(path: &Path) -> Result<(Vec<f32>, [u32; 2]), String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let image = ImageReader::with_format(BufReader::new(file), ImageFormat::Png)
        .decode()
        .map_err(|e| e.to_string())?;
    let data = match image {
        DynamicImage::ImageLuma16(data) => data,
        DynamicImage::ImageLuma8(data) => {
            ImageBuffer::from_fn(data.width(), data.height(), |x, y| {
                Luma([u16::from(data.get_pixel(x, y)[0]) * 257])
            })
        }
        _ => return Err("Use an 8-bit or 16-bit grayscale PNG heightmap.".into()),
    };
    let (w, h) = data.dimensions();
    if w < 2 || h < 2 {
        return Err("Heightmap needs at least 2 × 2 samples.".into());
    }
    let mut heights = Vec::with_capacity(SIDE * SIDE);
    for iz in 0..SIDE {
        let sy = iz as f32 * (h - 1) as f32 / (SIDE - 1) as f32;
        let y = sy.floor() as u32;
        for ix in 0..SIDE {
            let sx = ix as f32 * (w - 1) as f32 / (SIDE - 1) as f32;
            let x = sx.floor() as u32;
            let fx = sx.fract();
            let fy = sy.fract();
            let get = |u, v| decode_height(data.get_pixel(u, v)[0]);
            let a = get(x, y);
            let b = get((x + 1).min(w - 1), y);
            let c = get(x, (y + 1).min(h - 1));
            let d = get((x + 1).min(w - 1), (y + 1).min(h - 1));
            heights.push((a + (b - a) * fx) * (1. - fy) + (c + (d - c) * fx) * fy);
        }
    }
    Ok((heights, [w, h]))
}

pub fn write_png(path: &Path, heights: &[f32]) -> Result<(), String> {
    if heights.len() != SIDE * SIDE || heights.iter().any(|h| !(-8. ..=14.).contains(h)) {
        return Err("Cannot export invalid landscape heights.".into());
    }
    let bitmap = ImageBuffer::from_fn(SIDE as u32, SIDE as u32, |x, y| {
        Luma([encode_height(heights[y as usize * SIDE + x as usize])])
    });
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))
        .map_err(|e| e.to_string())?;
    DynamicImage::ImageLuma16(bitmap)
        .write_to(tmp.as_file_mut(), ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    tmp.persist_noclobber(path).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grayscale16_round_trip_preserves_zero_peaks_and_native_height_precision() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("height.png");
        let mut heights = vec![0.; SIDE * SIDE];
        heights[0] = -8.;
        heights[1] = 14.;
        heights[2] = 0.1234;
        write_png(&path, &heights).unwrap();
        let (decoded, dims) = read_png(&path).unwrap();
        assert_eq!(dims, [SIDE as u32; 2]);
        assert!((decoded[2] - heights[2]).abs() < 0.00023);
        assert_eq!(decoded[0], -8.);
        assert_eq!(decoded[1], 14.);
        assert_eq!(decoded[3], 0.);
        assert!(write_png(&path, &heights).is_err());
    }
}
