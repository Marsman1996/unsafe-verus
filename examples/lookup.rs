use vstd::prelude::*;

verus! {
    /// # Safety
    /// 调用者必须保证 i < xs.len()。
    unsafe fn read_at(xs: &[u8], i: usize) -> u8
        requires i < xs.len(),
    {
        unsafe { *xs.get_unchecked(i) }
    }

    pub fn lookup(xs: &[u8], i: usize) -> Option<u8> {
        if i >= xs.len() {
            return None;
        }
        // SAFETY: 前面的分支排除了所有越界索引。
        Some(unsafe { read_at(xs, i) })
    }
}
