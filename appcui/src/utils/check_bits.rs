use std::collections::VecDeque;

// the checked state of every item, kept by index
// only a window of 64-bit words is stored: words[i] holds the items (base_word + i) * 64 .. (base_word + i + 1) * 64
// items outside of the window have the `fill` value (so "check all" is O(1) for any number of items)
// the window is trimmed every time its first or last word becomes equal to the fill value
#[derive(Default)]
pub(crate) struct CheckBits {
    words: VecDeque<u64>,
    base_word: usize,
    fill: bool,
    ones: usize,
    total: usize,
}

impl CheckBits {
    #[inline(always)]
    fn word_mask(start: usize, total: usize) -> u64 {
        let bits = total.saturating_sub(start).min(64);
        if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        }
    }

    // the value of a word outside the window (bits past `total` are always 0)
    #[inline(always)]
    fn fill_word(&self, word: usize) -> u64 {
        if self.fill {
            Self::word_mask(word * 64, self.total)
        } else {
            0
        }
    }

    #[inline(always)]
    fn end_word(&self) -> usize {
        self.base_word + self.words.len()
    }

    fn trim(&mut self) {
        while let Some(&w) = self.words.front() {
            if w != self.fill_word(self.base_word) {
                break;
            }
            self.words.pop_front();
            self.ones -= w.count_ones() as usize;
            self.base_word += 1;
        }
        while let Some(&w) = self.words.back() {
            if w != self.fill_word(self.end_word() - 1) {
                break;
            }
            self.words.pop_back();
            self.ones -= w.count_ones() as usize;
        }
        if self.words.is_empty() {
            self.base_word = 0;
        }
    }

    pub(crate) fn set_total(&mut self, total: usize) {
        let old_total = self.total;
        self.total = total;
        if !self.words.is_empty() {
            if total > old_total {
                // the word that contained the old end: its bits up to the new end take the fill value
                let word = old_total / 64;
                if self.fill && word >= self.base_word && word < self.end_word() {
                    let index = word - self.base_word;
                    self.words[index] |= Self::word_mask(word * 64, total) & !Self::word_mask(word * 64, old_total);
                }
            } else if total < old_total {
                let end_word = total.div_ceil(64);
                if end_word <= self.base_word {
                    self.words.clear();
                } else {
                    self.words.truncate(end_word - self.base_word);
                    let last = self.end_word() - 1;
                    if let Some(w) = self.words.back_mut() {
                        *w &= Self::word_mask(last * 64, total);
                    }
                }
            }
            self.ones = self.words.iter().map(|w| w.count_ones() as usize).sum();
        }
        self.trim();
    }

    #[inline(always)]
    pub(crate) fn is_checked(&self, index: usize) -> bool {
        if index >= self.total {
            return false;
        }
        let word = index / 64;
        if word < self.base_word || word >= self.end_word() {
            return self.fill;
        }
        (self.words[word - self.base_word] & (1u64 << (index % 64))) != 0
    }

    // returns true if the state of the item has changed
    pub(crate) fn set(&mut self, index: usize, checked: bool) -> bool {
        if index >= self.total || self.is_checked(index) == checked {
            return false;
        }
        let word = index / 64;
        if self.words.is_empty() {
            self.base_word = word;
        }
        while word < self.base_word {
            self.base_word -= 1;
            let value = self.fill_word(self.base_word);
            self.ones += value.count_ones() as usize;
            self.words.push_front(value);
        }
        while word >= self.end_word() {
            let value = self.fill_word(self.end_word());
            self.ones += value.count_ones() as usize;
            self.words.push_back(value);
        }
        self.words[word - self.base_word] ^= 1u64 << (index % 64);
        if checked {
            self.ones += 1;
        } else {
            self.ones -= 1;
        }
        self.trim();
        true
    }

    #[cfg(test)]
    pub(crate) fn window_len(&self) -> usize {
        self.words.len()
    }

    #[cfg(test)]
    pub(crate) fn window_start(&self) -> usize {
        self.base_word * 64
    }

    // true if neither the first nor the last word of the window are equal to the fill value
    #[cfg(test)]
    pub(crate) fn is_trimmed(&self) -> bool {
        match (self.words.front(), self.words.back()) {
            (Some(&first), Some(&last)) => first != self.fill_word(self.base_word) && last != self.fill_word(self.end_word() - 1),
            _ => self.base_word == 0,
        }
    }

    pub(crate) fn set_all(&mut self, checked: bool) {
        self.words.clear();
        self.base_word = 0;
        self.ones = 0;
        self.fill = checked;
    }

    #[inline(always)]
    pub(crate) fn count(&self) -> usize {
        if !self.fill {
            return self.ones;
        }
        let covered = (self.end_word() * 64).min(self.total) - (self.base_word * 64).min(self.total);
        self.ones + (self.total - covered)
    }

    // indexes of the checked items, in ascending order
    pub(crate) fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        let start = (self.base_word * 64).min(self.total);
        let end = (self.end_word() * 64).min(self.total);
        let (before, after) = if self.fill { (0..start, end..self.total) } else { (0..0, 0..0) };
        let base_word = self.base_word;
        let window = self.words.iter().enumerate().flat_map(move |(index, &word)| {
            let mut word = word;
            std::iter::from_fn(move || {
                if word == 0 {
                    return None;
                }
                let bit = word.trailing_zeros() as usize;
                word &= word - 1;
                Some((base_word + index) * 64 + bit)
            })
        });
        before.chain(window).chain(after)
    }
}
