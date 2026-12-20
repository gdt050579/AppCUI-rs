use std::fmt::Display;

use super::KeyCode;
use super::KeyModifier;

/// A keyboard key together with any modifier keys.
///
/// `code` is the physical/logical key ([`KeyCode`]). `modifier` is Alt, Ctrl, and/or
/// Shift ([`KeyModifier`]). Use [`Key::new`](Self::new) or the `key!` macro for shortcuts
/// such as `Ctrl+S`.
#[derive(Copy, Clone, PartialEq, Debug, Eq)]
pub struct Key {
    /// The key that was pressed, without modifiers.
    pub code: KeyCode,
    /// Alt, Ctrl, and/or Shift held together with [`Self::code`].
    pub modifier: KeyModifier,
}

impl Key {
    /// Represents a non-existent key.
    #[allow(non_upper_case_globals)]
    pub const None: Key = Key {
        code: KeyCode::None,
        modifier: KeyModifier::None,
    };
    /// Creates a new key with the given code and modifier.
    /// 
    /// # Arguments
    /// * `code` - The code of the key.
    /// * `modifier` - The modifier of the key.
    /// 
    /// # Returns
    /// A new key created from the code and modifier.
    /// 
    /// # Example
    /// ```rust
    /// use appcui::prelude::*;
    /// 
    /// let key = Key::new(KeyCode::A, KeyModifier::Shift|KeyModifier::Alt);
    /// ``` 
    pub fn new(code: KeyCode, modifier: KeyModifier) -> Key {
        Key { code, modifier }
    }
    
    /// Creates a new key from a character and a modifier.
    /// 
    /// # Arguments
    /// * `character` - The character to create the key from.
    /// * `modifier` - The modifier of the key.
    /// 
    /// # Returns
    /// A new key created from the character and modifier.
    /// 
    /// # Example
    /// ```rust
    /// use appcui::prelude::*;
    /// 
    /// let key = Key::create_hotkey('a', KeyModifier::Alt);
    /// ```
    pub fn create_hotkey(character: char, modifier: KeyModifier) -> Key {
        let code = match character {
            'a' | 'A' => KeyCode::A,
            'b' | 'B' => KeyCode::B,
            'c' | 'C' => KeyCode::C,
            'd' | 'D' => KeyCode::D,
            'e' | 'E' => KeyCode::E,
            'f' | 'F' => KeyCode::F,
            'g' | 'G' => KeyCode::G,
            'h' | 'H' => KeyCode::H,
            'i' | 'I' => KeyCode::I,
            'j' | 'J' => KeyCode::J,
            'k' | 'K' => KeyCode::K,
            'l' | 'L' => KeyCode::L,
            'm' | 'M' => KeyCode::M,
            'n' | 'N' => KeyCode::N,
            'o' | 'O' => KeyCode::O,
            'p' | 'P' => KeyCode::P,
            'q' | 'Q' => KeyCode::Q,
            'r' | 'R' => KeyCode::R,
            's' | 'S' => KeyCode::S,
            't' | 'T' => KeyCode::T,
            'u' | 'U' => KeyCode::U,
            'v' | 'V' => KeyCode::V,
            'w' | 'W' => KeyCode::W,
            'x' | 'X' => KeyCode::X,
            'y' | 'Y' => KeyCode::Y,
            'z' | 'Z' => KeyCode::Z,
            '0' => KeyCode::N0,
            '1' => KeyCode::N1,
            '2' => KeyCode::N2,
            '3' => KeyCode::N3,
            '4' => KeyCode::N4,
            '5' => KeyCode::N5,
            '6' => KeyCode::N6,
            '7' => KeyCode::N7,
            '8' => KeyCode::N8,
            '9' => KeyCode::N9,
            _ => KeyCode::None,
        };
        if code == KeyCode::None {
            Key {
                code: KeyCode::None,
                modifier: KeyModifier::None,
            }
        } else {
            Key { code, modifier }
        }
    }
    /// Returns the value of the key as a u16. This is usually used in combination with the macro `key!` in a match statement.
    /// 
    /// # Returns
    /// The value of the key as a u16.
    /// 
    /// # Example
    /// ```rust     
    /// use appcui::prelude::*;
    /// 
    /// let key = Key::new(KeyCode::A, KeyModifier::Shift);
    /// let value = key.value();
    /// ``` 
    pub fn value(&self) -> u16 {
        ((self.code as u8) as u16) | ((self.modifier.get_value() as u16) << 8)
    }
}

impl Default for Key {
    fn default() -> Self {
        Self {
            code: KeyCode::None,
            modifier: KeyModifier::None,
        }
    }
}
impl From<KeyCode> for Key {
    /// Creates a new key from a `KeyCode`.
    /// 
    /// # Arguments
    /// * `value` - The `KeyCode` to create the key from.
    /// 
    /// # Returns
    /// A new key created from the `KeyCode`.
    fn from(value: KeyCode) -> Self {
        Self {
            code: value,
            modifier: KeyModifier::None,
        }
    }
}
impl From<u16> for Key {
    /// Creates a new key from a u16 (that was obtained from the `value` method).
    /// If the u16 is not a valid key, the function will return `Key::None`.    
    /// 
    /// # Arguments
    /// * `value` - The u16 to create the key from.
    /// 
    /// # Returns
    /// A new key created from the u16.
    /// 
    /// # Example
    /// ```rust
    /// use appcui::prelude::*;
    /// 
    /// let key = Key::from(0x0010);
    /// ```
    fn from(value: u16) -> Self {
        let k = (value & 0xFF) as u8;
        let m = (value >> 8) as u8;
        if (k >= 64) || (m >= 8) {
            Key::None
        } else {
            Self {
                code: k.into(),
                modifier: m.into(),
            }
        }
    }
}
impl From<char> for Key {
    /// Creates a new key from a character.
    /// 
    /// # Arguments
    /// * `value` - The character to create the key from.
    /// 
    /// # Returns
    /// A new key created from the character.
    /// 
    /// # Example
    /// ```rust
    /// use appcui::prelude::*;
    /// 
    /// let key = Key::from('a');
    /// ``` 
    fn from(value: char) -> Self {
        match value {
            // capital
            'A' => Key::new(KeyCode::A, KeyModifier::Shift),
            'B' => Key::new(KeyCode::B, KeyModifier::Shift),
            'C' => Key::new(KeyCode::C, KeyModifier::Shift),
            'D' => Key::new(KeyCode::D, KeyModifier::Shift),
            'E' => Key::new(KeyCode::E, KeyModifier::Shift),
            'F' => Key::new(KeyCode::F, KeyModifier::Shift),
            'G' => Key::new(KeyCode::G, KeyModifier::Shift),
            'H' => Key::new(KeyCode::H, KeyModifier::Shift),
            'I' => Key::new(KeyCode::I, KeyModifier::Shift),
            'J' => Key::new(KeyCode::J, KeyModifier::Shift),
            'K' => Key::new(KeyCode::K, KeyModifier::Shift),
            'L' => Key::new(KeyCode::L, KeyModifier::Shift),
            'M' => Key::new(KeyCode::M, KeyModifier::Shift),
            'N' => Key::new(KeyCode::N, KeyModifier::Shift),
            'O' => Key::new(KeyCode::O, KeyModifier::Shift),
            'P' => Key::new(KeyCode::P, KeyModifier::Shift),
            'Q' => Key::new(KeyCode::Q, KeyModifier::Shift),
            'R' => Key::new(KeyCode::R, KeyModifier::Shift),
            'S' => Key::new(KeyCode::S, KeyModifier::Shift),
            'T' => Key::new(KeyCode::T, KeyModifier::Shift),
            'U' => Key::new(KeyCode::U, KeyModifier::Shift),
            'V' => Key::new(KeyCode::V, KeyModifier::Shift),
            'W' => Key::new(KeyCode::W, KeyModifier::Shift),
            'X' => Key::new(KeyCode::X, KeyModifier::Shift),
            'Y' => Key::new(KeyCode::Y, KeyModifier::Shift),
            'Z' => Key::new(KeyCode::Z, KeyModifier::Shift),
            // lower case letters
            'a' => Key::new(KeyCode::A, KeyModifier::None),
            'b' => Key::new(KeyCode::B, KeyModifier::None),
            'c' => Key::new(KeyCode::C, KeyModifier::None),
            'd' => Key::new(KeyCode::D, KeyModifier::None),
            'e' => Key::new(KeyCode::E, KeyModifier::None),
            'f' => Key::new(KeyCode::F, KeyModifier::None),
            'g' => Key::new(KeyCode::G, KeyModifier::None),
            'h' => Key::new(KeyCode::H, KeyModifier::None),
            'i' => Key::new(KeyCode::I, KeyModifier::None),
            'j' => Key::new(KeyCode::J, KeyModifier::None),
            'k' => Key::new(KeyCode::K, KeyModifier::None),
            'l' => Key::new(KeyCode::L, KeyModifier::None),
            'm' => Key::new(KeyCode::M, KeyModifier::None),
            'n' => Key::new(KeyCode::N, KeyModifier::None),
            'o' => Key::new(KeyCode::O, KeyModifier::None),
            'p' => Key::new(KeyCode::P, KeyModifier::None),
            'q' => Key::new(KeyCode::Q, KeyModifier::None),
            'r' => Key::new(KeyCode::R, KeyModifier::None),
            's' => Key::new(KeyCode::S, KeyModifier::None),
            't' => Key::new(KeyCode::T, KeyModifier::None),
            'u' => Key::new(KeyCode::U, KeyModifier::None),
            'v' => Key::new(KeyCode::V, KeyModifier::None),
            'w' => Key::new(KeyCode::W, KeyModifier::None),
            'x' => Key::new(KeyCode::X, KeyModifier::None),
            'y' => Key::new(KeyCode::Y, KeyModifier::None),
            'z' => Key::new(KeyCode::Z, KeyModifier::None),

            // numbers
            '0' => Key::new(KeyCode::N0, KeyModifier::None),
            '1' => Key::new(KeyCode::N1, KeyModifier::None),
            '2' => Key::new(KeyCode::N2, KeyModifier::None),
            '3' => Key::new(KeyCode::N3, KeyModifier::None),
            '4' => Key::new(KeyCode::N4, KeyModifier::None),
            '5' => Key::new(KeyCode::N5, KeyModifier::None),
            '6' => Key::new(KeyCode::N6, KeyModifier::None),
            '7' => Key::new(KeyCode::N7, KeyModifier::None),
            '8' => Key::new(KeyCode::N8, KeyModifier::None),
            '9' => Key::new(KeyCode::N9, KeyModifier::None),

            // simbols over bnumbers
            ')' => Key::new(KeyCode::N0, KeyModifier::Shift),
            '!' => Key::new(KeyCode::N1, KeyModifier::Shift),
            '@' => Key::new(KeyCode::N2, KeyModifier::Shift),
            '#' => Key::new(KeyCode::N3, KeyModifier::Shift),
            '$' => Key::new(KeyCode::N4, KeyModifier::Shift),
            '%' => Key::new(KeyCode::N5, KeyModifier::Shift),
            '^' => Key::new(KeyCode::N6, KeyModifier::Shift),
            '&' => Key::new(KeyCode::N7, KeyModifier::Shift),
            '*' => Key::new(KeyCode::N8, KeyModifier::Shift),
            '(' => Key::new(KeyCode::N9, KeyModifier::Shift),

            // other combinations
            ' ' => Key::new(KeyCode::Space, KeyModifier::None),
            '\n' => Key::new(KeyCode::Enter, KeyModifier::None),
            '\t' => Key::new(KeyCode::Tab, KeyModifier::None),

            // default
            _ => {
                Key::None
            }
        }
    }
}

impl Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.modifier.name(), self.code.name())
    }
}

impl TryFrom<&str> for Key {
    type Error = String;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let mut key = Key::default();
        for part in text.split('+') {
            if let Ok(modifier) = KeyModifier::try_from(part) {
                if key.modifier.contains(modifier) {
                    return Err(format!("You have already added `{}` as a modifier", part.trim()));
                }
                key.modifier |= modifier;
                continue;
            }
            let code = KeyCode::try_from(part)?;
            if key.code != KeyCode::None {
                return Err(format!(
                    "You can not set two keys at the same time: '{}' and '{}'",
                    key.code.name(),
                    code.name()
                ));
            }
            key.code = code;
        }
        Ok(key)
    }
}