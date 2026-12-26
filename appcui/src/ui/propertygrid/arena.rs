#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(super) struct ArenaIndex(u32);

impl ArenaIndex {
    #[inline(always)]
    fn index(&self) -> usize {
        self.0 as usize
    }
}

#[derive(Default)]
pub(super) struct Arena {
    strings: Vec<String>,
    free: Vec<ArenaIndex>,
}

impl Arena {
    pub(super) fn alloc(&mut self) -> ArenaIndex {
        if let Some(index) = self.free.pop() {
            self.strings[index.index()].clear();
            index
        } else {
            self.strings.push(String::new());
            ArenaIndex((self.strings.len() - 1) as u32)
        }
    }

    pub(super) fn free(&mut self, index: ArenaIndex) {
        debug_assert!(index.index() < self.strings.len());
        debug_assert!(!self.free.contains(&index));
        self.free.push(index);
    }

    pub(super) fn duplicate(&mut self, index: ArenaIndex) -> ArenaIndex {
        let new_index = self.alloc();
        let source = std::mem::take(&mut self.strings[index.index()]);
        self.strings[new_index.index()].push_str(&source);
        self.strings[index.index()] = source;
        new_index
    }

    pub(super) fn reset(&mut self) {
        self.free.clear();
        self.free.extend((0..self.strings.len() as u32).rev().map(ArenaIndex));
    }

    #[inline(always)]
    pub(super) fn string(&self, index: ArenaIndex) -> &str {
        &self.strings[index.index()]
    }

    #[inline(always)]
    pub(super) fn string_mut(&mut self, index: ArenaIndex) -> &mut String {
        &mut self.strings[index.index()]
    }
}
