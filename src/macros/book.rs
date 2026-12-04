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

        #[allow(non_snake_case)]
        $vis mod $BookName {
            use super::*;

            /// Total number of entries in this book.
            pub const N: usize = [ $( core::stringify!($name) ),* ].len();

            /// Numeric entry identifiers backed by `$IdType`.
            #[repr($IdType)]
            #[allow(non_camel_case_types)]
            pub enum Ids {
                $( $name ),*
            }

            /// Typed static handle carrying the compile-time entry `ID`.
            #[repr(transparent)]
            pub struct Ref<T, const ID: $IdType>(pub *const T);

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
            pub struct Book;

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
                pub const fn get_unchecked(&self, id: $IdType) -> &'static $EntryType {
                    unsafe { &*__priv::ENTRIES.as_ptr().add(id as usize) }
                }

                /// Returns `Some(&'static $EntryType)` if `(id as usize) < N`, or `None` otherwise.
                #[inline(always)]
                pub fn get(&self, id: $IdType) -> Option<&'static $EntryType> {
                    ((id as usize) < N)
                        .then(|| unsafe { &*__priv::ENTRIES.as_ptr().add(id as usize) })
                }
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

            $(
                /// Returns the typed `Ref` handle for this entry.
                #[inline(always)]
                pub fn $name() -> Ref<$EntryType, { Ids::$name as $IdType }> {
                    Ref::new(&__priv::ENTRIES[Ids::$name as usize] as *const $EntryType)
                }
            )*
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

/// Defines a heterogeneous static book with type-checked (`TypeId`) lookup and mutable access.
///
/// Supports named book modules as well as anonymous inline `Book<N>` expressions.
#[macro_export]
macro_rules! dbook {
    ( @core $IdType:ty, $( $name:ident : $Type:ty = $InitType:ident { $( $f_name:ident : $f_val:expr ),* $(,)? } ),* ) => {
        const N: usize = [ $( core::stringify!($name) ),* ].len();
        const TYPES: [core::any::TypeId; N] = [ $( core::any::TypeId::of::<$Type>() ),* ];

        /// Numeric entry identifiers backed by `$IdType`.
        #[allow(non_camel_case_types)]
        #[repr($IdType)]
        pub enum Ids {
            $( $name ),*
        }

        /// Typed mutable handle carrying the compile-time entry `ID`.
        #[repr(transparent)]
        pub struct Ref<T, const ID: $IdType>(pub *mut T);

        impl<T, const ID: $IdType> Ref<T, ID> {
            /// Wraps a raw mutable pointer into a typed `Ref`.
            #[inline(always)]
            pub const fn new(ptr: *mut T) -> Self { Self(ptr) }

            /// Returns the compile-time ID associated with this handle.
            #[inline(always)]
            pub const fn id(&self) -> $IdType { ID }

            /// Returns a `'static` shared reference to the underlying value.
            #[inline(always)]
            pub const fn get(&self) -> &'static T {
                unsafe { &*self.0 }
            }

            /// Runs a closure with scoped `&mut T` access to the underlying value.
            #[inline(always)]
            pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
                unsafe { f(&mut *self.0) }
            }

            /// Returns a `'static` mutable reference to the underlying value.
            ///
            /// # Safety
            ///
            /// Callers must uphold Rust aliasing rules (no concurrent or overlapping
            /// references to the same entry while the returned `&'static mut T` is alive).
            #[inline(always)]
            pub fn set(&self) -> &'static mut T {
                unsafe { &mut *self.0 }
            }
        }

        /// Pointer table holding `M` heterogeneous static entries.
        #[repr(transparent)]
        pub struct Book<const M: usize>(pub [*const (); M]);

        unsafe impl<const M: usize> core::marker::Sync for Book<M> {}
        unsafe impl<const M: usize> core::marker::Send for Book<M> {}

        impl<const M: usize> Book<M> {
            /// Constructs a `Book` from an array of entry pointers.
            #[inline(always)]
            pub const fn new(entries: [*const (); M]) -> Self { Self(entries) }

            /// Iterates over all entries matching type `T`.
            #[inline(always)]
            pub fn list<T: 'static>(&self) -> impl Iterator<Item = &'static T> + '_ {
                let target = core::any::TypeId::of::<T>();
                self.0.iter().enumerate().filter_map(move |(idx, &ptr)| {
                    TYPES.get(idx).and_then(|&type_id| {
                        (type_id == target).then(|| unsafe { &*(ptr as *const T) })
                    })
                })
            }

            /// Iterates over mutable references for all entries matching type `T`.
            #[inline(always)]
            pub fn list_mut<T: 'static>(&self) -> impl Iterator<Item = &'static mut T> + '_ {
                let target = core::any::TypeId::of::<T>();
                self.0.iter().enumerate().filter_map(move |(idx, &ptr)| {
                    TYPES.get(idx).and_then(|&type_id| {
                        (type_id == target).then(|| unsafe { &mut *(ptr as *mut T) })
                    })
                })
            }

            /// Returns `Some(&'static T)` if `id` is in bounds and matches type `T`.
            #[inline(always)]
            pub fn get<T: 'static>(&self, id: $IdType) -> Option<&'static T> {
                let idx = id as usize;
                TYPES.get(idx).and_then(|&type_id| {
                    (type_id == core::any::TypeId::of::<T>())
                        .then(|| unsafe { &*(self.0[idx] as *const T) })
                })
            }

            /// Returns a reference to entry `id` cast to `T` without bounds or type checks.
            ///
            /// # Safety
            ///
            /// `(id as usize)` must be less than `N` and the entry at `id` must have type `T`.
            #[inline(always)]
            pub fn get_unchecked<T: 'static>(&self, id: $IdType) -> &'static T {
                unsafe { &*(*self.0.get_unchecked(id as usize) as *const T) }
            }

            /// Returns `Some(&'static mut T)` if `id` is in bounds and matches type `T`.
            #[inline(always)]
            pub fn get_mut<T: 'static>(&self, id: $IdType) -> Option<&'static mut T> {
                let idx = id as usize;
                TYPES.get(idx).and_then(|&type_id| {
                    (type_id == core::any::TypeId::of::<T>())
                        .then(|| unsafe { &mut *(self.0[idx] as *mut T) })
                })
            }
        }

        mod __priv {
            use super::*;

            #[repr(transparent)]
            pub struct SyncCell<T>(pub core::cell::UnsafeCell<T>);
            unsafe impl<T> core::marker::Sync for SyncCell<T> {}
            unsafe impl<T> core::marker::Send for SyncCell<T> {}

            $(
                #[allow(non_upper_case_globals)]
                pub static $name: SyncCell<$Type> = SyncCell(core::cell::UnsafeCell::new(
                    $InitType {
                        $( $f_name : $f_val ),*
                    }
                ));
            )*
        }

        impl Book<N> {
            $(
                /// Returns a typed `Ref` handle for this entry.
                #[inline(always)]
                pub fn $name(&self) -> Ref<$Type, { Ids::$name as $IdType }> {
                    Ref::new(__priv::$name.0.get())
                }
            )*
        }
    };

    (
        $vis:vis $BookName:ident : $IdType:ty {
            $( $name:ident : $Type:ty = $InitType:ident { $( $f_name:ident : $f_val:expr ),* $(,)? } ),* $(,)?
        }
    ) => {
        #[allow(non_snake_case)]
        $vis mod $BookName {
            use super::*;

            $crate::dbook!(@core $IdType, $( $name : $Type = $InitType { $( $f_name : $f_val ),* } ),* );

            $vis static INSTANCE: Book<N> = Book::new([
                $(
                    __priv::$name.0.get() as *const ()
                ),*
            ]);
        }

        $vis use $BookName::INSTANCE as $BookName;
    };

    (
        $vis:vis $BookName:ident {
            $( $name:ident : $Type:ty = $InitType:ident { $( $f_name:ident : $f_val:expr ),* $(,)? } ),* $(,)?
        }
    ) => {
        $crate::dbook! {
            $vis $BookName : u8 {
                $( $name : $Type = $InitType { $( $f_name : $f_val ),* } ),*
            }
        }
    };

    (
        $IdType:ty => $( $name:ident : $Type:ty = $InitType:ident { $( $f_name:ident : $f_val:expr ),* $(,)? } ),* $(,)?
    ) => {{
        $crate::dbook!(@core $IdType, $( $name : $Type = $InitType { $( $f_name : $f_val ),* } ),* );

        Book::<N>::new([
            $(
                __priv::$name.0.get() as *const ()
            ),*
        ])
    }};

    (
        $( $name:ident : $Type:ty = $InitType:ident { $( $f_name:ident : $f_val:expr ),* $(,)? } ),* $(,)?
    ) => {
        $crate::dbook! {
            u8 => $( $name : $Type = $InitType { $( $f_name : $f_val ),* } ),*
        }
    };
}
