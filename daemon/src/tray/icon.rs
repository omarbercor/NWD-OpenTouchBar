use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject, HGDIOBJ};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, HICON, ICONINFO};

/// Builds a crisp 32x32 #FF5A1F squircle TouchBar tray icon in memory.
pub fn create_opentouchbar_tray_icon() -> Option<HICON> {
    const SIZE: i32 = 32;
    let mut bgra = vec![0u8; (SIZE * SIZE * 4) as usize];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let idx = ((y * SIZE + x) * 4) as usize;
            let fx = (x as f32 + 0.5) - 15.5;
            let fy = (y as f32 + 0.5) - 15.5;
            // Squircle-ish superellipse distance (p = 4)
            let nx = fx.abs() / 14.5;
            let ny = fy.abs() / 14.5;
            let dist = (nx.powi(4) + ny.powi(4)).powf(0.25);
            if dist > 1.0 {
                continue;
            }

            let alpha = ((1.0 - dist) * 14.0).clamp(0.0, 1.0);
            let is_glyph = is_touchbar_glyph(x, y);
            let (r, g, b) = if is_glyph { (239, 64, 53) } else { (18, 20, 25) };
            let a = (alpha * 255.0) as u8;
            bgra[idx] = b;
            bgra[idx + 1] = g;
            bgra[idx + 2] = r;
            bgra[idx + 3] = a;
        }
    }

    let mask_bytes = vec![0u8; (SIZE * SIZE / 8) as usize];
    unsafe {
        let color_bmp = CreateBitmap(SIZE, SIZE, 1, 32, Some(bgra.as_ptr().cast()));
        let mask_bmp = CreateBitmap(SIZE, SIZE, 1, 1, Some(mask_bytes.as_ptr().cast()));
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };
        let icon = CreateIconIndirect(&info).ok();
        let _ = DeleteObject(HGDIOBJ(color_bmp.0));
        let _ = DeleteObject(HGDIOBJ(mask_bmp.0));
        icon
    }
}

fn is_touchbar_glyph(x: i32, y: i32) -> bool {
    // 2x3 TouchBar grid matching NWD OpenTouchBar icon.svg (#EF4035)
    let in_row1 = (8..=14).contains(&y);
    let in_row2 = (17..=23).contains(&y);
    let in_cols = (6..=11).contains(&x) || (13..=18).contains(&x) || (20..=25).contains(&x);
    (in_row1 || in_row2) && in_cols
}
