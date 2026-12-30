use super::list_items_cache::ListItemsCache;
use super::Flags;
use crate::utils::StringArena;
use appcui_proc_macro::*;

const DEFAULT_CACHE_SIZE: usize = 256;

#[CustomControl(internal = true)]
pub struct VirtualListBox {
    flags: Flags,
    cache: ListItemsCache,
    arena: StringArena,
}

impl VirtualListBox {
    pub fn new(count: usize,layout: Layout, flags: Flags) -> Self {
        let mut status_flags = StatusFlags::Enabled | StatusFlags::Visible | StatusFlags::AcceptInput;
        if flags.contains(Flags::ScrollBars) {
            status_flags |= StatusFlags::IncreaseBottomMarginOnFocus;
            status_flags |= StatusFlags::IncreaseRightMarginOnFocus;
        }
        let mut arena = StringArena::default();
        let mut cache = ListItemsCache::new(DEFAULT_CACHE_SIZE, || arena.alloc());
        cache.set_total_items(count);
        Self {
            base: ControlBase::with_status_flags(layout, status_flags),
            flags,
            cache,
            arena,
        }
    }

    #[inline(always)]
    pub fn flags(&self) -> Flags {
        self.flags
    }

    #[inline(always)]
    pub fn count(&self) -> usize {
        self.cache.total_items()
    }
    pub fn set_count(&mut self, count: usize) {
        self.cache.set_total_items(count);
    }

    pub fn update_item(&mut self, index: usize, value: &str) {
        let Some(item) = self.cache.item(index) else {
            return;
        };
        let text = self.arena.string_mut(item.index);
        text.clear();
        text.push_str(value);
        let height = value.lines().count().clamp(1, u16::MAX as usize) as u16;
        self.cache.set_available(index, height);
    }
}
