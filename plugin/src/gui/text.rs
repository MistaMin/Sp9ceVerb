//! Lettering for the editor: Core Text (Avenir Next) on macOS, GoodLookinDri's
//! bundled Inter (OFL) on Windows and Linux. Text is drawn straight into the
//! frame's pixel buffer.

use openplugin::dri::goodlookindri::color::Color;
use openplugin::dri::goodlookindri::scene::Rect;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    Medium,
    Demi,
}

/// How a piece of text should be set.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub size: f32,
    pub weight: Weight,
    /// Extra space between letters, in points.
    pub tracking: f32,
}

impl Style {
    /// The house rules: big text is demi-bold, small capitals are tracked out.
    pub fn for_text(text: &str, size: f32) -> Style {
        let caps = text.chars().any(|c| c.is_alphabetic()) && !text.chars().any(|c| c.is_lowercase());
        if size >= 18.0 {
            Style { size, weight: Weight::Demi, tracking: if caps { size * 0.09 } else { 0.2 } }
        } else if caps {
            Style { size, weight: if size >= 10.4 { Weight::Demi } else { Weight::Medium }, tracking: size * 0.11 }
        } else {
            Style { size, weight: Weight::Medium, tracking: 0.1 }
        }
    }
}

/// One run of text. `y` is the baseline; `centre` centres it on `x`.
#[derive(Clone, Debug)]
pub struct Run {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub colour: Color,
    pub size: f32,
    pub centre: bool,
    pub clip: Option<Rect>,
}

/// Width of the text as drawn (without the tracking after the last letter).
pub fn width(text: &str, style: Style) -> f32 {
    platform::width(text, style)
}

/// Height of a capital letter, for centring text on a line.
pub fn cap_height(style: Style) -> f32 {
    platform::cap_height(style)
}

/// Draw runs into a `0x00RRGGBB` buffer of `w` by `h` pixels at `scale`.
pub fn draw(pixels: &mut [u32], w: usize, h: usize, scale: f32, runs: &[Run]) {
    platform::draw(pixels, w, h, scale, runs)
}

#[cfg(target_os = "macos")]
#[allow(non_upper_case_globals, clashing_extern_declarations, clippy::missing_safety_doc)]
mod platform {
    use super::{Run, Style, Weight};
    use openplugin::dri::goodlookindri::color::Color;
    use std::ffi::c_void;
    use std::sync::Mutex;

    type Ref = *const c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGSize {
        w: f64,
        h: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGRect {
        origin: CGPoint,
        size: CGSize,
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFTypeDictionaryKeyCallBacks: c_void;
        static kCFTypeDictionaryValueCallBacks: c_void;
        fn CFStringCreateWithBytes(alloc: Ref, bytes: *const u8, len: isize, encoding: u32, external: u8) -> Ref;
        fn CFDictionaryCreate(alloc: Ref, keys: *const Ref, values: *const Ref, n: isize, kcb: *const c_void, vcb: *const c_void) -> Ref;
        fn CFAttributedStringCreate(alloc: Ref, string: Ref, attributes: Ref) -> Ref;
        fn CFNumberCreate(alloc: Ref, kind: isize, value: *const c_void) -> Ref;
        fn CFRelease(obj: Ref);
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGColorSpaceCreateDeviceRGB() -> Ref;
        fn CGColorSpaceRelease(cs: Ref);
        fn CGColorCreate(space: Ref, components: *const f64) -> Ref;
        fn CGColorRelease(c: Ref);
        fn CGBitmapContextCreate(data: *mut c_void, w: usize, h: usize, bpc: usize, bpr: usize, space: Ref, info: u32) -> Ref;
        fn CGContextRelease(ctx: Ref);
        fn CGContextScaleCTM(ctx: Ref, sx: f64, sy: f64);
        fn CGContextSetTextPosition(ctx: Ref, x: f64, y: f64);
        fn CGContextSaveGState(ctx: Ref);
        fn CGContextRestoreGState(ctx: Ref);
        fn CGContextClipToRect(ctx: Ref, rect: CGRect);
        fn CGContextSetShouldSmoothFonts(ctx: Ref, on: u8);
        fn CGContextSetAllowsFontSubpixelPositioning(ctx: Ref, on: u8);
        fn CGContextSetShouldSubpixelPositionFonts(ctx: Ref, on: u8);
    }
    #[link(name = "CoreText", kind = "framework")]
    extern "C" {
        static kCTFontAttributeName: Ref;
        static kCTForegroundColorAttributeName: Ref;
        static kCTKernAttributeName: Ref;
        fn CTFontCreateWithName(name: Ref, size: f64, matrix: *const c_void) -> Ref;
        fn CTLineCreateWithAttributedString(s: Ref) -> Ref;
        fn CTLineGetTypographicBounds(line: Ref, ascent: *mut f64, descent: *mut f64, leading: *mut f64) -> f64;
        fn CTLineDraw(line: Ref, ctx: Ref);
        fn CTFontGetCapHeight(font: Ref) -> f64;
    }

    struct Font {
        weight: Weight,
        size_bits: u32,
        font: usize,
    }

    static FONTS: Mutex<Vec<Font>> = Mutex::new(Vec::new());

    unsafe fn cf_string(s: &str) -> Ref {
        CFStringCreateWithBytes(std::ptr::null(), s.as_ptr(), s.len() as isize, 0x0800_0100, 0)
    }

    unsafe fn font(weight: Weight, size: f32) -> Ref {
        let mut cache = FONTS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(f) = cache.iter().find(|f| f.weight == weight && f.size_bits == size.to_bits()) {
            return f.font as Ref;
        }
        let name = match weight {
            Weight::Medium => "AvenirNext-Medium",
            Weight::Demi => "AvenirNext-DemiBold",
        };
        let cf = cf_string(name);
        let f = CTFontCreateWithName(cf, size as f64, std::ptr::null());
        CFRelease(cf);
        if cache.len() > 64 {
            cache.clear(); // sizes in use are few; this only guards against growth
        }
        cache.push(Font { weight, size_bits: size.to_bits(), font: f as usize });
        f
    }

    unsafe fn line(text: &str, style: Style, colour: Option<Color>) -> Ref {
        let f = font(style.weight, style.size);
        let s = cf_string(text);
        let kern = style.tracking as f64;
        let number = CFNumberCreate(std::ptr::null(), 13, &kern as *const f64 as *const c_void); // kCFNumberFloat64Type
        let mut keys = vec![kCTFontAttributeName, kCTKernAttributeName];
        let mut values = vec![f, number];
        let mut cg = std::ptr::null();
        if let Some(c) = colour {
            let space = CGColorSpaceCreateDeviceRGB();
            let comps = [c.r() as f64 / 255.0, c.g() as f64 / 255.0, c.b() as f64 / 255.0, c.a() as f64 / 255.0];
            cg = CGColorCreate(space, comps.as_ptr());
            CGColorSpaceRelease(space);
            keys.push(kCTForegroundColorAttributeName);
            values.push(cg);
        }
        let dict = CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            keys.len() as isize,
            &kCFTypeDictionaryKeyCallBacks,
            &kCFTypeDictionaryValueCallBacks,
        );
        let attributed = CFAttributedStringCreate(std::ptr::null(), s, dict);
        let l = CTLineCreateWithAttributedString(attributed);
        CFRelease(attributed);
        CFRelease(dict);
        CFRelease(number);
        CFRelease(s);
        if !cg.is_null() {
            CGColorRelease(cg);
        }
        l
    }

    pub fn width(text: &str, style: Style) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        unsafe {
            let l = line(text, style, None);
            let w = CTLineGetTypographicBounds(l, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            CFRelease(l);
            (w as f32 - style.tracking).max(0.0)
        }
    }

    pub fn cap_height(style: Style) -> f32 {
        unsafe { CTFontGetCapHeight(font(style.weight, style.size)) as f32 }
    }

    pub fn draw(pixels: &mut [u32], w: usize, h: usize, scale: f32, runs: &[Run]) {
        if runs.is_empty() || w == 0 || h == 0 {
            return;
        }
        unsafe {
            let space = CGColorSpaceCreateDeviceRGB();
            // kCGImageAlphaNoneSkipFirst | kCGBitmapByteOrder32Little
            let ctx = CGBitmapContextCreate(pixels.as_mut_ptr() as *mut c_void, w, h, 8, w * 4, space, 6 | (2 << 12));
            CGColorSpaceRelease(space);
            if ctx.is_null() {
                return;
            }
            CGContextScaleCTM(ctx, scale as f64, scale as f64);
            CGContextSetShouldSmoothFonts(ctx, 0);
            CGContextSetAllowsFontSubpixelPositioning(ctx, 1);
            CGContextSetShouldSubpixelPositionFonts(ctx, 1);
            let logical_h = h as f64 / scale as f64;
            for run in runs {
                if run.text.is_empty() {
                    continue;
                }
                let style = Style::for_text(&run.text, run.size);
                let l = line(&run.text, style, Some(run.colour));
                let full = CTLineGetTypographicBounds(l, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
                let drawn = full - style.tracking as f64;
                let x = if run.centre { run.x as f64 - drawn * 0.5 } else { run.x as f64 };
                CGContextSaveGState(ctx);
                if let Some(c) = run.clip {
                    CGContextClipToRect(ctx, CGRect {
                        origin: CGPoint { x: c.x as f64, y: logical_h - (c.y + c.h) as f64 },
                        size: CGSize { w: c.w as f64, h: c.h as f64 },
                    });
                }
                CGContextSetTextPosition(ctx, x, logical_h - run.y as f64);
                CTLineDraw(l, ctx);
                CGContextRestoreGState(ctx);
                CFRelease(l);
            }
            CGContextRelease(ctx);
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::{Run, Style, Weight};
    use goodlookindri_shell::text::{self as dri_text, bundled, GlyphCache};
    use openplugin::dri::goodlookindri::color::Color;
    use openplugin::dri::goodlookindri::scene::FontId;
    use std::sync::{Mutex, OnceLock};

    fn font_id(weight: Weight) -> FontId {
        match weight {
            Weight::Medium => {
                static MEDIUM: OnceLock<FontId> = OnceLock::new();
                *MEDIUM.get_or_init(|| dri_text::register(bundled::INTER_REGULAR).unwrap_or(FontId::DEFAULT))
            }
            Weight::Demi => {
                static DEMI: OnceLock<FontId> = OnceLock::new();
                *DEMI.get_or_init(|| dri_text::register(bundled::INTER_SEMIBOLD).unwrap_or(FontId::DEFAULT))
            }
        }
    }

    fn cap_ratio(weight: Weight) -> f32 {
        let measure = |w: Weight| {
            let m = dri_text::face_of(font_id(w)).metrics('H', 1000.0);
            (m.ymin as f32 + m.height as f32) / 1000.0
        };
        match weight {
            Weight::Medium => {
                static R: OnceLock<f32> = OnceLock::new();
                *R.get_or_init(|| measure(Weight::Medium))
            }
            Weight::Demi => {
                static R: OnceLock<f32> = OnceLock::new();
                *R.get_or_init(|| measure(Weight::Demi))
            }
        }
    }

    /// Pen positions for each character, with pair kerning and inter-letter tracking.
    fn layout(id: FontId, text: &str, px: f32, tracking_px: f32) -> (Vec<(char, f32)>, f32) {
        let face = dri_text::face_of(id);
        let mut pen = 0.0f32;
        let mut prev: Option<char> = None;
        let mut out = Vec::with_capacity(text.len());
        for c in text.chars() {
            if let Some(p) = prev {
                pen += face.horizontal_kern(p, c, px).unwrap_or(0.0) + tracking_px;
            }
            out.push((c, pen));
            pen += face.metrics(c, px).advance_width;
            prev = Some(c);
        }
        (out, pen)
    }

    pub fn width(text: &str, style: Style) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        layout(font_id(style.weight), text, dri_text::quantise(style.size), style.tracking).1
    }

    pub fn cap_height(style: Style) -> f32 {
        style.size * cap_ratio(style.weight)
    }

    fn luma(r: u8, g: u8, b: u8) -> u32 {
        2 * u32::from(r) + 5 * u32::from(g) + u32::from(b)
    }

    pub fn draw(pixels: &mut [u32], w: usize, h: usize, scale: f32, runs: &[Run]) {
        if runs.is_empty() || w == 0 || h == 0 || !scale.is_finite() || scale <= 0.0 || pixels.len() < w * h {
            return;
        }
        static CACHE: OnceLock<Mutex<GlyphCache>> = OnceLock::new();
        let mut cache = CACHE.get_or_init(|| Mutex::new(GlyphCache::default())).lock().unwrap_or_else(|e| e.into_inner());
        for run in runs {
            if run.text.is_empty() {
                continue;
            }
            let style = Style::for_text(&run.text, run.size);
            let id = font_id(style.weight);
            let px = dri_text::quantise(style.size * scale);
            let tracking_px = style.tracking * scale;
            let (pens, total) = layout(id, &run.text, px, tracking_px);
            let x0 = if run.centre { run.x * scale - total * 0.5 } else { run.x * scale };
            let baseline = run.y * scale;
            let (cx0, cy0, cx1, cy1) = match run.clip {
                Some(c) => (
                    (c.x * scale).floor().clamp(0.0, w as f32) as i64,
                    (c.y * scale).floor().clamp(0.0, h as f32) as i64,
                    ((c.x + c.w) * scale).ceil().clamp(0.0, w as f32) as i64,
                    ((c.y + c.h) * scale).ceil().clamp(0.0, h as f32) as i64,
                ),
                None => (0, 0, w as i64, h as i64),
            };
            let col: Color = run.colour;
            let fg_luma = luma(col.r(), col.g(), col.b());
            let alpha = col.alpha_f();
            for (c, pen) in pens {
                let g = cache.get_in(id, c, px);
                let ox = (x0 + pen).round() as i64 + i64::from(g.left);
                let oy = (baseline - g.top as f32).round() as i64;
                for row in 0..g.height {
                    let py = oy + row as i64;
                    if py < cy0 || py >= cy1 {
                        continue;
                    }
                    let row_off = py as usize * w;
                    for col_i in 0..g.width {
                        let px_x = ox + col_i as i64;
                        if px_x < cx0 || px_x >= cx1 {
                            continue;
                        }
                        let raw = g.coverage[row * g.width + col_i];
                        if raw == 0 {
                            continue;
                        }
                        let cov = f32::from(raw) / 255.0;
                        let dst = &mut pixels[row_off + px_x as usize];
                        // Match GoodLookinDri's rasteriser: lift sRGB edges for light text on dark ground.
                        let cov = if fg_luma > luma((*dst >> 16) as u8, (*dst >> 8) as u8, *dst as u8) {
                            cov.powf(1.0 / 1.45)
                        } else {
                            cov
                        };
                        let a = alpha * cov;
                        if a <= 0.0 {
                            continue;
                        }
                        let mix = |s: u8, d: u32| (d as f32 + (f32::from(s) - d as f32) * a).round() as u32;
                        let (dr, dg, db) = ((*dst >> 16) & 255, (*dst >> 8) & 255, *dst & 255);
                        *dst = (mix(col.r(), dr) << 16) | (mix(col.g(), dg) << 8) | mix(col.b(), db);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_cap_height_and_draw_behave_consistently() {
        let style = Style::for_text("REVERB TIME", 12.0);
        assert_eq!(width("", style), 0.0);
        assert!(width("REVERB TIME", style) > width("REVERB", style));
        let cap = cap_height(style);
        assert!(cap > 6.0 && cap < 12.0, "unexpected cap height {cap}");

        let (w, h) = (120, 40);
        let mut pixels = vec![0x0007_0912u32; w * h];
        let clip = Rect::new(0.0, 0.0, 50.0, 40.0);
        let runs = [Run {
            x: 10.0,
            y: 25.0,
            text: "SP9CEVERB".into(),
            colour: Color(0xffe9_eef7),
            size: 16.0,
            centre: false,
            clip: Some(clip),
        }];
        draw(&mut pixels, w, h, 1.0, &runs);
        let lit_inside = (0..h).any(|y| (0..50).any(|x| pixels[y * w + x] != 0x0007_0912));
        let lit_outside = (0..h).any(|y| (51..w).any(|x| pixels[y * w + x] != 0x0007_0912));
        assert!(lit_inside, "text drew no pixels inside clip");
        assert!(!lit_outside, "text drew pixels outside clip");
    }
}
