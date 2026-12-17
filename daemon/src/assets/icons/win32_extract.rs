use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder};
use windows::core::PCWSTR;
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::UI::Shell::ExtractIconExW;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

struct OwnedIcon(HICON);
impl Drop for OwnedIcon {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe { let _ = DestroyIcon(self.0); }
        }
    }
}

struct OwnedBitmap(HBITMAP);
impl Drop for OwnedBitmap {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe { let _ = DeleteObject(HGDIOBJ(self.0 .0)); }
        }
    }
}

struct ScreenDc(HDC);
impl ScreenDc {
    fn acquire() -> Option<Self> {
        let hdc = unsafe { GetDC(None) };
        (!hdc.is_invalid()).then_some(Self(hdc))
    }
}
impl Drop for ScreenDc {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe { let _ = ReleaseDC(None, self.0); }
        }
    }
}

#[repr(C)]
struct BitmapInfoWithColors {
    header: BITMAPINFOHEADER,
    colors: [u32; 256],
}

pub fn extract_icon_at_index_png(exe_path: &Path, icon_index: i32) -> Option<Vec<u8>> {
    if !exe_path.exists() {
        return None;
    }
    let mut wide: Vec<u16> = exe_path.as_os_str().encode_wide().collect();
    wide.push(0);

    let mut large_icon = HICON::default();
    let count =
        unsafe { ExtractIconExW(PCWSTR(wide.as_ptr()), icon_index, Some(&mut large_icon), None, 1) };
    if count == 0 || large_icon.is_invalid() {
        return None;
    }
    let icon = OwnedIcon(large_icon);

    let mut info = ICONINFO::default();
    if unsafe { GetIconInfo(icon.0, &mut info) }.is_err() {
        return None;
    }
    let color_bmp = OwnedBitmap(info.hbmColor);
    let mask_bmp = OwnedBitmap(info.hbmMask);
    if color_bmp.0.is_invalid() {
        return None;
    }

    let bmp = query_bitmap(color_bmp.0)?;
    let (w, h) = (bmp.bmWidth, bmp.bmHeight);
    if w <= 0 || h <= 0 || w > 512 || h > 512 {
        return None;
    }

    let dc = ScreenDc::acquire()?;
    let mut pixels = read_dib_32(dc.0, color_bmp.0, w, h)?;
    let (px_chunks, _) = pixels.as_chunks_mut::<4>();
    let has_alpha = px_chunks.iter().any(|px| px[3] != 0);
    if !has_alpha && !apply_mask_alpha(dc.0, mask_bmp.0, w, h, px_chunks) {
        for px in px_chunks.iter_mut() {
            px[3] = 255;
        }
    }

    for px in px_chunks {
        px.swap(0, 2); // BGRA -> RGBA
    }

    let mut png_bytes = Vec::new();
    PngEncoder::new(&mut png_bytes)
        .write_image(&pixels, w as u32, h as u32, ExtendedColorType::Rgba8)
        .ok()?;
    Some(png_bytes)
}

fn query_bitmap(hbm: HBITMAP) -> Option<BITMAP> {
    let mut bmp = BITMAP::default();
    let bytes = unsafe {
        GetObjectW(
            HGDIOBJ(hbm.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some((&mut bmp as *mut BITMAP).cast()),
        )
    };
    (bytes > 0).then_some(bmp)
}

fn apply_mask_alpha(
    hdc: HDC,
    mask_hbm: HBITMAP,
    w: i32,
    h: i32,
    px_chunks: &mut [[u8; 4]],
) -> bool {
    if mask_hbm.is_invalid() {
        return false;
    }
    let Some(mask_info) = query_bitmap(mask_hbm) else {
        return false;
    };
    if mask_info.bmWidth != w || mask_info.bmHeight < h || mask_info.bmHeight > 1024 {
        return false;
    }
    let Some(mask_px) = read_dib_32(hdc, mask_hbm, w, mask_info.bmHeight) else {
        return false;
    };
    let (mask_chunks, _) = mask_px.as_chunks::<4>();
    for (px, mask) in px_chunks.iter_mut().zip(mask_chunks.iter()) {
        px[3] = if mask[0] == 0 { 255 } else { 0 };
    }
    true
}

fn read_dib_32(hdc: HDC, hbm: HBITMAP, w: i32, h: i32) -> Option<Vec<u8>> {
    let mut bmi = BitmapInfoWithColors {
        header: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        colors: [0u32; 256],
    };
    let len = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
    let mut buf = vec![0u8; len];
    let lines = unsafe {
        GetDIBits(
            hdc,
            hbm,
            0,
            h as u32,
            Some(buf.as_mut_ptr().cast()),
            (&mut bmi as *mut BitmapInfoWithColors).cast::<BITMAPINFO>(),
            DIB_RGB_COLORS,
        )
    };
    (lines != 0).then_some(buf)
}
