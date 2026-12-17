use arboard::Clipboard;

pub enum Clip {
    Text(String),
    Image { png: Vec<u8>, width: u32, height: u32 },
}

pub fn copy_text(text: &str) -> Result<(), String> {
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_text(text.to_string()).map_err(|e| e.to_string())
}

pub fn copy_image(png: &[u8]) -> Result<(), String> {
    let decoded = image::load_from_memory(png).map_err(|e| e.to_string())?;
    let rgba = decoded.to_rgba8();
    let (width, height) = rgba.dimensions();
    let data = arboard::ImageData {
        width: width as usize,
        height: height as usize,
        bytes: std::borrow::Cow::Owned(rgba.into_raw()),
    };
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_image(data).map_err(|e| e.to_string())
}

pub fn read() -> Result<Clip, String> {
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;

    if let Ok(text) = clipboard.get_text() {
        if !text.trim().is_empty() {
            return Ok(Clip::Text(text));
        }
    }

    if let Ok(image) = clipboard.get_image() {
        let width = image.width as u32;
        let height = image.height as u32;
        let buffer = image::RgbaImage::from_raw(width, height, image.bytes.into_owned())
            .ok_or_else(|| "imagem inválida na área de transferência".to_string())?;
        let mut png = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut png);
        buffer
            .write_to(&mut cursor, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        return Ok(Clip::Image {
            png,
            width,
            height,
        });
    }

    Err("nada de texto ou imagem na área de transferência".to_string())
}

pub fn encode_png(bytes: &[u8]) -> Result<(Vec<u8>, u32, u32), String> {
    let decoded = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let rgba = decoded.to_rgba8();
    let (width, height) = rgba.dimensions();
    let mut png = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut png);
    rgba.write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok((png, width, height))
}
