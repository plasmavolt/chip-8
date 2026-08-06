use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug)]
pub struct Font {
    name: String,
    glyphs: [[u8; 5]; 16],
}

#[derive(Debug)]
pub enum FontError {
    Io(io::Error),
    Parse(String),
}

impl From<io::Error> for FontError {
    fn from(e: io::Error) -> Self {
        FontError::Io(e)
    }
}

impl Default for Font {
    fn default() -> Self {
        Self::new(Path::new("./assets/fonts/chip48font.txt")).unwrap()
    }
}

impl Font {
    pub fn new(filepath: &Path) -> Result<Self, FontError> {
        let contents = fs::read_to_string(filepath)?;
        let mut lines = contents.lines().peekable();

        let name = match lines.peek() {
            Some(line) if !line.starts_with("0x") => lines.next().unwrap().to_string(),
            _ => String::new(),
        };

        let mut glyphs: [[u8; 5]; 16] = [[0; 5]; 16];

        while let Some(line) = lines.next() {
            if line.starts_with("0x") {
                let idx =
                    u8::from_str_radix(line.trim_end_matches(':').trim_start_matches("0x"), 16)
                        .map_err(|_| FontError::Parse(format!("invalid glyph index: {line}")))?
                        as usize;

                let mut glyph: [u8; 5] = [0; 5];
                for i in 0..5 {
                    let row = lines
                        .next()
                        .ok_or(FontError::Parse("unexpected end of glyph".into()))?;
                    let bits = row
                        .strip_prefix("0b")
                        .ok_or(FontError::Parse("byte must start with 0b".into()))?;
                    glyph[i] = u8::from_str_radix(bits, 2)
                        .map_err(|_| FontError::Parse(format!("invalid binary byte: {bits}")))?;
                }

                glyphs[idx] = glyph;
            } else {
                return Err(FontError::Parse(
                    "file does not match expected format".into(),
                ));
            }
        }

        Ok(Font { name, glyphs })
    }

    pub fn glyphs(&self) -> &[[u8; 5]; 16] {
        &self.glyphs
    }
}
