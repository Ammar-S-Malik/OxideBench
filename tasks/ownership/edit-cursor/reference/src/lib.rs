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
        Self {
            lines: text.split('\n').map(str::to_string).collect(),
            undo: Vec::new(),
        }
    }

    #[must_use]
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    #[must_use]
    pub fn line(&self, i: usize) -> Option<&str> {
        self.lines.get(i).map(String::as_str)
    }

    #[must_use]
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// The longest line in chars; the first one wins a tie.
    #[must_use]
    pub fn longest_line(&self) -> &str {
        let mut best = self.lines[0].as_str();
        for l in &self.lines[1..] {
            if l.chars().count() > best.chars().count() {
                best = l;
            }
        }
        best
    }

    /// Every line, mutably. Changes made this way are not undoable.
    pub fn lines_mut(&mut self) -> impl Iterator<Item = &mut String> {
        self.lines.iter_mut()
    }

    /// A cursor at `line` and `col`, each clamped to the buffer.
    pub fn cursor(&mut self, line: usize, col: usize) -> Cursor<'_> {
        let line = line.min(self.lines.len() - 1);
        let col = col.min(self.lines[line].chars().count());
        let before = self.lines.clone();
        Cursor {
            buf: self,
            line,
            col,
            before,
        }
    }

    /// Undoes the latest cursor session that changed the text. Returns
    /// whether there was one.
    pub fn undo(&mut self) -> bool {
        let Some(lines) = self.undo.pop() else {
            return false;
        };
        self.lines = lines;
        true
    }
}

impl Cursor<'_> {
    #[must_use]
    pub fn position(&self) -> (usize, usize) {
        (self.line, self.col)
    }

    #[must_use]
    pub fn current_line(&self) -> &str {
        &self.buf.lines[self.line]
    }

    /// The run of alphanumeric chars (and `_`) ending at the cursor, as a
    /// slice of the current line.
    #[must_use]
    pub fn word_before(&self) -> &str {
        let line = self.current_line();
        let end = byte_at(line, self.col);
        let start = line[..end]
            .char_indices()
            .rev()
            .take_while(|(_, c)| c.is_alphanumeric() || *c == '_')
            .last()
            .map_or(end, |(i, _)| i);
        &line[start..end]
    }

    /// Inserts text at the cursor and moves the cursor to its end. `\n`
    /// splits the line.
    pub fn insert(&mut self, text: &str) -> &mut Self {
        let line = &mut self.buf.lines[self.line];
        let at = byte_at(line, self.col);
        let tail = line.split_off(at);
        let mut parts = text.split('\n');
        let first = parts.next().unwrap_or_default();
        line.push_str(first);
        self.col += first.chars().count();
        for part in parts {
            self.line += 1;
            self.buf.lines.insert(self.line, part.to_string());
            self.col = part.chars().count();
        }
        self.buf.lines[self.line].push_str(&tail);
        self
    }

    /// Deletes the char before the cursor; at the start of a line, joins it
    /// to the previous line. Does nothing at the very start.
    pub fn backspace(&mut self) -> &mut Self {
        if self.col > 0 {
            let line = &mut self.buf.lines[self.line];
            let at = byte_at(line, self.col - 1);
            line.remove(at);
            self.col -= 1;
        } else if self.line > 0 {
            let removed = self.buf.lines.remove(self.line);
            self.line -= 1;
            let prev = &mut self.buf.lines[self.line];
            self.col = prev.chars().count();
            prev.push_str(&removed);
        }
        self
    }

    /// Moves one char left, wrapping to the end of the previous line.
    pub fn left(&mut self) -> &mut Self {
        if self.col > 0 {
            self.col -= 1;
        } else if self.line > 0 {
            self.line -= 1;
            self.col = self.buf.lines[self.line].chars().count();
        }
        self
    }

    /// Moves one char right, wrapping to the start of the next line.
    pub fn right(&mut self) -> &mut Self {
        if self.col < self.current_line().chars().count() {
            self.col += 1;
        } else if self.line + 1 < self.buf.lines.len() {
            self.line += 1;
            self.col = 0;
        }
        self
    }
}

impl Drop for Cursor<'_> {
    fn drop(&mut self) {
        if self.buf.lines != self.before {
            self.buf.undo.push(std::mem::take(&mut self.before));
        }
    }
}
