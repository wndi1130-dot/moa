// 모아 전용 달력 모양을 각 크기에서 직접 렌더링한다. RGBA, 왼쪽 위 원점.
type Rgb = [f32; 3];
fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let s = t.clamp(0., 1.);
    std::array::from_fn(|i| a[i] * (1. - s) + b[i] * s)
}
fn rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let (u, v) = (x.abs() - w + r, y.abs() - h + r);
    u.max(0.).hypot(v.max(0.)) + u.max(v).min(0.) - r
}
fn sample(x: f32, y: f32, large: bool) -> [f32; 4] {
    let white = [255., 255., 255.];
    let edge = rect(x - 50., y - 50., 47., 47., 23.);
    if edge > 0. {
        return [0.; 4];
    }
    let mut c = blend(
        [81., 92., 127.],
        [17., 22., 43.],
        (y + 0.6 * x - 15.) / 123.,
    );
    let glow = (1. - (x - 77.).hypot(y - 20.) / 76.).clamp(0., 1.);
    c = blend(c, [103., 128., 215.], glow * 0.48);
    if edge > -1.1 {
        c = blend(c, white, 0.10 + 0.27 * (1. - y / 100.));
    }
    let back = rect(x - 50., y - 56., 33., 32., 10.);
    if back < 0. {
        c = blend([77., 98., 139.], [164., 182., 227.], y / 100.)
    }
    let page = rect(x - 50., y - 51., 35., 33., 11.);
    if page > 0. {
        c = blend(c, [4., 8., 30.], (1. - page / 5.) * 0.29);
    }
    if page <= 0. {
        c = blend(
            [255., 255., 255.],
            [212., 223., 244.],
            (y - 42. + x * 0.24) / 68.,
        );
        if y < 40. {
            c = blend(
                [255., 156., 75.],
                [243., 70., 47.],
                (x + y * 1.6 - 35.) / 93.,
            );
            if y > 38.4 {
                c = blend(c, [155., 49., 29.], 0.24)
            }
        }
        if page > -1.1 {
            c = blend(c, white, 0.42)
        }
    }
    for cx in [32., 68.] {
        if rect(x - cx, y - 21.5, 3.8, 8., 3.7) < 0. {
            c = [96., 51., 46.]
        }
        if rect(x - cx, y - 20., 3., 7.3, 2.9) < 0. {
            c = blend(white, [194., 200., 219.], ((x - cx) / 6. + 0.5).powi(2))
        }
    }
    for (i, cx) in [31., 50., 69.].into_iter().enumerate() {
        for (j, cy) in [52., 70.].into_iter().enumerate() {
            if i == 1 && j == 1 {
                if (x - cx).hypot(y - cy) < 8.1 {
                    c = blend([255., 144., 74.], [240., 70., 44.], (y - 61.) / 17.)
                }
                if large && ((x - cx).hypot(y - cy) < 2.3) {
                    c = white
                }
            } else if rect(x - cx, y - cy, 4.55, 4.3, 2.35) < 0. {
                c = blend(
                    [47., 57., 83.],
                    [95., 110., 144.],
                    j as f32 * 0.53 + x / 360.,
                );
            }
        }
    }
    [c[0], c[1], c[2], 255.]
}
pub fn rgba(size: usize) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(size * size * 4);
    let samples = if size < 64 { 6 } else { 3 };
    let scale = 100. / (size * samples) as f32;
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0.; 4];
            for a in 0..samples {
                for b in 0..samples {
                    let p = sample(
                        ((x * samples + a) as f32 + 0.5) * scale,
                        ((y * samples + b) as f32 + 0.5) * scale,
                        size >= 48,
                    );
                    for i in 0..4 {
                        sum[i] += p[i]
                    }
                }
            }
            let count = (sum[3] / 255.).max(1.);
            for v in &sum[..3] {
                pixels.push((v / count).round() as u8)
            }
            pixels.push((sum[3] / (samples * samples) as f32).round() as u8)
        }
    }
    pixels
}
// 256px 아이콘은 Windows 권장 형식인 PNG로 넣는다. 작은 크기는 별도 비트맵이다.
pub fn png(n: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Write;
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |typ: &[u8; 4], data: &[u8]| {
        file.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let p = file.len();
        file.extend_from_slice(typ);
        file.extend_from_slice(data);
        let crc = crc32fast::hash(&file[p..]);
        file.extend_from_slice(&crc.to_be_bytes());
    };
    let mut header = (n as u32).to_be_bytes().repeat(2);
    header.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(b"IHDR", &header);
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    for row in rgba(n).chunks_exact(4 * n) {
        z.write_all(&[0])?;
        z.write_all(row)?;
    }
    chunk(b"IDAT", &z.finish()?);
    chunk(b"IEND", &[]);
    Ok(file)
}
pub fn ico(big: &[u8]) -> Vec<u8> {
    let sizes = [16usize, 20, 24, 32, 40, 48, 64, 128, 256];
    let mut buf = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut payload = vec![];
    for n in sizes {
        if n == 256 {
            let at = 6 + 16 * sizes.len() + payload.len();
            buf.extend_from_slice(&[0, 0, 0, 0, 1, 0, 32, 0]);
            buf.extend_from_slice(&(big.len() as u32).to_le_bytes());
            buf.extend_from_slice(&(at as u32).to_le_bytes());
            payload.extend_from_slice(big);
            continue;
        }
        let bits = rgba(n);
        let mask_row = n.div_ceil(32) * 4;
        let mask_size = mask_row * n;
        let image_len = 40 + bits.len() + mask_size;
        let at = 6 + 16 * sizes.len() + payload.len();
        buf.extend_from_slice(&[n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        buf.extend_from_slice(&(image_len as u32).to_le_bytes());
        buf.extend_from_slice(&(at as u32).to_le_bytes());
        for word in [40, n, 2 * n, 0x200001, 0, bits.len(), 0, 0, 0, 0] {
            payload.extend_from_slice(&(word as u32).to_le_bytes());
        }
        let mut mask = vec![0u8; mask_size];
        for (row, y) in (0..n).rev().enumerate() {
            for x in 0..n {
                let i = (y * n + x) * 4;
                payload.extend_from_slice(&[bits[i + 2], bits[i + 1], bits[i], bits[i + 3]]);
                if bits[i + 3] == 0 {
                    mask[row * mask_row + x / 8] |= 128 >> (x % 8)
                }
            }
        }
        payload.extend_from_slice(&mask)
    }
    buf.extend_from_slice(&payload);
    buf
}
