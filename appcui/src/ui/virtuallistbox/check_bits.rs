// the checked state of every item, kept by index (bit `i` = item `i`)
// items that are not covered by `words` have the `fill` value (so "check all" is O(1) for any number of items)
#[derive(Default)]
pub(super) struct CheckBits {
    words: Vec<u64>,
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

    pub(super) fn set_total(&mut self, total: usize) {
        let old_total = self.total;
        self.total = total;
        if let Some(last) = self.words.len().checked_sub(1) {
            let base = last * 64;
            if total > old_total && self.fill && old_total < base + 64 {
                // the bits between the old and the new end of the last word take the fill value
                self.words[last] |= Self::word_mask(base, total) & !Self::word_mask(base, old_total);
            }
        }
        if total < old_total {
            self.words.truncate(total.div_ceil(64));
            if let Some(last) = self.words.len().checked_sub(1) {
                self.words[last] &= Self::word_mask(last * 64, total);
            }
        }
        self.ones = self.words.iter().map(|w| w.count_ones() as usize).sum();
    }

    #[inline(always)]
    pub(super) fn is_checked(&self, index: usize) -> bool {
        if index >= self.total {
            return false;
        }
        match self.words.get(index / 64) {
            Some(w) => (w & (1u64 << (index % 64))) != 0,
            None => self.fill,
        }
    }

    // returns true if the state of the item has changed
    pub(super) fn set(&mut self, index: usize, checked: bool) -> bool {
        if index >= self.total || self.is_checked(index) == checked {
            return false;
        }
        let word = index / 64;
        while self.words.len() <= word {
            let value = if self.fill { Self::word_mask(self.words.len() * 64, self.total) } else { 0 };
            self.ones += value.count_ones() as usize;
            self.words.push(value);
        }
        self.words[word] ^= 1u64 << (index % 64);
        if checked {
            self.ones += 1;
        } else {
            self.ones -= 1;
        }
        true
    }

    pub(super) fn set_all(&mut self, checked: bool) {
        self.words.clear();
        self.ones = 0;
        self.fill = checked;
    }

    #[inline(always)]
    pub(super) fn count(&self) -> usize {
        let implicit = if self.fill { self.total.saturating_sub(self.words.len() * 64) } else { 0 };
        self.ones + implicit
    }

    // indexes of the checked items, in ascending order
    pub(super) fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        let covered = (self.words.len() * 64).min(self.total);
        let explicit = self.words.iter().enumerate().flat_map(|(index, &word)| {
            let mut word = word;
            std::iter::from_fn(move || {
                if word == 0 {
                    return None;
                }
                let bit = word.trailing_zeros() as usize;
                word &= word - 1;
                Some(index * 64 + bit)
            })
        });
        let implicit = if self.fill { covered..self.total } else { 0..0 };
        explicit.chain(implicit)
    }
}
