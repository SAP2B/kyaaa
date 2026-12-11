use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicUsize, Ordering};

#[repr(align(64))]
pub struct CacheAligned<T>(pub T);

#[repr(C)]
pub struct Spsc<T: Copy, const N: usize> {
    pub head: CacheAligned<AtomicUsize>,
    pub tail: CacheAligned<AtomicUsize>,
    pub data: [UnsafeCell<MaybeUninit<T>>; N],
}

unsafe impl<T: Copy + Send, const N: usize> Sync for Spsc<T, N> {}

impl<T: Copy, const N: usize> Default for Spsc<T, N> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy, const N: usize> Spsc<T, N> {
    pub const MASK: usize = N - 1;

    #[inline(always)]
    pub const fn new() -> Self {
        assert!(N.is_power_of_two());
        Self {
            head: CacheAligned(AtomicUsize::new(0)),
            tail: CacheAligned(AtomicUsize::new(0)),
            data: [const { UnsafeCell::new(MaybeUninit::uninit()) }; N],
        }
    }

    #[inline(always)]
    pub fn split(&self) -> (Producer<'_, T, N>, Consumer<'_, T, N>) {
        (
            Producer {
                ring: self,
                cached_head: 0,
                local_tail: 0,
            },
            Consumer {
                ring: self,
                cached_tail: 0,
                local_head: 0,
                last_published_head: 0,
            },
        )
    }
}

#[repr(C)]
#[repr(align(64))]
pub struct Producer<'a, T: Copy, const N: usize> {
    ring: &'a Spsc<T, N>,
    cached_head: usize,
    local_tail: usize,
}

impl<'a, T: Copy, const N: usize> Producer<'a, T, N> {
    #[inline(always)]
    pub fn reserve(&mut self) -> Option<&mut MaybeUninit<T>> {
        let tail = self.local_tail;
        if tail.wrapping_sub(self.cached_head) >= N {
            self.cached_head = self.ring.head.0.load(Ordering::Acquire);
            if tail.wrapping_sub(self.cached_head) >= N {
                return None;
            }
        }

        unsafe {
            let slot = &mut *self
                .ring
                .data
                .get_unchecked(tail & Spsc::<T, N>::MASK)
                .get();
            Some(slot)
        }
    }

    #[inline(always)]
    pub fn commit(&mut self) {
        self.local_tail = self.local_tail.wrapping_add(1);
        self.ring.tail.0.store(self.local_tail, Ordering::Release);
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
}

#[repr(C)]
#[repr(align(64))]
pub struct Consumer<'a, T: Copy, const N: usize> {
    ring: &'a Spsc<T, N>,
    cached_tail: usize,
    local_head: usize,
    last_published_head: usize,
}

impl<'a, T: Copy, const N: usize> Drop for Consumer<'a, T, N> {
    #[inline(always)]
    fn drop(&mut self) {
        if self.local_head != self.last_published_head {
            self.ring.head.0.store(self.local_head, Ordering::Release);
            self.last_published_head = self.local_head;
        }
    }
}

macro_rules! impl_consumer_tuples {
    (@pair $A:ty, $B:ty) => {
        impl<'a, const N: usize> Consumer<'a, ($A, $B), N> {
            #[inline(always)]
            pub fn update<F: FnOnce($A, $B)>(&mut self, f: F) -> bool {
                self.eat(|&(a, b)| f(a, b))
            }
        }
    };

    (@triple $A:ty, $B:ty, $C:ty) => {
        impl<'a, const N: usize> Consumer<'a, ($A, $B, $C), N> {
            #[inline(always)]
            pub fn update<F: FnOnce($A, $B, $C)>(&mut self, f: F) -> bool {
                self.eat(|&(a, b, c)| f(a, b, c))
            }
        }
    };

    (@quad $A:ty, $B:ty, $C:ty, $D:ty) => {
        impl<'a, const N: usize> Consumer<'a, ($A, $B, $C, $D), N> {
            #[inline(always)]
            pub fn update<F: FnOnce($A, $B, $C, $D)>(&mut self, f: F) -> bool {
                self.eat(|&(a, b, c, d)| f(a, b, c, d))
            }
        }
    };

    (@for_y $X:ty, [ $($Y:ty),* ]) => {
        $( impl_consumer_tuples!(@pair $X, $Y); )*
    };

    (@gen2 [ $($X:ty),* ], $ALL:tt) => {
        $( impl_consumer_tuples!(@for_y $X, $ALL); )*
    };

    (@for_z3 $X:ty, $Y:ty, [ $($Z:ty),* ]) => {
        $( impl_consumer_tuples!(@triple $X, $Y, $Z); )*
    };

    (@for_y3 $X:ty, [ $($Y:ty),* ], $ALL:tt) => {
        $( impl_consumer_tuples!(@for_z3 $X, $Y, $ALL); )*
    };

    (@gen3 [ $($X:ty),* ], $ALL:tt) => {
        $( impl_consumer_tuples!(@for_y3 $X, $ALL, $ALL); )*
    };

    (@for_z4 $W:ty, $X:ty, $Y:ty, [ $($Z:ty),* ]) => {
        $( impl_consumer_tuples!(@quad $W, $X, $Y, $Z); )*
    };

    (@for_y4 $W:ty, $X:ty, [ $($Y:ty),* ], $ALL:tt) => {
        $( impl_consumer_tuples!(@for_z4 $W, $X, $Y, $ALL); )*
    };

    (@for_x4 $W:ty, [ $($X:ty),* ], $ALL:tt) => {
        $( impl_consumer_tuples!(@for_y4 $W, $X, $ALL, $ALL); )*
    };

    (@gen4 [ $($W:ty),* ], $ALL:tt) => {
        $( impl_consumer_tuples!(@for_x4 $W, $ALL, $ALL); )*
    };

    (types [ $($T:ty),+ $(,)? ]) => {
        impl_consumer_tuples!(@gen2 [ $($T),+ ], [ $($T),+ ]);
        impl_consumer_tuples!(@gen3 [ $($T),+ ], [ $($T),+ ]);
        impl_consumer_tuples!(@gen4 [ $($T),+ ], [ $($T),+ ]);
    };
}

impl_consumer_tuples! {
    types [u8, u16, u32, u64]
}

impl<'a, T: Copy, const N: usize> Consumer<'a, T, N> {
    #[inline(always)]
    pub fn peek(&mut self) -> Option<&T> {
        let head = self.local_head;
        if head == self.cached_tail {
            self.cached_tail = self.ring.tail.0.load(Ordering::Acquire);
            if head == self.cached_tail {
                return None;
            }
        }

        unsafe {
            let src = self
                .ring
                .data
                .get_unchecked(head & Spsc::<T, N>::MASK)
                .get()
                .cast::<T>();
            Some(&*src)
        }
    }

    #[inline(always)]
    pub fn advance(&mut self) {
        let next_head = self.local_head.wrapping_add(1);
        self.local_head = next_head;

        if next_head.wrapping_sub(self.last_published_head) >= (N / 4).max(1) {
            self.ring.head.0.store(next_head, Ordering::Release);
            self.last_published_head = next_head;
        }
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
