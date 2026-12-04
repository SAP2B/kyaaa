use core::cell::UnsafeCell;
use core::mem::MaybeUninit;

#[repr(C)]
pub struct Sspsc<T, const N: usize> {
    head: usize,
    tail: usize,
    data: [UnsafeCell<MaybeUninit<T>>; N],
}

impl<T, const N: usize> Default for Sspsc<T, N> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> Sspsc<T, N> {
    pub const MASK: usize = N - 1;

    #[inline(always)]
    pub const fn new() -> Self {
        assert!(N.is_power_of_two());
        Self {
            head: 0,
            tail: 0,
            data: [const { UnsafeCell::new(MaybeUninit::uninit()) }; N],
        }
    }

    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.tail.wrapping_sub(self.head)
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    #[inline(always)]
    pub const fn is_full(&self) -> bool {
        self.len() >= N
    }

    #[inline(always)]
    pub fn reserve(&mut self) -> Option<&mut MaybeUninit<T>> {
        if self.is_full() {
            return None;
        }
        unsafe {
            let slot = &mut *self.data.get_unchecked(self.tail & Self::MASK).get();
            Some(slot)
        }
    }

    #[inline(always)]
    pub fn commit(&mut self) {
        self.tail = self.tail.wrapping_add(1);
    }

    #[inline(always)]
    pub fn push(&mut self, value: T) -> bool {
        if let Some(slot) = self.reserve() {
            slot.write(value);
            self.commit();
            true
        } else {
            false
        }
    }

    #[inline(always)]
    pub fn peek(&self) -> Option<&T> {
        if self.is_empty() {
            return None;
        }
        unsafe {
            let src = self
                .data
                .get_unchecked(self.head & Self::MASK)
                .get()
                .cast::<T>();
            Some(&*src)
        }
    }

    #[inline(always)]
    pub fn advance(&mut self) {
        debug_assert!(!self.is_empty());
        self.head = self.head.wrapping_add(1);
    }

    #[inline(always)]
    pub fn eat<F: FnOnce(&T)>(&mut self, f: F) -> bool {
        if let Some(val) = self.peek() {
            f(val);
            self.advance();
            true
        } else {
            false
        }
    }
}
