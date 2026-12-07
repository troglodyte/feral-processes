//! The digits typed on a quantity prompt, shared by the four of them (erase,
//! trade, compile, work order). They stay separate screens because their
//! parents, arrow keys and filters differ; what they have in common is this.

use crate::GameKey;

/// How many digits a quantity prompt takes: the four-digit ceiling every one
/// of them has always had.
const MAX_DIGITS: usize = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuantityInput {
    digits: String,
}

impl QuantityInput {
    /// What was typed, for the page to draw.
    pub fn text(&self) -> &str {
        &self.digits
    }

    /// The quantity on offer: an empty buffer is **1**, not 0, because every
    /// prompt opens on one and an arrow that stepped a parsed zero would
    /// print the number already on screen.
    pub fn value(&self) -> u32 {
        if self.digits.is_empty() {
            1
        } else {
            self.digits.parse().unwrap_or(0)
        }
    }

    /// Replaces the buffer with `n`, for the prompts whose arrows step it.
    pub fn set(&mut self, n: u32) {
        self.digits = n.to_string();
    }

    /// Takes Backspace and a digit, up to the ceiling. `true` when the key
    /// was one of those, so the caller's own table never sees it.
    pub fn edit(&mut self, key: GameKey) -> bool {
        match key {
            GameKey::Backspace => {
                self.digits.pop();
                true
            }
            GameKey::Char(c) if c.is_ascii_digit() => {
                if self.digits.len() < MAX_DIGITS {
                    self.digits.push(c);
                }
                true
            }
            _ => false,
        }
    }
}
