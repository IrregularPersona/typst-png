use typst::Library;
use typst::LibraryExt;
use typst::World;
use typst::diag::FileError;
use typst::foundations::{Bytes, Datetime};
use typst::layout::PagedDocument;
use typst::syntax::{FileId, Source};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;

pub fn compile(code: String, fonts: Vec<Vec<u8>>) -> Result<Vec<u8>, String> {
    let world = PNGWorld::new(code, fonts);

    let document: PagedDocument = match typst::compile(&world).output {
        Ok(doc) => doc,
        Err(errors) => {
            let mut error_msg = String::new();
            for error in errors {
                error_msg.push_str(&format!("Error: {}\n", error.message));
            }
            return Err(error_msg);
        }
    };

    if document.pages.is_empty() {
        return Err("No pages to render".to_string());
    }

    let pixel_per_pt = 2.0;
    let pixmap = typst_render::render(&document.pages[0], pixel_per_pt);

    let png_data = pixmap.encode_png().map_err(|e| e.to_string())?;
    Ok(png_data)
}

pub struct PNGWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    source: Source,
}

impl PNGWorld {
    pub fn new(source_code: String, font_data: Vec<Vec<u8>>) -> Self {
        let library = Library::builder().build();

        let mut fonts = Vec::new();
        for data in font_data {
            let buffer = Bytes::new(data);
            for i in 0.. {
                match Font::new(buffer.clone(), i) {
                    Some(font) => fonts.push(font),
                    None => break,
                }
            }
        }

        let book = FontBook::from_fonts(&fonts);
        let source = Source::detached(source_code);

        Self {
            library: LazyHash::new(library),
            book: LazyHash::new(book),
            fonts,
            source,
        }
    }
}

impl World for PNGWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }
    fn main(&self) -> FileId {
        self.source.id()
    }
    fn source(&self, id: FileId) -> Result<Source, FileError> {
        if id == self.source.id() {
            Ok(self.source.clone())
        } else {
            Err(FileError::NotFound(
                id.vpath().as_rootless_path().to_path_buf(),
            ))
        }
    }
    fn file(&self, _id: FileId) -> Result<Bytes, FileError> {
        Err(FileError::NotFound(
            _id.vpath().as_rootless_path().to_path_buf(),
        ))
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }
    fn today(&self, _offset: Option<i64>) -> Option<Datetime> {
        None
    }
}
