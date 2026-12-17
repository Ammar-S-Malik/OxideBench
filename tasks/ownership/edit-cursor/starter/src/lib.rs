//! A text buffer edited through a cursor that borrows it. Each cursor
//! session that changes the text can be undone as one step.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buffer {
    lines: Vec<String>,
    undo: Vec<Vec<String>>,
}

/// Edits a buffer at a position (line, column in chars). While it exists the
/// buffer can't be used any other way. When it is dropped, if the text
/// changed, the text from before it was created becomes one undo step.
#[derive(Debug)]
pub struct Cursor<'a> {
    buf: &'a mut Buffer,
    line: usize,
    col: usize,
    before: Vec<String>,
}

fn byte_at(s: &str, col: usize) -> usize {
    s.char_indices().nth(col).map_or(s.len(), |(i, _)| i)
}

impl Buffer {
    /// Lines are split on `\n`; an empty text is one empty line.
    #[must_use]
    pub fn new(text: &str) -> Self {
        let _ = text;
        todo!()
    }

    #[must_use]
    pub fn text(&self) -> String {
        todo!()
    }

    #[must_use]
    pub fn line(&self, i: usize) -> Option<&str> {
        let _ = i;
        todo!()
    }

    #[must_use]
    pub fn line_count(&self) -> usize {
        todo!()
    }

    /// The longest line in chars; the first one wins a tie.
    #[must_use]
    pub fn longest_line(&self) -> &str {
        todo!()
    }

    /// Every line, mutably. Changes made this way are not undoable.
    pub fn lines_mut(&mut self) -> impl Iterator<Item = &mut String> {
        self.lines.iter_mut()
    }

    /// A cursor at `line` and `col`, each clamped to the buffer.
    pub fn cursor(&mut self, line: usize, col: usize) -> Cursor<'_> {
        let _ = (line, col);
        todo!()
    }

    /// Undoes the latest cursor session that changed the text. Returns
    /// whether there was one.
    pub fn undo(&mut self) -> bool {
        todo!()
    }
}

impl Cursor<'_> {
    #[must_use]
    pub fn position(&self) -> (usize, usize) {
        todo!()
    }

    #[must_use]
    pub fn current_line(&self) -> &str {
        todo!()
    }

    /// The run of alphanumeric chars (and `_`) ending at the cursor, as a
    /// slice of the current line.
    #[must_use]
    pub fn word_before(&self) -> &str {
        todo!()
    }

    /// Inserts text at the cursor and moves the cursor to its end. `\n`
    /// splits the line.
    pub fn insert(&mut self, text: &str) -> &mut Self {
        let _ = text;
        todo!()
    }

    /// Deletes the char before the cursor; at the start of a line, joins it
    /// to the previous line. Does nothing at the very start.
    pub fn backspace(&mut self) -> &mut Self {
        todo!()
    }

    /// Moves one char left, wrapping to the end of the previous line.
    pub fn left(&mut self) -> &mut Self {
        todo!()
    }

    /// Moves one char right, wrapping to the start of the next line.
    pub fn right(&mut self) -> &mut Self {
        todo!()
    }
}
