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

    if qr_size > w || qr_size > h {
        println!("terminal size ({w}x{h}) is not big enough to display qr code ({qr_size}x{qr_size})");
        return;
    }

    let vert_padding = (h - ((qr_size + 3) / 2)) / 2;
    let horz_padding = (w - qr_size) / 2;

    let name_path = std::env::current_exe();
    let name = name_path.as_ref().map(|path| path.file_name().unwrap_or_default()).unwrap_or(std::ffi::OsStr::new("qgen")).to_string_lossy();
    println!("{name} \"{text}\"");

    for _ in 0..(vert_padding + (vert_padding % 2)) {
        println!();
    }

    let qr_str = qrcode.to_str();

    for line in qr_str.lines() {
        print!("{}{line}{}\r", str::repeat(" ", horz_padding as _), str::repeat(" ", horz_padding as _));
    }

    for _ in 0..vert_padding {
        println!();
    }
}
