
#![allow(non_snake_case)]

use std::ffi::{c_void, c_char};

// ============================================================
// QUICKGRID v0.3.0 - ADAPTIVE THEME
// Developed by Zonium
// ============================================================

// ============================================================
// 1. REAPER API TYPES
// ============================================================

type H = isize;

type Reg = unsafe extern "C" fn(
    *const c_char,
    *mut c_void,
) -> i32;

type Get = unsafe extern "C" fn(
    *const c_char,
) -> *mut c_void;

type Grid = unsafe extern "C" fn(
    *mut c_void,
    bool,
    *mut f64,
    *mut i32,
    *mut f64,
) -> i32;

type ThemeColor = unsafe extern "C" fn(
    *const c_char,
    i32,
) -> i32;

#[repr(C)]
pub struct Info {
    version: i32,
    main: H,
    register: Reg,
    get: Get,
}

// ============================================================
// 2. WIN32 STRUCTURES
// ============================================================

#[repr(C)]
#[derive(Default, PartialEq, Copy, Clone)]
struct Rect {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}

#[repr(C)]
struct Paint {
    dc: H,
    erase: i32,
    rect: Rect,
    restore: i32,
    inc: i32,
    res: [u8; 32],
}

#[repr(C)]
struct Class {
    style: u32,
    proc: unsafe extern "system" fn(
        H,
        u32,
        usize,
        isize,
    ) -> isize,
    ce: i32,
    we: i32,
    instance: H,
    icon: H,
    cursor: H,
    brush: H,
    menu: *const u8,
    name: *const u8,
}

// ============================================================
// 3. WIN32 USER32 API
// ============================================================

#[link(name = "user32")]
extern "system" {
    fn RegisterClassA(c: *const Class) -> u16;

    fn UnregisterClassA(
        n: *const u8,
        h: H,
    ) -> i32;

    fn CreateWindowExA(
        ex: u32,
        c: *const u8,
        n: *const u8,
        s: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        p: H,
        m: H,
        i: H,
        v: *mut c_void,
    ) -> H;

    fn DestroyWindow(h: H) -> i32;
    fn IsWindow(h: H) -> i32;
    fn IsWindowVisible(h: H) -> i32;

    fn EnumChildWindows(
        h: H,
        f: unsafe extern "system" fn(H, isize) -> i32,
        p: isize,
    ) -> i32;

    fn GetClassNameA(
        h: H,
        b: *mut u8,
        n: i32,
    ) -> i32;

    fn GetWindowTextA(
        h: H,
        b: *mut u8,
        n: i32,
    ) -> i32;

    fn GetClientRect(
        h: H,
        r: *mut Rect,
    ) -> i32;

    fn SetWindowPos(
        h: H,
        after: H,
        x: i32,
        y: i32,
        w: i32,
        ht: i32,
        flags: u32,
    ) -> i32;

    fn DefWindowProcA(
        h: H,
        m: u32,
        w: usize,
        l: isize,
    ) -> isize;

    fn BeginPaint(
        h: H,
        p: *mut Paint,
    ) -> H;

    fn EndPaint(
        h: H,
        p: *const Paint,
    ) -> i32;

    fn FillRect(
        dc: H,
        r: *const Rect,
        b: H,
    ) -> i32;

    fn DrawTextA(
        dc: H,
        t: *const u8,
        n: i32,
        r: *mut Rect,
        f: u32,
    ) -> i32;

    fn InvalidateRect(
        h: H,
        r: *const Rect,
        e: i32,
    ) -> i32;

    fn GetDpiForWindow(h: H) -> u32;

    fn LoadCursorA(
        h: H,
        n: usize,
    ) -> H;

    fn GetParent(h: H) -> H;

    fn GetWindowRect(
        h: H,
        r: *mut Rect,
    ) -> i32;

    fn MapWindowPoints(
        from: H,
        to: H,
        points: *mut Rect,
        count: u32,
    ) -> i32;

    fn ShowWindow(
        h: H,
        cmd: i32,
    ) -> i32;

    fn CreatePopupMenu() -> H;

    fn AppendMenuA(
        h: H,
        flags: u32,
        id: usize,
        text: *const u8,
    ) -> i32;

    fn TrackPopupMenu(
        h: H,
        flags: u32,
        x: i32,
        y: i32,
        res: i32,
        owner: H,
        r: *const Rect,
    ) -> u32;

    fn DestroyMenu(h: H) -> i32;
}

// ============================================================
// 4. WIN32 GDI API
// ============================================================

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(c: u32) -> H;

    fn DeleteObject(h: H) -> i32;

    fn SetBkMode(
        h: H,
        m: i32,
    ) -> i32;

    fn SetTextColor(
        h: H,
        c: u32,
    ) -> u32;

    fn GetStockObject(i: i32) -> H;

    fn SelectObject(
        dc: H,
        o: H,
    ) -> H;
}

// ============================================================
// 5. GLOBAL STATE
// ============================================================

static mut MAIN: H = 0;
static mut INSTANCE: H = 0;
static mut BAR: H = 0;
static mut PARENT: H = 0;
static mut FOUND: H = 0;

static mut REGISTER: Option<Reg> = None;
static mut GRID: Option<Grid> = None;
static mut THEME: Option<ThemeColor> = None;

static mut UPDATE: Option<
    unsafe extern "C" fn()
> = None;

static mut ACTIVE: i32 = -1;
static mut TRIP: bool = false;
static mut COMPACT: bool = false;

static mut LAST: Rect = Rect {
    l: 0,
    t: 0,
    r: 0,
    b: 0,
};

// ============================================================
// 6. GRID CONFIGURATION
// ============================================================

const NAME: &[u8] = b"ZoniumQuickGrid03\0";

const VALUES: [f64; 10] = [
    1.0 / 128.0,
    1.0 / 64.0,
    1.0 / 32.0,
    1.0 / 16.0,
    1.0 / 8.0,
    1.0 / 4.0,
    1.0 / 2.0,
    1.0,
    2.0,
    4.0,
];

const LABELS: [&[u8]; 11] = [
    b"1/128",
    b"1/64",
    b"1/32",
    b"1/16",
    b"1/8",
    b"1/4",
    b"1/2",
    b"1",
    b"2",
    b"4",
    b"T",
];

const WEIGHTS: [i32; 11] = [
    42,
    34,
    34,
    34,
    30,
    30,
    30,
    22,
    22,
    22,
    26,
];

// ============================================================
// 7. ADAPTIVE THEME ENGINE
// ============================================================

#[derive(Clone, Copy, PartialEq)]
struct Palette {
    bg: u32,
    button: u32,
    active: u32,
    text: u32,
    active_text: u32,
}

// Fallback palette used when the REAPER theme API
// is unavailable or a theme color cannot be retrieved.
//
// Windows COLORREF uses BGR instead of RGB.

static mut PALETTE: Palette = Palette {
    bg: 0x292929,
    button: 0x414141,
    active: 0xB55677,
    text: 0xEEEEEE,
    active_text: 0xFFFFFF,
};

// Retrieve a native REAPER theme color.

unsafe fn theme_color(
    key: &[u8],
    fallback: u32,
) -> u32 {
    if let Some(f) = THEME {
        let value = f(
            key.as_ptr() as _,
            0,
        );

        if value != -1 {
            return (value as u32) & 0xFFFFFF;
        }
    }

    fallback
}

// Calculate relative luminance from a COLORREF value.

fn luminance(color: u32) -> f64 {
    let linear = |value: u32| {
        let x = value as f64 / 255.0;

        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };

    let red = linear(color & 255);
    let green = linear((color >> 8) & 255);
    let blue = linear((color >> 16) & 255);

    0.2126 * red
        + 0.7152 * green
        + 0.0722 * blue
}

// Calculate contrast ratio between two colors.

fn contrast(a: u32, b: u32) -> f64 {
    let x = luminance(a);
    let y = luminance(b);

    (x.max(y) + 0.05)
        / (x.min(y) + 0.05)
}

// Preserve the theme text color when possible.
// Otherwise, select black or white automatically.

fn readable(
    background: u32,
    preferred: u32,
) -> u32 {
    if contrast(background, preferred) >= 4.5 {
        preferred
    } else if contrast(background, 0x000000)
        >= contrast(background, 0xFFFFFF)
    {
        0x000000
    } else {
        0xFFFFFF
    }
}

// Synchronize QuickGrid with the current REAPER theme.

unsafe fn sync_theme() {
    let bg = theme_color(
        b"col_main_bg2\0",
        0x292929,
    );

    let button = theme_color(
        b"col_buttonbg\0",
        0x414141,
    );

    let text = theme_color(
        b"col_toolbar_text\0",
        0xEEEEEE,
    );

    let mut active = theme_color(
        b"col_toolbar_text_on\0",
        0xB55677,
    );

    // Ensure that active and inactive buttons
    // remain visually distinguishable.

    if contrast(active, button) < 1.5 {
        active = if luminance(button) > 0.35 {
            0x333333
        } else {
            0xCCCCCC
        };
    }

    let palette = Palette {
        bg,
        button,
        active,
        text: readable(button, text),
        active_text: readable(active, text),
    };

    // Redraw only when the palette changes.

    if palette != PALETTE {
        PALETTE = palette;

        if BAR != 0 {
            InvalidateRect(
                BAR,
                std::ptr::null(),
                0,
            );
        }
    }
}

// ============================================================
// 8. REAPER GRID ENGINE
// ============================================================

// Read the current native REAPER grid division.

unsafe fn read() -> f64 {
    let mut division = 0.0;

    if let Some(grid) = GRID {
        grid(
            std::ptr::null_mut(),
            false,
            &mut division,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
    }

    division
}

// Synchronize the selected button and triplet state.

unsafe fn sync() {
    let division = read();

    let mut active = -1;
    let mut triplet = false;

    for (i, value) in VALUES.iter().enumerate() {
        // Straight division.

        if (division - *value).abs() < 1e-7 {
            active = i as i32;
            break;
        }

        // Triplet division.

        if (division - *value * 2.0 / 3.0).abs()
            < 1e-7
        {
            active = i as i32;
            triplet = true;
            break;
        }
    }

    if active != ACTIVE || triplet != TRIP {
        ACTIVE = active;
        TRIP = triplet;

        if BAR != 0 {
            InvalidateRect(
                BAR,
                std::ptr::null(),
                0,
            );
        }
    }
}

// Apply a grid division or toggle triplet mode.

unsafe fn choose(i: usize) {
    let mut division = read();

    if i == 10 {
        if ACTIVE < 0 {
            return;
        }

        division = VALUES[ACTIVE as usize]
            * if TRIP {
                1.0
            } else {
                2.0 / 3.0
            };
    } else if i < 10 {
        division = VALUES[i]
            * if TRIP {
                2.0 / 3.0
            } else {
                1.0
            };
    } else {
        return;
    }

    if let Some(grid) = GRID {
        grid(
            std::ptr::null_mut(),
            true,
            &mut division,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
    }

    if let Some(update) = UPDATE {
        update();
    }

    sync();
}

// ============================================================
// 9. DRAWING UTILITIES
// ============================================================

unsafe fn fill(
    dc: H,
    rect: &Rect,
    color: u32,
) {
    let brush = CreateSolidBrush(color);

    FillRect(dc, rect, brush);

    DeleteObject(brush);
}

// Calculate proportional button boundaries.

fn edge(
    i: usize,
    width: i32,
) -> i32 {
    let current = WEIGHTS[..i]
        .iter()
        .sum::<i32>();

    let total = WEIGHTS
        .iter()
        .sum::<i32>();

    width * current / total
}

// ============================================================
// 10. COMPACT MODE POPUP MENU
// ============================================================

unsafe fn popup(h: H) {
    let menu = CreatePopupMenu();

    if menu == 0 {
        return;
    }

    for i in 0..10 {
        let mut label = LABELS[i].to_vec();

        label.push(0);

        let flags = if ACTIVE == i as i32 {
            8
        } else {
            0
        };

        AppendMenuA(
            menu,
            flags,
            i + 1,
            label.as_ptr(),
        );
    }

    let mut rect = Rect::default();

    GetWindowRect(h, &mut rect);

    let id = TrackPopupMenu(
        menu,
        0x100 | 0x2,
        rect.l,
        rect.b,
        0,
        h,
        std::ptr::null(),
    );

    DestroyMenu(menu);

    if id >= 1 && id <= 10 {
        choose((id - 1) as usize);
    }
}

// ============================================================
// 11. WINDOW PROCEDURE
// ============================================================

unsafe extern "system" fn proc(
    h: H,
    message: u32,
    w: usize,
    l: isize,
) -> isize {
    match message {
        // WM_ERASEBKGND

        0x14 => 1,

        // WM_MOUSEACTIVATE

        0x21 => 3,

        // WM_LBUTTONDOWN

        0x201 => {
            let mut rect = Rect::default();

            GetClientRect(h, &mut rect);

            let x = (l as u16 as i16) as i32;

            if x >= 0 && x < rect.r {
                if COMPACT {
                    if x >= rect.r * 2 / 3 {
                        choose(10);
                    } else {
                        popup(h);
                    }
                } else {
                    for i in 0..11 {
                        let left = edge(i, rect.r);
                        let right = edge(i + 1, rect.r);

                        if x >= left && x < right {
                            choose(i);
                            break;
                        }
                    }
                }
            }

            0
        }

        // WM_PAINT

        0xF => {
            let mut paint: Paint =
                std::mem::zeroed();

            let dc = BeginPaint(
                h,
                &mut paint,
            );

            let mut rect = Rect::default();

            GetClientRect(h, &mut rect);

            let palette = PALETTE;

            // Draw the theme-aware background.

            fill(
                dc,
                &rect,
                palette.bg,
            );

            SetBkMode(dc, 1);

            SetTextColor(
                dc,
                palette.text,
            );

            let old_font = SelectObject(
                dc,
                GetStockObject(17),
            );

            let count = if COMPACT {
                2
            } else {
                11
            };

            for i in 0..count {
                let (
                    left,
                    right,
                    label,
                    selected,
                ) = if COMPACT {
                    // Compact mode:
                    // Current division + triplet toggle.

                    if i == 0 {
                        (
                            0,
                            rect.r * 2 / 3,
                            if ACTIVE >= 0 {
                                LABELS[ACTIVE as usize]
                            } else {
                                b"Grid"
                            },
                            false,
                        )
                    } else {
                        (
                            rect.r * 2 / 3,
                            rect.r,
                            b"T" as &[u8],
                            TRIP,
                        )
                    }
                } else {
                    // Full mode:
                    // All grid divisions.

                    (
                        edge(i, rect.r),
                        edge(i + 1, rect.r),
                        LABELS[i],
                        ACTIVE == i as i32
                            || (i == 10 && TRIP),
                    )
                };

                let mut button = Rect {
                    l: left + 1,
                    t: 1,
                    r: right - 1,
                    b: rect.b - 1,
                };

                // Select the current theme colors.

                let background = if selected {
                    palette.active
                } else {
                    palette.button
                };

                let foreground = if selected {
                    palette.active_text
                } else {
                    palette.text
                };

                fill(
                    dc,
                    &button,
                    background,
                );

                SetTextColor(
                    dc,
                    foreground,
                );

                DrawTextA(
                    dc,
                    label.as_ptr(),
                    label.len() as i32,
                    &mut button,
                    0x25,
                );
            }

            SelectObject(
                dc,
                old_font,
            );

            EndPaint(
                h,
                &paint,
            );

            0
        }

        // Default Win32 message handling.

        _ => DefWindowProcA(
            h,
            message,
            w,
            l,
        ),
    }
}

// ============================================================
// 12. TRANSPORT SPACE DETECTION
// ============================================================

#[derive(Default)]
struct Scan {
    parent: H,
    y: i32,
    height: i32,
    rects: Vec<Rect>,
}

// Detect occupied areas in the transport.

unsafe extern "system" fn occupied(
    h: H,
    p: isize,
) -> i32 {
    let scan = &mut *(p as *mut Scan);

    if h == BAR
        || GetParent(h) != scan.parent
        || IsWindowVisible(h) == 0
    {
        return 1;
    }

    let mut rect = Rect::default();

    if GetWindowRect(h, &mut rect) != 0 {
        MapWindowPoints(
            0,
            scan.parent,
            &mut rect,
            2,
        );

        let intersects =
            rect.t < scan.y + scan.height
            && rect.b > scan.y
            && rect.r > rect.l;

        if intersects {
            scan.rects.push(rect);
        }
    }

    1
}

// Locate the native REAPER transport window.

unsafe extern "system" fn find(
    h: H,
    _: isize,
) -> i32 {
    let mut class_buffer = [0u8; 128];
    let mut title_buffer = [0u8; 128];

    let class_length = GetClassNameA(
        h,
        class_buffer.as_mut_ptr(),
        128,
    )
    .max(0) as usize;

    let title_length = GetWindowTextA(
        h,
        title_buffer.as_mut_ptr(),
        128,
    )
    .max(0) as usize;

    let class = String::from_utf8_lossy(
        &class_buffer[..class_length],
    )
    .to_ascii_lowercase();

    let title = String::from_utf8_lossy(
        &title_buffer[..title_length],
    )
    .to_ascii_lowercase();

    if IsWindowVisible(h) != 0
        && (
            class.contains("transport")
            || title == "transport"
        )
    {
        let mut rect = Rect::default();

        GetClientRect(
            h,
            &mut rect,
        );

        if rect.r > 600
            && rect.b >= 20
            && rect.b < 150
        {
            FOUND = h;

            return 0;
        }
    }

    1
}

// ============================================================
// 13. RESPONSIVE LAYOUT ENGINE
// ============================================================

unsafe extern "C" fn tick() {
    // Synchronize theme colors.

    sync_theme();

    // Check whether the existing window is valid.

    if BAR != 0 && IsWindow(BAR) == 0 {
        BAR = 0;
        PARENT = 0;
    }

    // Locate the current transport.

    FOUND = 0;

    EnumChildWindows(
        MAIN,
        find,
        0,
    );

    // Remove QuickGrid if the transport is unavailable.

    if FOUND == 0 {
        if BAR != 0 {
            DestroyWindow(BAR);
            BAR = 0;
        }

        PARENT = 0;

        return;
    }

    // Create or recreate QuickGrid when necessary.

    if PARENT != FOUND || BAR == 0 {
        if BAR != 0 {
            DestroyWindow(BAR);
        }

        PARENT = FOUND;

        BAR = CreateWindowExA(
            4,
            NAME.as_ptr(),
            b"QuickGrid\0".as_ptr(),
            0x50000000,
            0,
            0,
            1,
            1,
            PARENT,
            0,
            INSTANCE,
            std::ptr::null_mut(),
        );

        LAST = Rect::default();
    }

    if BAR == 0 {
        return;
    }

    // Read transport dimensions.

    let mut rect = Rect::default();

    GetClientRect(
        PARENT,
        &mut rect,
    );

    // DPI-aware scaling.

    let scale = GetDpiForWindow(PARENT)
        .max(96) as i32;

    let px = |value: i32| {
        value * scale / 96
    };

    let height = px(21);
    let y = (rect.b - height) / 2;

    // Reserve space for native REAPER controls.

    let left = (rect.r * 57 / 100)
        .max(px(400));

    let right = rect.r - px(300);

    // Scan occupied transport areas.

    let mut scan = Scan {
        parent: PARENT,
        y,
        height,
        rects: Vec::new(),
    };

    EnumChildWindows(
        PARENT,
        occupied,
        &mut scan as *mut Scan as isize,
    );

    // Calculate available gaps.

    let mut gaps = vec![
        (left, right)
    ];

    for occupied_rect in scan.rects {
        let mut next = Vec::new();

        for (a, b) in gaps {
            let l = occupied_rect.l - px(4);
            let r = occupied_rect.r + px(4);

            if r <= a || l >= b {
                next.push((a, b));
            } else {
                if l > a {
                    next.push((a, l));
                }

                if r < b {
                    next.push((r, b));
                }
            }
        }

        gaps = next;
    }

    // Select the largest available gap.

    let (a, b) = gaps
        .into_iter()
        .max_by_key(|(a, b)| b - a)
        .unwrap_or((0, 0));

    let available = b - a;

    // Hide QuickGrid when space is insufficient.

    if available < px(90) || y < 0 {
        ShowWindow(BAR, 0);

        LAST = Rect::default();

        return;
    }

    // Switch between full and compact modes.

    let compact = available
        < px(WEIGHTS.iter().sum());

    let width = if compact {
        available.min(px(120))
    } else {
        available.min(px(380))
    };

    // Align QuickGrid to the right of the gap.

    let x = b - width;

    let position = Rect {
        l: x,
        t: y,
        r: width,
        b: height,
    };

    // Update layout only when necessary.

    if position != LAST
        || COMPACT != compact
    {
        COMPACT = compact;

        SetWindowPos(
            BAR,
            0,
            x,
            y,
            width,
            height,
            0x50,
        );

        LAST = position;

        InvalidateRect(
            BAR,
            std::ptr::null(),
            0,
        );
    } else {
        SetWindowPos(
            BAR,
            0,
            0,
            0,
            0,
            0,
            0x53,
        );
    }

    // Synchronize the native grid state.

    sync();
}

// ============================================================
// 14. REAPER PLUGIN ENTRY POINT
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn ReaperPluginEntry(
    instance: H,
    info: *mut Info,
) -> i32 {
    // Plugin unloading.

    if info.is_null() {
        if let Some(register) = REGISTER {
            register(
                b"-timer\0".as_ptr() as _,
                tick as *mut c_void,
            );
        }

        if BAR != 0 && IsWindow(BAR) != 0 {
            DestroyWindow(BAR);
        }

        UnregisterClassA(
            NAME.as_ptr(),
            INSTANCE,
        );

        return 0;
    }

    let i = &*info;

    // Verify REAPER plugin API compatibility.

    if i.version != 0x20e {
        return 0;
    }

    // Load the native grid API.

    let grid = (i.get)(
        b"GetSetProjectGrid\0".as_ptr() as _,
    );

    if grid.is_null() {
        return 0;
    }

    GRID = Some(
        std::mem::transmute(grid),
    );

    // Load the arrange update API.

    let update = (i.get)(
        b"UpdateArrange\0".as_ptr() as _,
    );

    if !update.is_null() {
        UPDATE = Some(
            std::mem::transmute(update),
        );
    }

    // Load the native theme color API.

    let theme = (i.get)(
        b"GetThemeColor\0".as_ptr() as _,
    );

    if !theme.is_null() {
        THEME = Some(
            std::mem::transmute(theme),
        );
    }

    // Initialize plugin state.

    MAIN = i.main;
    INSTANCE = instance;
    REGISTER = Some(i.register);

    // Register the QuickGrid window class.

    let class = Class {
        style: 0,
        proc,
        ce: 0,
        we: 0,
        instance,
        icon: 0,
        cursor: LoadCursorA(0, 32512),
        brush: 0,
        menu: std::ptr::null(),
        name: NAME.as_ptr(),
    };

    if RegisterClassA(&class) == 0 {
        return 0;
    }

    // Register the native REAPER timer.

    let result = (i.register)(
        b"timer\0".as_ptr() as _,
        tick as *mut c_void,
    );

    if result == 0 {
        UnregisterClassA(
            NAME.as_ptr(),
            instance,
        );

        return 0;
    }

    // Plugin successfully initialized.

    1
}

// ============================================================
// END OF QUICKGRID v0.3.0
// ============================================================
