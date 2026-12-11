//! The pack tool's in-between frames (ADR 0089 §4, `--smooth`): RIFE 4.25 (hzwer/Practical-RIFE, MIT,
//! `rife-4.25-flownet.pkl`, bundled in the release beside the upscalers). IFNet: an encoder of each frame, then five
//! blocks from coarse to fine, each refining the flow from the in-between frame back to both frames and a mask that
//! blends the two frames warped along it. Run on the CPU, rows split over the cores.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use ig2_formats::zipfs::Zip;
use sha2::{Digest, Sha256};

/// The weights' file in `models/`: `train_log/flownet.pkl` of the 4.25 zip its author links.
pub const MODEL_FILE: &str = "rife-4.25-flownet.pkl";
const MODEL_SHA256: &str = "6615790efd627772917205db291f51cd392528a157ecbb2ecaeec3bff8eb6de2";
/// The blocks' widths and their scales at a run's scale 1 (`IFNet`, `RIFE_HDv3.inference`).
const WIDTHS: [usize; 5] = [192, 128, 96, 64, 32];
const SCALES: [f32; 5] = [16.0, 8.0, 4.0, 2.0, 1.0];
/// The planes each block's last convolution makes before its ×2 pixel shuffle: 4 flow, 1 mask, 8 features (×4).
const LAST: usize = 4 * 13;

/// Where the tool looks for the weights: `models/` beside the executable, else `IG2_MODEL_DIR`.
pub fn default_path() -> Option<PathBuf> {
    super::model_path(MODEL_FILE)
}

/// A convolution: weights `[cout][cin][k][k]`, or `[cin][cout][k][k]` when transposed (PyTorch's layouts).
struct Conv {
    cin: usize,
    cout: usize,
    k: usize,
    w: Vec<f32>,
    b: Vec<f32>,
}

struct Block {
    conv0: [Conv; 2],
    /// `ResConv`: the convolution and its per-channel β.
    res: Vec<(Conv, Vec<f32>)>,
    last: Conv,
}

pub struct Model {
    encode: [Conv; 4],
    blocks: Vec<Block>,
}

/// Planes as rows: `[h][c][w]`, so a band of rows is one slice.
#[derive(Clone)]
struct T {
    c: usize,
    h: usize,
    w: usize,
    d: Vec<f32>,
}

impl T {
    fn new(c: usize, h: usize, w: usize) -> Self {
        Self { c, h, w, d: vec![0.0; c * h * w] }
    }
    fn row(&self, y: usize, c: usize) -> &[f32] {
        let i = (y * self.c + c) * self.w;
        &self.d[i..i + self.w]
    }
    fn at(&self, c: usize, y: usize, x: usize) -> f32 {
        self.d[(y * self.c + c) * self.w + x]
    }
    /// Channels `from..to`.
    fn channels(&self, from: usize, to: usize) -> T {
        let mut out = T::new(to - from, self.h, self.w);
        for y in 0..self.h {
            for c in from..to {
                let i = (y * out.c + c - from) * self.w;
                out.d[i..i + self.w].copy_from_slice(self.row(y, c));
            }
        }
        out
    }
    fn map(mut self, f: impl Fn(f32) -> f32) -> T {
        self.d.iter_mut().for_each(|v| *v = f(*v));
        self
    }
}

/// The parts side by side by channel (all of one size).
fn cat(parts: &[&T]) -> T {
    let (h, w) = (parts[0].h, parts[0].w);
    let mut out = T::new(parts.iter().map(|p| p.c).sum(), h, w);
    for y in 0..h {
        let mut c0 = 0;
        for p in parts {
            for c in 0..p.c {
                let i = (y * out.c + c0 + c) * w;
                out.d[i..i + w].copy_from_slice(p.row(y, c));
            }
            c0 += p.c;
        }
    }
    out
}

/// `f(y, row)` for every row of `out` (all its channels), rows split over the cores.
fn rows(out: &mut T, f: impl Fn(usize, &mut [f32]) + Sync) {
    let row = out.c * out.w;
    if row == 0 || out.h == 0 {
        return;
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let per = out.h.div_ceil(threads);
    let f = &f;
    std::thread::scope(|s| {
        for (k, band) in out.d.chunks_mut(per * row).enumerate() {
            s.spawn(move || band.chunks_mut(row).enumerate().for_each(|(j, r)| f(k * per + j, r)));
        }
    });
}

fn lrelu(v: f32) -> f32 {
    if v < 0.0 { v * 0.2 } else { v }
}

/// A 3×3 convolution, padding 1, `stride` 1 or 2.
fn conv(x: &T, cv: &Conv, stride: usize) -> T {
    let (h, w) = (x.h.div_ceil(stride), x.w.div_ceil(stride));
    let mut out = T::new(cv.cout, h, w);
    rows(&mut out, |y, r| {
        for o in 0..cv.cout {
            let acc = &mut r[o * w..(o + 1) * w];
            acc.fill(cv.b[o]);
            for ky in 0..3 {
                let Some(iy) = (y * stride + ky).checked_sub(1).filter(|&v| v < x.h) else { continue };
                for i in 0..cv.cin {
                    let src = x.row(iy, i);
                    let wk = &cv.w[((o * cv.cin + i) * 3 + ky) * 3..][..3];
                    for (kx, &wv) in wk.iter().enumerate() {
                        if stride == 1 {
                            // out[x] += wv · src[x + kx − 1] where both exist.
                            let (lo, hi) = (1usize.saturating_sub(kx), (x.w + 1 - kx).min(w));
                            for (a, v) in acc[lo..hi].iter_mut().zip(&src[lo + kx - 1..hi + kx - 1]) {
                                *a += wv * v;
                            }
                        } else {
                            for (ox, a) in acc.iter_mut().enumerate() {
                                if let Some(&v) = (ox * stride + kx).checked_sub(1).and_then(|ix| src.get(ix)) {
                                    *a += wv * v;
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    out
}

/// A 4×4 transposed convolution, stride 2, padding 1: twice the size.
fn conv_t(x: &T, cv: &Conv) -> T {
    let (h, w) = (x.h * 2, x.w * 2);
    let mut out = T::new(cv.cout, h, w);
    rows(&mut out, |oy, r| {
        for o in 0..cv.cout {
            let acc = &mut r[o * w..(o + 1) * w];
            acc.fill(cv.b[o]);
            // oy = 2·iy − 1 + ky
            for ky in 0..4 {
                let Some(iy) = (oy + 1).checked_sub(ky).filter(|v| v % 2 == 0).map(|v| v / 2).filter(|&v| v < x.h) else { continue };
                for i in 0..cv.cin {
                    let src = x.row(iy, i);
                    let wk = &cv.w[((i * cv.cout + o) * 4 + ky) * 4..][..4];
                    for (kx, &wv) in wk.iter().enumerate() {
                        for (ix, v) in src.iter().enumerate() {
                            if let Some(a) = (2 * ix + kx).checked_sub(1).and_then(|ox| acc.get_mut(ox)) {
                                *a += wv * v;
                            }
                        }
                    }
                }
            }
        }
    });
    out
}

/// PyTorch's `pixel_shuffle(2)`: channel `4c + 2i + j` → channel `c` at `(2y + i, 2x + j)`.
fn shuffle(x: &T) -> T {
    let mut out = T::new(x.c / 4, x.h * 2, x.w * 2);
    for c in 0..out.c {
        for y in 0..out.h {
            for xx in 0..out.w {
                out.d[(y * out.c + c) * out.w + xx] = x.at(4 * c + 2 * (y % 2) + xx % 2, y / 2, xx / 2);
            }
        }
    }
    out
}

/// `F.interpolate(scale_factor = f, mode = "bilinear", align_corners = False)`: size `⌊n·f⌋`, source `(d + ½)/f − ½`
/// (at least 0), no antialiasing.
fn resize(x: &T, f: f32) -> T {
    if f == 1.0 {
        return x.clone();
    }
    let (h, w) = (((x.h as f32) * f) as usize, ((x.w as f32) * f) as usize);
    let src = |d: usize, n: usize| {
        let s = ((d as f32 + 0.5) / f - 0.5).max(0.0);
        let i0 = (s as usize).min(n - 1);
        (i0, (i0 + 1).min(n - 1), s - i0 as f32)
    };
    let xs: Vec<_> = (0..w).map(|d| src(d, x.w)).collect();
    let mut out = T::new(x.c, h, w);
    rows(&mut out, |y, r| {
        let (y0, y1, ly) = src(y, x.h);
        for c in 0..x.c {
            let (a, b) = (x.row(y0, c), x.row(y1, c));
            for (v, &(x0, x1, lx)) in r[c * w..(c + 1) * w].iter_mut().zip(&xs) {
                let top = a[x0] + (a[x1] - a[x0]) * lx;
                let bot = b[x0] + (b[x1] - b[x0]) * lx;
                *v = top + (bot - top) * ly;
            }
        }
    });
    out
}

/// `warp`: every channel of `x` sampled at `(x + fx, y + fy)` (`flow` channels `f`, `f + 1`), bilinear, clamped to
/// the border (`grid_sample`, `align_corners = True`, `padding_mode = "border"`).
fn warp(x: &T, flow: &T, f: usize) -> T {
    let mut out = T::new(x.c, x.h, x.w);
    let (mw, mh) = ((x.w - 1) as f32, (x.h - 1) as f32);
    rows(&mut out, |y, r| {
        let (fx, fy) = (flow.row(y, f), flow.row(y, f + 1));
        for xx in 0..x.w {
            let sx = (xx as f32 + fx[xx]).clamp(0.0, mw);
            let sy = (y as f32 + fy[xx]).clamp(0.0, mh);
            let (x0, y0) = (sx as usize, sy as usize);
            let (x1, y1) = ((x0 + 1).min(x.w - 1), (y0 + 1).min(x.h - 1));
            let (lx, ly) = (sx - x0 as f32, sy - y0 as f32);
            for c in 0..x.c {
                let (a, b) = (x.row(y0, c), x.row(y1, c));
                let top = a[x0] + (a[x1] - a[x0]) * lx;
                let bot = b[x0] + (b[x1] - b[x0]) * lx;
                r[c * x.w + xx] = top + (bot - top) * ly;
            }
        }
    });
    out
}

impl Block {
    /// `IFBlock.forward`: (flow, mask, features) at `x`'s size.
    fn run(&self, x: &T, flow: Option<&T>, scale: f32) -> (T, T, T) {
        let mut x = resize(x, 1.0 / scale);
        if let Some(f) = flow {
            x = cat(&[&x, &resize(f, 1.0 / scale).map(|v| v / scale)]);
        }
        let mut feat = conv(&conv(&x, &self.conv0[0], 2).map(lrelu), &self.conv0[1], 2).map(lrelu);
        for (cv, beta) in &self.res {
            let mut y = conv(&feat, cv, 1);
            for (i, (v, s)) in y.d.iter_mut().zip(&feat.d).enumerate() {
                *v = lrelu(*v * beta[i / y.w % y.c] + s);
            }
            feat = y;
        }
        let tmp = resize(&shuffle(&conv_t(&feat, &self.last)), scale);
        (tmp.channels(0, 4).map(|v| v * scale), tmp.channels(4, 5), tmp.channels(5, 13))
    }
}

impl Model {
    /// The published file, checked by its SHA-256: a PyTorch zip whose `data.pkl` names each tensor
    /// (`module.<layer>.weight`, `.bias`, `.beta`) before its storage `data/<key>` (little-endian `f32`).
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let sum: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        if sum != MODEL_SHA256 {
            return Err(format!("{}: not RIFE 4.25's {MODEL_FILE} (SHA-256 {sum})", path.display()));
        }
        let zip = Zip::open(&mut Cursor::new(&bytes))?;
        let pkl = zip.names().find(|n| n.ends_with("/data.pkl") || *n == "data.pkl").ok_or(format!("{MODEL_FILE}: no data.pkl"))?.to_string();
        let root = &pkl[..pkl.len() - "data.pkl".len()];
        let strings = super::rrdb::pickle_strings(&zip.read(&mut Cursor::new(&bytes), &pkl)?)?;
        let tensor = |name: &str, len: usize| -> Result<Vec<f32>, String> {
            let name = format!("module.{name}");
            let at = strings.iter().position(|s| *s == name).ok_or(format!("{MODEL_FILE}: no {name}"))?;
            let key = strings[at + 1..].iter().find(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())).ok_or(format!("{MODEL_FILE}: no storage for {name}"))?;
            let raw = zip.read(&mut Cursor::new(&bytes), &format!("{root}data/{key}"))?;
            if raw.len() != len * 4 {
                return Err(format!("{MODEL_FILE}: {name} holds {} bytes, not {}", raw.len(), len * 4));
            }
            Ok(raw.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
        };
        let conv = |name: &str, cin: usize, cout: usize, k: usize| -> Result<Conv, String> {
            Ok(Conv { cin, cout, k, w: tensor(&format!("{name}.weight"), cin * cout * k * k)?, b: tensor(&format!("{name}.bias"), cout)? })
        };
        let encode = [conv("encode.cnn0", 3, 16, 3)?, conv("encode.cnn1", 16, 16, 3)?, conv("encode.cnn2", 16, 16, 3)?, conv("encode.cnn3", 16, 4, 4)?];
        let mut blocks = Vec::new();
        for (b, &c) in WIDTHS.iter().enumerate() {
            let cin = if b == 0 { 7 + 8 } else { 8 + 4 + 8 + 8 };
            let p = format!("block{b}");
            let res = (0..8)
                .map(|r| Ok((conv(&format!("{p}.convblock.{r}.conv"), c, c, 3)?, tensor(&format!("{p}.convblock.{r}.beta"), c)?)))
                .collect::<Result<_, String>>()?;
            blocks.push(Block {
                conv0: [conv(&format!("{p}.conv0.0.0"), cin, c / 2, 3)?, conv(&format!("{p}.conv0.1.0"), c / 2, c, 3)?],
                res,
                last: conv(&format!("{p}.lastconv.0"), c, LAST, 4)?,
            });
        }
        debug_assert!(blocks.iter().all(|b| b.last.k == 4) && encode[3].k == 4);
        Ok(Self { encode, blocks })
    }

    /// `Head`: 4 feature planes of a frame's RGB.
    fn encode(&self, rgb: &T) -> T {
        let e = &self.encode;
        let x = conv(rgb, &e[0], 2).map(lrelu);
        let x = conv(&x, &e[1], 1).map(lrelu);
        let x = conv(&x, &e[2], 1).map(lrelu);
        conv_t(&x, &e[3])
    }

    /// `IFNet.forward` at time ½: the frame between `a` and `b` (planes in 0..1, every channel warped; the flow from the
    /// first three). `scale` is the run's (`RIFE_HDv3.inference`), the sides multiples of [`Model::multiple`].
    fn between_planes(&self, a: &T, b: &T, scale: f32) -> T {
        let (f0, f1) = (self.encode(&a.channels(0, 3)), self.encode(&b.channels(0, 3)));
        let mut t = T::new(1, a.h, a.w);
        t.d.fill(0.5);
        let (mut flow, mut mask, mut feat): (Option<T>, T, T) = (None, T::new(0, 0, 0), T::new(0, 0, 0));
        let (mut wa, mut wb) = (a.clone(), b.clone());
        for (blk, s) in self.blocks.iter().zip(SCALES) {
            let s = s / scale;
            match flow.take() {
                None => {
                    let (fl, m, ft) = blk.run(&cat(&[&a.channels(0, 3), &b.channels(0, 3), &f0, &f1, &t]), None, s);
                    (flow, mask, feat) = (Some(fl), m, ft);
                }
                Some(fl) => {
                    let (wf0, wf1) = (warp(&f0, &fl, 0), warp(&f1, &fl, 2));
                    let x = cat(&[&wa.channels(0, 3), &wb.channels(0, 3), &wf0, &wf1, &t, &mask, &feat]);
                    let (fd, m, ft) = blk.run(&x, Some(&fl), s);
                    let mut fl = fl;
                    fl.d.iter_mut().zip(&fd.d).for_each(|(v, d)| *v += d);
                    (flow, mask, feat) = (Some(fl), m, ft);
                }
            }
            let fl = flow.as_ref().unwrap();
            (wa, wb) = (warp(a, fl, 0), warp(b, fl, 2));
        }
        let mut out = wa;
        for y in 0..out.h {
            let m = mask.row(y, 0).to_vec();
            for c in 0..out.c {
                let i = (y * out.c + c) * out.w;
                for (x, mv) in m.iter().enumerate() {
                    let s = 1.0 / (1.0 + (-mv).exp());
                    out.d[i + x] = out.d[i + x] * s + wb.d[i + x] * (1.0 - s);
                }
            }
        }
        out
    }

    /// What a frame's sides are padded to at `scale` (`max(128, 128/scale)`, Practical-RIFE's inference).
    pub fn multiple(scale: f32) -> usize {
        128usize.max((128.0 / scale).round() as usize)
    }

    /// The frame between the RGBA frames `a` and `b` (`w` × `h`), alpha included; `scale` 1/factor when the frames
    /// are an upscaled video's or head's (the flow found at the original's detail).
    pub fn between(&self, a: &[u8], b: &[u8], w: usize, h: usize, scale: f32) -> Vec<u8> {
        let m = Self::multiple(scale);
        let (pw, ph) = (w.next_multiple_of(m), h.next_multiple_of(m));
        // Zero padding right and below, as Practical-RIFE's `F.pad`.
        let planes = |rgba: &[u8]| {
            let mut t = T::new(4, ph, pw);
            for y in 0..h {
                for x in 0..w {
                    for c in 0..4 {
                        t.d[(y * 4 + c) * pw + x] = rgba[(y * w + x) * 4 + c] as f32 / 255.0;
                    }
                }
            }
            t
        };
        let mid = self.between_planes(&planes(a), &planes(b), scale);
        let mut out = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                for c in 0..4 {
                    out[(y * w + x) * 4 + c] = (mid.at(c, y, x) * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> Option<Model> {
        let Some(p) = default_path() else {
            eprintln!("no {MODEL_FILE} (IG2_MODEL_DIR); skipping");
            return None;
        };
        Some(Model::load(&p).unwrap())
    }

    /// The layers' arithmetic against hand-worked values.
    #[test]
    fn the_layers_match_pytorch() {
        // 1×2×2 → ×2 bilinear, half-texel centres: the edges clamp, the middle quarters.
        let x = T { c: 1, h: 2, w: 2, d: vec![0.0, 4.0, 8.0, 12.0] };
        let up = resize(&x, 2.0);
        assert_eq!(up.row(0, 0), [0.0, 1.0, 3.0, 4.0]);
        assert_eq!(up.row(1, 0), [2.0, 3.0, 5.0, 6.0]);
        // ½: each 2×2's centre.
        let down = resize(&up, 0.5);
        assert_eq!(down.d, [1.5, 4.5, 7.5, 10.5]);
        // The pixel shuffle's channel order.
        let p = T { c: 4, h: 1, w: 1, d: vec![1.0, 2.0, 3.0, 4.0] };
        assert_eq!(shuffle(&p).d, [1.0, 2.0, 3.0, 4.0]);
        // A flow of (+1, 0) reads the right neighbour, the border repeats.
        let flow = T { c: 2, h: 2, w: 2, d: vec![1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0] };
        assert_eq!(warp(&x, &flow, 0).d, [4.0, 4.0, 12.0, 12.0]);
        // A transposed 4×4 stride-2 convolution of one texel spreads the middle 2×2 of its kernel.
        let k = Conv { cin: 1, cout: 1, k: 4, w: (0..16).map(|v| v as f32).collect(), b: vec![0.0] };
        let one = T { c: 1, h: 1, w: 1, d: vec![1.0] };
        assert_eq!(conv_t(&one, &k).d, [5.0, 6.0, 9.0, 10.0]);
        // A 3×3 stride-2 convolution reads its window from (−1, −1).
        let k3 = Conv { cin: 1, cout: 1, k: 3, w: vec![0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], b: vec![0.5] };
        let x4 = T { c: 1, h: 4, w: 4, d: (0..16).map(|v| v as f32).collect() };
        assert_eq!(conv(&x4, &k3, 2).d, [5.5, 9.5, 21.5, 25.5]);
        assert_eq!(conv(&x4, &k3, 1).row(0, 0), [5.5, 7.5, 9.5, 3.5]);
    }

    #[test]
    fn a_wrong_file_is_refused() {
        let p = std::env::temp_dir().join(format!("ig2-rife-{}.pkl", std::process::id()));
        std::fs::write(&p, b"not a model").unwrap();
        assert!(Model::load(&p).err().unwrap().contains("not RIFE 4.25"));
        std::fs::remove_file(&p).unwrap();
    }

    /// A smooth pattern moving 8 texels to the right: the network's in-between frame is the pattern moved 4 (far
    /// closer than the two frames' average), alpha kept; a still frame stays itself.
    #[test]
    fn the_in_between_frame_moves_halfway() {
        let Some(m) = model() else { return };
        let (w, h) = (128usize, 96usize);
        let pic = |shift: f32| -> Vec<u8> {
            (0..w * h)
                .flat_map(|i| {
                    let (x, y) = ((i % w) as f32 - shift, (i / w) as f32);
                    let v = |a: f32, b: f32| (128.0 + 100.0 * (x * a).sin() * (y * b).cos()) as u8;
                    [v(0.11, 0.07), v(0.05, 0.13), v(0.17, 0.03), 255]
                })
                .collect()
        };
        let (a, b, want) = (pic(0.0), pic(8.0), pic(4.0));
        let mid = m.between(&a, &b, w, h, 1.0);
        let mean = |p: &[u8]| {
            // Away from the left edge, where the moved pattern has no source.
            let inner = (0..w * h).filter(|i| (16..w - 16).contains(&(i % w)) && (8..h - 8).contains(&(i / w)));
            let n = inner.clone().count() as f32 * 3.0;
            inner.flat_map(|i| (0..3).map(move |c| (i * 4 + c, c))).map(|(j, _)| (p[j] as f32 - want[j] as f32).abs()).sum::<f32>() / n
        };
        let blend: Vec<u8> = a.iter().zip(&b).map(|(x, y)| ((*x as u16 + *y as u16) / 2) as u8).collect();
        let (got, avg) = (mean(&mid), mean(&blend));
        eprintln!("in-between {got:.2} levels off, the average {avg:.2}");
        assert!(got < 3.0 && got * 4.0 < avg, "{got} vs {avg}");
        assert!(mid.chunks_exact(4).all(|p| p[3] == 255));
        let still = m.between(&a, &a, w, h, 1.0);
        assert!(still.iter().zip(&a).all(|(x, y)| x.abs_diff(*y) <= 2));
    }
}
