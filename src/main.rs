fn main() {
    let Some(text) = std::env::args().nth(1) else {
        let name_path = std::env::current_exe();
        let name = name_path.as_ref().map(|path| path.file_name().unwrap_or_default()).unwrap_or(std::ffi::OsStr::new("qgen")).to_string_lossy();

        println!("no input to generate qr code was found");
        println!("run with `{name} {{text}}`");

        return;
    };

    let qrcode = fast_qr::QRBuilder::new(text.as_str()).build().unwrap();

    clearscreen::clear().unwrap();

    let qr_size = qrcode.size as u16;
    let Some((terminal_size::Width(w), terminal_size::Height(h))) = terminal_size::terminal_size() else {
        println!("could not get terminal size");
        return;
    };

    let h = h.checked_sub(2).unwrap();

    let qr_h = (qr_size / 2) + 2;
    let qr_w = qr_size + 1;

    if qr_w > w || qr_h > h {
        println!("terminal size ({w}x{h}) is not big enough to display qr code ({qr_w}x{qr_h})");
        return;
    }

    let vert_padding = (h - qr_h) / 2;
    let horz_padding = (w - qr_w) / 2;

    let name_path = std::env::current_exe();
    let name = name_path.as_ref().map(|path| path.file_name().unwrap_or_default()).unwrap_or(std::ffi::OsStr::new("qgen")).to_string_lossy();

    let mut text_preview = format!("{name} \"{text}\"");

    if text_preview.len() > w as usize {
        const ELIPSES: &str = "...\"";
        text_preview.truncate(w.checked_sub(ELIPSES.len() as u16).unwrap_or_default() as _);
        text_preview.push_str(ELIPSES)
    }
    println!("{text_preview}");

    for _ in 0..(vert_padding + (h % 2)) {
        println!();
    }

    let qr_str = qrcode.to_str();

    for line in qr_str.lines() {
        println!("{}{line}", str::repeat(" ", horz_padding as _));
    }

    for _ in 0..vert_padding {
        println!();
    }
}
