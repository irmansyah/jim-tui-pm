// crates/tui/src/text_input.rs
//! A small reusable text-input buffer with a movable cursor.
//!
//! Every text-entry step in the TUI (project name/description, task
//! title/description, time-limit digits) used to be a bare `String` that
//! only supported push-at-end / pop-from-end. That meant Left/Right could
//! never move a cursor — there was nowhere to move it *to*. This type
//! fixes that: it tracks a cursor position (in **char** units, not byte
//! units — Rust `String`s are UTF-8, so byte-indexing would panic on any
//! multi-byte input like "café" or an emoji) and supports inserting,
//! deleting, and moving in either direction.

use unicode_width::UnicodeWidthChar;

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct TextInput {
    pub value: String,
    /// Cursor position, as a **char index** (0..=value.chars().count()).
    pub cursor: usize,
}

/// The input hard-wrapped to a fixed column width, plus where the cursor
/// lands inside the wrapped rows. Used so the UI can render the text and
/// then place the *real* terminal cursor (a thin bar) at the right cell.
pub struct WrappedInput {
    pub rows: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
}

impl TextInput {
    /// Builds a TextInput pre-filled with `s`, cursor placed at the end —
    /// used when opening the edit wizard pre-filled with existing values.
    pub fn from_string(s: impl Into<String>) -> Self {
        let value = s.into();
        let cursor = value.chars().count();
        Self { value, cursor }
    }

    /// Inserts `c` at the cursor and advances the cursor past it.
    /// Control characters (BEL, ESC, etc.) are ignored so they can never
    /// end up in the buffer and later be written to the terminal.
    pub fn insert(&mut self, c: char) {
        if c.is_control() {
            return;
        }
        let byte_idx = self.byte_index(self.cursor);
        self.value.insert(byte_idx, c);
        self.cursor += 1;
    }

    /// Removes the character immediately before the cursor (classic
    /// Backspace behavior). No-op at the start of the field.
    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let remove_idx = self.cursor - 1;
        let byte_idx = self.byte_index(remove_idx);
        self.value.remove(byte_idx);
        self.cursor -= 1;
    }

    /// Removes the character at the cursor (Delete key). No-op at the end
    /// of the field. Cursor position doesn't change — the next character
    /// slides into place under it.
    pub fn delete_forward(&mut self) {
        let len = self.value.chars().count();
        if self.cursor >= len {
            return;
        }
        let byte_idx = self.byte_index(self.cursor);
        self.value.remove(byte_idx);
    }

    pub fn move_left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        let len = self.value.chars().count();
        if self.cursor < len {
            self.cursor += 1;
        }
    }

    pub fn move_home(&mut self) {
        self.cursor = 0;
    }

    pub fn move_end(&mut self) {
        self.cursor = self.value.chars().count();
    }

    pub fn clear(&mut self) {
        self.value.clear();
        self.cursor = 0;
    }

    /// Terminal columns occupied by the text before the cursor. For
    /// single-line fields (search box, time limit) this is the cursor's
    /// x offset from the start of the text.
    pub fn cursor_display_col(&self) -> usize {
        self.value
            .chars()
            .take(self.cursor)
            .map(|c| c.width().unwrap_or(0))
            .sum()
    }

    /// Hard-wraps the value to `width` columns (breaking at the column
    /// limit, not at word boundaries) and reports the cursor's
    /// (row, col) within the wrapped rows. Always returns at least one
    /// row. Because the wrapping is done here rather than by ratatui's
    /// `Wrap`, the cursor position is exact.
    pub fn wrap(&self, width: usize) -> WrappedInput {
        let width = width.max(1);
        let mut rows = vec![String::new()];
        let mut col = 0usize;
        let mut cursor_pos = (0usize, 0usize);
        let mut cursor_set = false;

        for (i, c) in self.value.chars().enumerate() {
            let w = c.width().unwrap_or(0);
            if col > 0 && col + w > width {
                rows.push(String::new());
                col = 0;
            }
            if i == self.cursor {
                cursor_pos = (rows.len() - 1, col);
                cursor_set = true;
            }
            rows.last_mut().unwrap().push(c);
            col += w;
        }

        if !cursor_set {
            // Cursor sits after the last character.
            if col >= width {
                rows.push(String::new());
                col = 0;
            }
            cursor_pos = (rows.len() - 1, col);
        }

        WrappedInput {
            rows,
            cursor_row: cursor_pos.0,
            cursor_col: cursor_pos.1,
        }
    }

    /// Char index -> byte index, for use with `String`'s byte-offset
    /// APIs (`insert`, `remove`). Clamped to `value.len()` so an
    /// out-of-range char index (shouldn't normally happen, since we
    /// clamp cursor movement elsewhere) can't panic here.
    fn byte_index(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.value.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_at_cursor_ascii() {
        let mut ti = TextInput::default();
        ti.insert('a');
        ti.insert('b');
        ti.insert('c');
        assert_eq!(ti.value, "abc");
        assert_eq!(ti.cursor, 3);

        ti.move_left();
        ti.insert('X');
        assert_eq!(ti.value, "abXc");
        assert_eq!(ti.cursor, 3);
    }

    #[test]
    fn backspace_and_delete_forward() {
        let mut ti = TextInput::from_string("hello");
        ti.move_home();
        ti.move_right();
        ti.move_right(); // cursor now between 'e' and 'l' (index 2)

        ti.backspace();
        assert_eq!(ti.value, "hllo");
        assert_eq!(ti.cursor, 1);

        ti.delete_forward();
        assert_eq!(ti.value, "hlo");
        assert_eq!(ti.cursor, 1);
    }

    #[test]
    fn move_left_right_clamped() {
        let mut ti = TextInput::from_string("hi");
        assert_eq!(ti.cursor, 2);

        ti.move_right(); // already at end, stays put
        assert_eq!(ti.cursor, 2);

        ti.move_left();
        ti.move_left();
        assert_eq!(ti.cursor, 0);

        ti.move_left(); // already at start, stays put
        assert_eq!(ti.cursor, 0);
    }

    #[test]
    fn home_and_end() {
        let mut ti = TextInput::from_string("abc");
        ti.move_home();
        assert_eq!(ti.cursor, 0);
        ti.move_end();
        assert_eq!(ti.cursor, 3);
    }

    #[test]
    fn unicode_multibyte_safe() {
        // café — 'é' is 2 bytes in UTF-8, so byte-indexing would panic here
        // if we didn't index by char position.
        let mut ti = TextInput::from_string("café");
        assert_eq!(ti.value.chars().count(), 4);
        assert_eq!(ti.cursor, 4);

        ti.backspace(); // remove é
        assert_eq!(ti.value, "caf");

        ti.move_home();
        ti.insert('🎉'); // 4-byte emoji at the front
        assert_eq!(ti.value, "🎉caf");
        assert_eq!(ti.cursor, 1);

        ti.move_end();
        ti.insert('!');
        assert_eq!(ti.value, "🎉caf!");
    }

    #[test]
    fn control_chars_are_ignored() {
        let mut ti = TextInput::default();
        ti.insert('\u{7}'); // BEL
        ti.insert('\u{1b}'); // ESC
        ti.insert('a');
        assert_eq!(ti.value, "a");
        assert_eq!(ti.cursor, 1);
    }

    #[test]
    fn wrap_places_cursor() {
        let ti = TextInput::from_string("abcdef");
        let w = ti.wrap(4);
        assert_eq!(w.rows, vec!["abcd".to_string(), "ef".to_string()]);
        assert_eq!((w.cursor_row, w.cursor_col), (1, 2));

        let mut ti = TextInput::from_string("abcd");
        // cursor at end of an exactly-full row moves to the next row
        let w = ti.wrap(4);
        assert_eq!((w.cursor_row, w.cursor_col), (1, 0));

        ti.move_home();
        let w = ti.wrap(4);
        assert_eq!((w.cursor_row, w.cursor_col), (0, 0));
    }

    #[test]
    fn cursor_display_col_counts_width() {
        let mut ti = TextInput::from_string("ab");
        assert_eq!(ti.cursor_display_col(), 2);
        ti.move_left();
        assert_eq!(ti.cursor_display_col(), 1);
    }
}
