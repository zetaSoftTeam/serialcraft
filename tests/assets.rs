//! SerialCraft's icon on each system, checked in its form: serialcraft.ico for Windows (build.rs puts it in serialcraft.exe),
//! the PNGs and the .desktop file for Linux (build.sh --install), serialcraft.icns for macOS (SerialCraft.app), the
//! margin a macOS icon keeps around its tile, and what macOS draws from it at each size. Each check is shown to fail on a file spoilt on purpose.

use std::collections::BTreeMap;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn asset(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(name)).unwrap_or_else(|error| panic!("assets/{name}: {error}"))
}

/// A text file of `packaging/`.
fn packaging(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging").join(name);
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("packaging/{name}: {error}"))
}

/// The width and height a PNG says it has.
fn png_size(png: &[u8]) -> Result<(u32, u32), String> {
    if !png.starts_with(PNG) || png.len() < 24 || &png[12..16] != b"IHDR" {
        return Err("not a PNG".into());
    }
    let number = |at: usize| u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]);
    Ok((number(16), number(20)))
}

/// The images of an .ico file, each a PNG of the size it is given with.
fn ico_images(ico: &[u8]) -> Result<Vec<(u32, Vec<u8>)>, String> {
    let word = |at: usize| u16::from_le_bytes([ico[at], ico[at + 1]]);
    if ico.len() < 6 || word(0) != 0 || word(2) != 1 {
        return Err("not an icon".into());
    }
    let mut images = Vec::new();
    for index in 0..usize::from(word(4)) {
        let entry = 6 + 16 * index;
        let size = u32::from_le_bytes(ico[entry + 8..entry + 12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(ico[entry + 12..entry + 16].try_into().unwrap()) as usize;
        let image = ico.get(offset..offset + size).ok_or("an image past the end")?;
        let (width, height) = png_size(image)?;
        let stated = if ico[entry] == 0 { 256 } else { u32::from(ico[entry]) };
        if (width, height) != (stated, stated) {
            return Err(format!("image {index}: {width}x{height}, stated {stated}"));
        }
        images.push((stated, image.to_vec()));
    }
    Ok(images)
}

/// The images of an .icns file, by their type.
fn icns_images(icns: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let length = |at: usize| u32::from_be_bytes(icns[at..at + 4].try_into().unwrap()) as usize;
    if icns.len() < 8 || &icns[..4] != b"icns" || length(4) != icns.len() {
        return Err("not an icns, or its length is wrong".into());
    }
    let mut images = BTreeMap::new();
    let mut at = 8;
    while at < icns.len() {
        let kind = String::from_utf8_lossy(&icns[at..at + 4]).into_owned();
        let size = length(at + 4);
        let data = icns.get(at + 8..at + size).ok_or_else(|| format!("{kind}: past the end"))?;
        images.insert(kind, data.to_vec());
        at += size;
    }
    Ok(images)
}

/// The entries of an .icns file, by their type, each the size of its PNG.
fn icns_entries(icns: &[u8]) -> Result<BTreeMap<String, u32>, String> {
    icns_images(icns)?.into_iter().map(|(kind, png)| Ok((kind, png_size(&png)?.0))).collect()
}

/// An .icns file holding these PNG images, by their type.
#[cfg(target_os = "macos")]
fn icns_of(images: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let entries: Vec<u8> = images.iter().flat_map(|(kind, png)| [kind.as_bytes(), &(8 + png.len() as u32).to_be_bytes(), png].concat()).collect();
    [b"icns".as_slice(), &(8 + entries.len() as u32).to_be_bytes(), &entries].concat()
}

/// The images Apple's iconutil takes out of an .icns file, by their name (`icon_48x48.png`), each the
/// width of its PNG. iconutil gives each image the size its type has for Apple.
#[cfg(target_os = "macos")]
fn iconutil_widths(icns: &[u8], name: &str) -> BTreeMap<String, u32> {
    let folder = std::env::temp_dir().join("serialcraft-tests").join("iconutil");
    std::fs::create_dir_all(&folder).expect("a folder for iconutil");
    let (file, iconset) = (folder.join(format!("{name}.icns")), folder.join(format!("{name}.iconset")));
    std::fs::write(&file, icns).expect("the .icns written");
    if iconset.exists() {
        std::fs::remove_dir_all(&iconset).expect("the images of the run before removed");
    }
    let status = std::process::Command::new("iconutil").arg("-c").arg("iconset").arg(&file).arg("-o").arg(&iconset).status().expect("iconutil runs");
    assert!(status.success(), "iconutil reads {name}.icns");
    let images = std::fs::read_dir(&iconset).expect("iconutil's images").map(|entry| {
        let path = entry.expect("an image").path();
        (path.file_name().unwrap().to_string_lossy().into_owned(), png_size(&std::fs::read(&path).expect("an image read")).expect("a PNG").0)
    });
    images.collect()
}

/// Draws an application's icon as the system gives it, on a screen that is not retina, into
/// `<folder>/<side>.png` for each side: the arguments are the application, the folder and the sides.
#[cfg(target_os = "macos")]
const DRAW_ICON: &str = r"
ObjC.import('AppKit');
function run(args) {
    const icon = $.NSWorkspace.sharedWorkspace.iconForFile(args[0]);
    for (const side of args.slice(2).map(Number)) {
        const image = $.NSBitmapImageRep.alloc.initWithBitmapDataPlanesPixelsWidePixelsHighBitsPerSampleSamplesPerPixelHasAlphaIsPlanarColorSpaceNameBytesPerRowBitsPerPixel(null, side, side, 8, 4, true, false, $.NSDeviceRGBColorSpace, 0, 0);
        $.NSGraphicsContext.setCurrentContext($.NSGraphicsContext.graphicsContextWithBitmapImageRep(image));
        icon.drawInRect($.NSMakeRect(0, 0, side, side));
        image.representationUsingTypeProperties($.NSBitmapImageFileTypePNG, $({})).writeToFileAtomically(args[1] + '/' + side + '.png', true);
    }
}";

/// The icons macOS draws, a side each, for an application that carries this .icns. The application is a
/// new one at each run: the system keeps the icons it has already drawn.
#[cfg(target_os = "macos")]
fn drawn_by_macos(icns: &[u8], sides: &[u32]) -> Vec<eframe::egui::IconData> {
    let name = format!("icon-{}", std::process::id());
    let folder = std::env::temp_dir().join("serialcraft-tests").join(&name);
    let contents = folder.join("Icon.app").join("Contents");
    for part in ["MacOS", "Resources"] {
        std::fs::create_dir_all(contents.join(part)).expect("an application");
    }
    let keys = [("CFBundleExecutable", "icon"), ("CFBundleIconFile", "icon"), ("CFBundleIdentifier", &name), ("CFBundlePackageType", "APPL")];
    let keys: String = keys.iter().map(|(key, value)| format!("<key>{key}</key><string>{value}</string>")).collect();
    std::fs::write(contents.join("Info.plist"), format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict>{keys}</dict></plist>"))
        .expect("its Info.plist");
    std::fs::copy("/usr/bin/true", contents.join("MacOS").join("icon")).expect("its executable");
    std::fs::write(contents.join("Resources").join("icon.icns"), icns).expect("its icon");
    let mut script = std::process::Command::new("osascript");
    script.args(["-l", "JavaScript", "-e", DRAW_ICON]).arg(folder.join("Icon.app")).arg(&folder).args(sides.iter().map(u32::to_string));
    assert!(script.status().expect("osascript runs").success(), "macOS draws the icon");
    let read = |side: &u32| std::fs::read(folder.join(format!("{side}.png"))).expect("an icon drawn");
    let icons = sides.iter().map(|side| eframe::icon_data::from_png_bytes(&read(side)).expect("a PNG")).collect();
    std::fs::remove_dir_all(&folder).expect("the application removed");
    icons
}

/// What is wrong in a drawing of SerialCraft's logo. Its gradient goes from orange to violet and its signal is
/// white: nowhere is there more green than red, but for a few levels of rounding. Its tile reaches its
/// margin: an eighth of the side in, on the middle row, is the gradient, not a grey plate under a
/// smaller logo.
#[cfg(target_os = "macos")]
fn logo_fault(icon: &eframe::egui::IconData) -> Option<String> {
    let noise = icon.rgba.chunks(4).filter(|pixel| pixel[3] > 128 && pixel[1] > pixel[0].saturating_add(16)).count();
    if noise > 0 {
        return Some(format!("{noise} pixels of noise"));
    }
    let at = ((icon.height / 2 * icon.width + icon.width / 8) * 4) as usize;
    let edge = &icon.rgba[at..at + 4];
    let spread = edge[..3].iter().max().unwrap() - edge[..3].iter().min().unwrap();
    (edge[3] < 128 || spread < 60).then(|| format!("no gradient at the tile's edge: {edge:?}"))
}

/// The width of an icon's tile across its middle row (the pixels more opaque than not, so not a soft
/// shadow), and the icon's own width.
fn tile_width(png: &[u8]) -> Result<(u32, u32), String> {
    let icon = eframe::icon_data::from_png_bytes(png).map_err(|error| error.to_string())?;
    let row = (icon.height / 2 * icon.width * 4) as usize;
    let opaque: Vec<u32> = (0..icon.width).filter(|x| icon.rgba[row + *x as usize * 4 + 3] > 128).collect();
    match (opaque.first(), opaque.last()) {
        (Some(first), Some(last)) => Ok((last - first + 1, icon.width)),
        _ => Err("no tile on the middle row".into()),
    }
}

/// The width of a tile on Apple's grid, 824 pixels in a square of 1024, as Calendar's or Calculator's.
fn apple_tile(side: u32) -> u32 {
    (side * 824 + 512) / 1024
}

/// The keys of a .desktop file's [Desktop Entry], once each.
fn desktop_keys(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("[Desktop Entry]") {
        return Err("no [Desktop Entry] first".into());
    }
    let mut keys = BTreeMap::new();
    for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let (key, value) = line.split_once('=').ok_or_else(|| format!("not a key: {line}"))?;
        if keys.insert(key.to_owned(), value.to_owned()).is_some() {
            return Err(format!("{key} twice"));
        }
    }
    for key in ["Type", "Name", "Exec", "Icon", "StartupWMClass", "Categories"] {
        if !keys.contains_key(key) {
            return Err(format!("no {key}"));
        }
    }
    Ok(keys)
}

#[test]
fn the_windows_icon_holds_every_size() {
    let images = ico_images(&asset("serialcraft.ico")).expect("serialcraft.ico reads");
    assert_eq!(images.iter().map(|(size, _)| *size).collect::<Vec<_>>(), SIZES);
    let mut spoilt = asset("serialcraft.ico");
    spoilt[6] = 20;
    assert!(ico_images(&spoilt).is_err(), "a size that is not the image's is seen");
}

#[test]
fn the_linux_icons_are_pngs_of_their_size() {
    for size in SIZES {
        assert_eq!(png_size(&asset(&format!("linux/serialcraft-{size}.png"))), Ok((size, size)), "serialcraft-{size}.png");
    }
    // The same logo as under Windows: one system's icons drawn again without the other's is seen.
    for (size, image) in ico_images(&asset("serialcraft.ico")).expect("serialcraft.ico reads") {
        assert!(asset(&format!("linux/serialcraft-{size}.png")) == image, "serialcraft-{size}.png is not the image of serialcraft.ico");
    }
    assert!(png_size(b"GIF89a, not a PNG at all").is_err());
}

#[test]
fn the_macos_icon_holds_the_sizes_of_its_types() {
    let entries = icns_entries(&asset("serialcraft.icns")).expect("serialcraft.icns reads");
    let expected = [("ic07", 128), ("ic08", 256), ("ic09", 512), ("ic10", 1024), ("ic12", 64), ("ic13", 256), ("ic14", 512)];
    assert_eq!(entries, expected.iter().map(|(kind, size)| ((*kind).to_owned(), *size)).collect());
    let mut spoilt = asset("serialcraft.icns");
    spoilt.truncate(spoilt.len() - 10);
    assert!(icns_entries(&spoilt).is_err(), "a file cut short is seen");
}

#[test]
#[cfg(target_os = "macos")]
fn apple_s_iconutil_finds_each_image_of_the_macos_icon_at_its_size() {
    let names = [
        ("ic12", "icon_32x32@2x.png"),
        ("ic07", "icon_128x128.png"),
        ("ic08", "icon_256x256.png"),
        ("ic13", "icon_128x128@2x.png"),
        ("ic09", "icon_512x512.png"),
        ("ic14", "icon_256x256@2x.png"),
        ("ic10", "icon_512x512@2x.png"),
    ];
    let ours = icns_entries(&asset("serialcraft.icns")).expect("serialcraft.icns reads");
    let apple = iconutil_widths(&asset("serialcraft.icns"), "serialcraft");
    assert_eq!(apple.len(), names.len(), "{apple:?}");
    for (kind, name) in names {
        assert_eq!(apple.get(name), ours.get(kind), "{kind}, which iconutil names {name}");
    }
    // A 64-pixel image in icp6 comes out at 48: an image at the wrong size is seen.
    let mut images = icns_images(&asset("serialcraft.icns")).expect("serialcraft.icns reads");
    let bigger = images["ic12"].clone();
    images.insert("icp6".into(), bigger);
    assert_eq!(iconutil_widths(&icns_of(&images), "spoilt").get("icon_48x48.png"), Some(&48), "brought down to 48");
    assert_eq!(icns_entries(&icns_of(&images)).expect("the spoilt icns reads").get("icp6"), Some(&64));
}

#[test]
#[cfg(target_os = "macos")]
fn macos_draws_the_whole_logo_at_every_size() {
    let sides = [16, 20, 24, 32, 48, 64, 128];
    let mut icons = drawn_by_macos(&asset("serialcraft.icns"), &sides);
    let faults: Vec<_> = sides.iter().zip(&icons).filter_map(|(side, icon)| logo_fault(icon).map(|fault| (side, fault))).collect();
    assert!(faults.is_empty(), "{faults:?}");
    // A grey edge, then a green pixel: each is seen.
    let at = (16 * 32 + 4) * 4;
    icons[3].rgba[at..at + 4].copy_from_slice(&[210, 210, 210, 255]);
    assert!(logo_fault(&icons[3]).is_some_and(|fault| fault.starts_with("no gradient")));
    icons[3].rgba[at..at + 4].copy_from_slice(&[40, 200, 40, 255]);
    assert_eq!(logo_fault(&icons[3]).as_deref(), Some("1 pixels of noise"));
}

#[test]
fn the_macos_icon_leaves_apple_s_margin_around_its_tile() {
    for (kind, png) in icns_images(&asset("serialcraft.icns")).expect("serialcraft.icns reads") {
        let (tile, side) = tile_width(&png).unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert!(tile.abs_diff(apple_tile(side)) <= 1, "{kind}: a tile of {tile} pixels in {side}, {} on Apple's grid", apple_tile(side));
    }
    // The window's icon under macOS, which the Dock shows while SerialCraft runs.
    let (tile, side) = tile_width(&asset("serialcraft-macos-512.png")).expect("serialcraft-macos-512.png reads");
    assert_eq!((tile.abs_diff(apple_tile(side)) <= 1, side), (true, 512), "a tile of {tile} pixels in {side}");
    // The icon of Windows and Linux keeps its whole tile, which is refused here.
    let (tile, side) = tile_width(&asset("linux/serialcraft-256.png")).expect("linux/serialcraft-256.png reads");
    assert_eq!((tile, side), (240, 256), "the icon of Windows and Linux fills its square");
    assert!(tile.abs_diff(apple_tile(side)) > 1, "a tile without Apple's margin is seen");
}

#[test]
fn the_desktop_file_names_the_icon_and_the_window() {
    let keys = desktop_keys(&packaging("linux/serialcraft.desktop")).expect("serialcraft.desktop reads");
    assert_eq!((keys["Type"].as_str(), keys["Name"].as_str(), keys["Icon"].as_str()), ("Application", "SerialCraft", "serialcraft"));
    // The window's app id (ui::APP_ID): the desktop finds its icon by it.
    assert_eq!(keys["StartupWMClass"], serialcraft::ui::APP_ID);
    assert!(keys["Categories"].ends_with(';'));
    assert!(
        desktop_keys("[Desktop Entry]\nType=Application\nName=SerialCraft\nExec=serialcraft\nStartupWMClass=serialcraft\nCategories=Development;\n").is_err(),
        "no Icon is seen"
    );
}

/// The value of a key of an Info.plist, when it is a text.
fn plist_text<'a>(plist: &'a str, key: &str) -> Option<&'a str> {
    let after = plist.split_once(&format!("<key>{key}</key><string>"))?.1;
    after.split_once("</string>").map(|(value, _)| value)
}

#[test]
fn the_macos_application_names_its_program_and_its_icon() {
    let plist = packaging("macos/Info.plist.in");
    // build.sh puts the program and the icon under these names.
    assert_eq!(plist_text(&plist, "CFBundleExecutable"), Some(serialcraft::ui::APP_ID));
    let icon = plist_text(&plist, "CFBundleIconFile").expect("an icon");
    assert!(!asset(&format!("{icon}.icns")).is_empty());
    assert_eq!(plist_text(&plist, "CFBundleDisplayName"), Some(serialcraft::ui::TITLE));
    // build.sh writes the version of Cargo.toml in the place of this mark.
    assert_eq!(plist_text(&plist, "CFBundleShortVersionString"), Some("@VERSION@"));
    assert_eq!(plist_text(&plist, "CFBundleVersion"), Some("@VERSION@"));
    assert_eq!(plist_text(&plist, "CFBundleIconName"), None, "a key that is not there is seen");
}
