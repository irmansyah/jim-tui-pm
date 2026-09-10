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

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct TextInput {
    pub value: String,
    /// Cursor position, as a **char index** (0..=value.chars().count()).
    pub cursor: usize,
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
    pub fn insert(&mut self, c: char) {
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
}
