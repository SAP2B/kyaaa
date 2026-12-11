/// Defines a read-only static lookup book indexed by a primitive integer ID (`u8` by default).
///
/// Generates a module named `$BookName` with a static `INSTANCE` binding, `Ids` enum,
/// typed `Ref<T, ID>` handles, and direct accessor functions per entry.
#[macro_export]
macro_rules! sbook {
    (
        $vis:vis $BookName:ident : $IdType:ty => $EntryType:ident {
            $( $name:ident = $InitType:ident { $( $f_name:ident : $f_val:expr ),* $(,)? } ),* $(,)?
        }
    ) => {
        $vis use $BookName::__priv::INSTANCE as $BookName;

        #[allow(non_snake_case, dead_code)]
        $vis mod $BookName {
            use super::*;

            /// Total number of entries in this book.
            pub const N: usize = [ $( core::stringify!($name) ),* ].len();

            /// Numeric entry identifiers backed by `$IdType`.
            #[repr($IdType)]
            #[allow(non_camel_case_types, dead_code)]
            pub enum Ids {
                $( $name ),*
            }

            /// Typed static handle carrying the compile-time entry `ID`.
            #[repr(transparent)]
            #[allow(dead_code)]
            pub struct Ref<T, const ID: $IdType>(pub *const T);

            #[allow(dead_code)]
            impl<T, const ID: $IdType> Ref<T, ID> {
                /// Wraps a raw entry pointer into a typed `Ref`.
                #[inline(always)]
                pub const fn new(ptr: *const T) -> Self { Self(ptr) }

                /// Returns the compile-time ID associated with this handle.
                #[inline(always)]
                pub const fn id(&self) -> $IdType { ID }

                /// Returns a `'static` shared reference to the underlying entry.
                #[inline(always)]
                pub const fn get(&self) -> &'static T { unsafe { &*self.0 } }
            }

            /// Read-only book container exposing slice and index-based access.
            #[allow(dead_code)]
            pub struct Book;

            #[allow(dead_code)]
            impl Book {
                /// Returns all entries as a static slice.
                #[inline(always)]
                pub const fn entries(&self) -> &'static [$EntryType] {
                    &__priv::ENTRIES
                }

                /// Returns a reference to entry `id` without bounds checking.
                ///
                /// # Safety
                ///
                /// `(id as usize)` must be strictly less than `N`.
                #[inline(always)]
                pub unsafe fn get_unchecked(&self, id: $IdType) -> &'static $EntryType {
                    unsafe { &*__priv::ENTRIES.as_ptr().add(id as usize) }
                }

                /// Returns `Some(&'static $EntryType)` if `(id as usize) < N`, or `None` otherwise.
                #[inline(always)]
                pub fn get(&self, id: $IdType) -> Option<&'static $EntryType> {
                    ((id as usize) < N)
                        .then(|| unsafe { &*__priv::ENTRIES.as_ptr().add(id as usize) })
                }

                $(
                    /// Returns the typed `Ref` handle for this entry.
                    #[inline(always)]
                    pub fn $name(&self) -> Ref<$EntryType, { Ids::$name as $IdType }> {
                        Ref::new(&__priv::ENTRIES[Ids::$name as usize] as *const $EntryType)
                    }
                )*
            }

            pub(super) mod __priv {
                use super::*;

                pub static INSTANCE: Book = Book;

                pub static ENTRIES: [$EntryType; N] = [
                    $(
                        $InitType {
                            $( $f_name : $f_val ),*
                        }
                    ),*
                ];
            }
        }
    };

    (
        $vis:vis $BookName:ident => $EntryType:ident {
            $( $name:ident = $InitType:ident { $( $f_name:ident : $f_val:expr ),* $(,)? } ),* $(,)?
        }
    ) => {
        $crate::sbook! {
            $vis $BookName : u8 => $EntryType {
                $( $name = $InitType { $( $f_name : $f_val ),* } ),*
            }
        }
    };
}

#[cfg(feature = "example")]
#[doc(hidden)]
pub mod example {
    #[derive(Debug, PartialEq, Clone, Copy)]
    pub struct Stats {
        pub val: u32,
    }

    crate::sbook! {
        pub GameBook: u8 => Stats {
            health = Stats { val: 100 },
            mana = Stats { val: 50 },
        }
    }

    #[inline(always)]
    pub fn black_box<T>(dummy: T) -> T {
        core::hint::black_box(dummy)
    }

    pub fn run() {
        let health_ref = GameBook.health();
        let mana_ref = GameBook.mana();

        let mut sum = black_box(health_ref.get().val);
        sum += mana_ref.get().val;

        let retrieved_first = GameBook.get(0);
        let retrieved_out_of_bounds = GameBook.get(10);

        black_box((sum, retrieved_first, retrieved_out_of_bounds));
    }

    #[cfg(feature = "clock")]
    pub fn clock() {
        crate::trace::clock::start(run);
    }
}

/// Unit tests and compile-time checks for the static book.
#[cfg(test)]
mod tests {
    #[derive(Debug, PartialEq, Clone, Copy)]
    struct Position {
        x: i32,
        y: i32,
    }

    crate::sbook! {
        TestBook: u8 => Position {
            origin = Position { x: 0, y: 0 },
            unit = Position { x: 1, y: 1 },
            far = Position { x: 100, y: -100 },
        }
    }

    #[test]
    fn test_constants_and_entries() {
        assert_eq!(TestBook::N, 3);
        let entries = TestBook.entries();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0], Position { x: 0, y: 0 });
        assert_eq!(entries[1], Position { x: 1, y: 1 });
        assert_eq!(entries[2], Position { x: 100, y: -100 });
    }

    #[test]
    fn test_ref_accessors() {
        let origin = TestBook.origin();
        assert_eq!(origin.id(), TestBook::Ids::origin as u8);
        assert_eq!(origin.get().x, 0);

        let unit = TestBook.unit();
        assert_eq!(unit.id(), TestBook::Ids::unit as u8);
        assert_eq!(unit.get().x, 1);

        let far = TestBook.far();
        assert_eq!(far.id(), TestBook::Ids::far as u8);
        assert_eq!(far.get().y, -100);
    }

    #[test]
    fn test_book_get() {
        assert_eq!(TestBook.get(0).unwrap().x, 0);
        assert_eq!(TestBook.get(1).unwrap().y, 1);
        assert_eq!(TestBook.get(2).unwrap().x, 100);

        // Out of bounds
        assert!(TestBook.get(3).is_none());
        assert!(TestBook.get(255).is_none());
    }

    #[test]
    fn test_book_get_unchecked() {
        let entry = unsafe { TestBook.get_unchecked(1) };
        assert_eq!(entry.x, 1);
        assert_eq!(entry.y, 1);
    }
}

/// Kani bounded model-checking harnesses verifying the static book invariants.
#[cfg(kani)]
mod verification {
    #[derive(Debug, PartialEq)]
    struct A {
        val: u32,
    }

    crate::sbook! {
        KaniBook: u8 => A {
            a = A { val: 1 },
            b = A { val: 2 },
            c = A { val: 3 },
        }
    }

    /// Proves that `get` correctly checks bounds for any `u8`.
    #[kani::proof]
    fn check_get_bounds() {
        let id: u8 = kani::any();
        let res = KaniBook.get(id);

        if id < KaniBook::N as u8 {
            assert!(res.is_some());
            assert_eq!(res.unwrap(), &KaniBook.entries()[id as usize]);
        } else {
            assert!(res.is_none());
        }
    }

    /// Proves that `get_unchecked` is safe when called within bounds.
    #[kani::proof]
    fn check_get_unchecked_safe() {
        let id: u8 = kani::any();
        kani::assume(id < KaniBook::N as u8);

        let res = unsafe { KaniBook.get_unchecked(id) };
        assert_eq!(res, &KaniBook.entries()[id as usize]);
    }
}

/// Fuzz entry point for the static book lookups.
#[cfg(feature = "fuzz")]
#[doc(hidden)]
pub mod fuzz {
    #[derive(Debug, PartialEq)]
    struct FuzzA {
        val: u32,
    }

    crate::sbook! {
        FuzzBook: u8 => FuzzA {
            a = FuzzA { val: 1 },
            b = FuzzA { val: 2 },
        }
    }

    /// Feeds one fuzz input through the static book lookups.
    ///
    /// Asserts that out-of-bounds lookups return `None`.
    #[inline(always)]
    pub fn fuzz_one(data: &[u8]) {
        if let [id, ..] = data {
            let id = *id;
            let res = FuzzBook.get(id);

            if (id as usize) < FuzzBook::N {
                assert!(res.is_some());
            } else {
                assert!(res.is_none());
            }

            core::hint::black_box(res);
        }
    }
}

/// Throughput benchmarks over static book lookups for the nightly `libtest` harness.
#[cfg(all(test, feature = "bench"))]
mod benches {
    extern crate test;
    use test::Bencher;

    #[derive(Debug, PartialEq)]
    struct BenchA {
        val: u32,
    }

    crate::sbook! {
        BenchBook: u8 => BenchA {
            a = BenchA { val: 1 },
            b = BenchA { val: 2 },
            c = BenchA { val: 3 },
            d = BenchA { val: 4 },
        }
    }

    #[bench]
    fn bench_get_hit(b: &mut Bencher) {
        let ids = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        b.iter(|| {
            let mut sum = 0;
            for &id in &ids {
                if let Some(v) = BenchBook.get(core::hint::black_box(id)) {
                    sum += v.val;
                }
            }
            core::hint::black_box(sum);
        });
    }

    #[bench]
    fn bench_get_unchecked(b: &mut Bencher) {
        b.iter(|| {
            let id = core::hint::black_box(1);
            let v = unsafe { BenchBook.get_unchecked(id) };
            core::hint::black_box(v.val);
        });
    }

    #[bench]
    fn bench_ref_get(b: &mut Bencher) {
        let r = BenchBook.a();
        b.iter(|| {
            core::hint::black_box(r.get().val);
        });
    }

    #[bench]
    fn bench_entries(b: &mut Bencher) {
        b.iter(|| {
            let entries = BenchBook.entries();
            let sum: u32 = entries.iter().map(|v| v.val).sum();
            core::hint::black_box(sum);
        });
    }
}
