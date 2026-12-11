/// Defines a heterogeneous dynamic book (`dbook`) with type-checked (`TypeId`) lookup
/// and mutable access.
#[macro_export]
macro_rules! dbook {
    ( @core $IdType:ty, $( $name:ident : $Type:ty = $InitType:ident { $( $f_name:ident : $f_val:expr ),* $(,)? } ),* ) => {
        const N: usize = [ $( core::stringify!($name) ),* ].len();
        const TYPES: [core::any::TypeId; N] = [ $( core::any::TypeId::of::<$Type>() ),* ];

        /// Numeric entry identifiers backed by `$IdType`.
        #[allow(non_camel_case_types, dead_code)]
        #[repr($IdType)]
        pub enum Ids {
            $( $name ),*
        }

        /// Typed mutable handle carrying the compile-time entry `ID`.
        #[allow(dead_code)]
        #[repr(transparent)]
        pub struct Ref<T, const ID: $IdType>(pub *mut T);

        #[allow(dead_code)]
        impl<T, const ID: $IdType> Ref<T, ID> {
            #[inline(always)]
            pub const fn new(ptr: *mut T) -> Self { Self(ptr) }

            #[inline(always)]
            pub const fn id(&self) -> $IdType { ID }

            #[inline(always)]
            pub const fn get(&self) -> &'static T {
                unsafe { &*self.0 }
            }

            #[inline(always)]
            pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
                unsafe { f(&mut *self.0) }
            }

            #[inline(always)]
            pub fn set(&self) -> &'static mut T {
                unsafe { &mut *self.0 }
            }
        }

        /// Pointer table holding `M` heterogeneous static entries with dynamic lookup.
        #[allow(dead_code)]
        #[repr(transparent)]
        pub struct Book<const M: usize>(pub [*const (); M]);

        unsafe impl<const M: usize> core::marker::Sync for Book<M> {}
        unsafe impl<const M: usize> core::marker::Send for Book<M> {}

        #[allow(dead_code)]
        impl<const M: usize> Book<M> {
            #[inline(always)]
            pub const fn new(entries: [*const (); M]) -> Self { Self(entries) }

            #[inline(always)]
            pub fn list<T: 'static>(&self) -> impl Iterator<Item = &'static T> + '_ {
                let target = core::any::TypeId::of::<T>();
                self.0.iter().enumerate().filter_map(move |(idx, &ptr)| {
                    TYPES.get(idx).and_then(|&type_id| {
                        (type_id == target).then(|| unsafe { &*(ptr as *const T) })
                    })
                })
            }

            #[inline(always)]
            pub fn list_mut<T: 'static>(&self) -> impl Iterator<Item = &'static mut T> + '_ {
                let target = core::any::TypeId::of::<T>();
                self.0.iter().enumerate().filter_map(move |(idx, &ptr)| {
                    TYPES.get(idx).and_then(|&type_id| {
                        (type_id == target).then(|| unsafe { &mut *(ptr as *mut T) })
                    })
                })
            }

            #[inline(always)]
            pub fn get<T: 'static>(&self, id: $IdType) -> Option<&'static T> {
                let idx = id as usize;
                TYPES.get(idx).and_then(|&type_id| {
                    (type_id == core::any::TypeId::of::<T>())
                        .then(|| unsafe { &*(self.0[idx] as *const T) })
                })
            }

            #[inline(always)]
            pub unsafe fn get_unchecked<T: 'static>(&self, id: $IdType) -> &'static T {
                unsafe { &*(*self.0.get_unchecked(id as usize) as *const T) }
            }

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

        #[allow(dead_code)]
        impl Book<N> {
            $(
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
        #[allow(non_snake_case, dead_code)]
        $vis mod $BookName {
            use super::*;

            $crate::dbook!(@core $IdType, $( $name : $Type = $InitType { $( $f_name : $f_val ),* } ),* );

            pub static INSTANCE: Book<N> = Book::new([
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

#[cfg(feature = "example")]
#[doc(hidden)]
pub mod example {
    #[derive(Debug, PartialEq)]
    pub struct Health {
        pub val: u32,
    }

    #[derive(Debug, PartialEq)]
    pub struct Mana {
        pub val: u32,
    }

    crate::dbook! {
        pub GameBook: u8 {
            health: Health = Health { val: 100 },
            mana: Mana = Mana { val: 50 },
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

        let retrieved_health = GameBook.get::<Health>(GameBook::Ids::health as u8);
        let retrieved_mana = GameBook.get_mut::<Mana>(GameBook::Ids::mana as u8);

        let mana_val = retrieved_mana.map(|m| {
            m.val += 1;
            m.val
        });

        black_box((sum, retrieved_health, mana_val));
    }

    #[cfg(feature = "clock")]
    pub fn clock() {
        crate::trace::clock::start(run);
    }
}

/// Unit tests and compile-time checks for the dynamic book.
#[cfg(test)]
mod tests {
    #[derive(Debug, PartialEq, Clone, Copy)]
    struct Position {
        x: i32,
        y: i32,
    }

    #[derive(Debug, PartialEq, Clone, Copy)]
    struct Velocity {
        dx: i32,
        dy: i32,
    }

    // Usando crate::dbook! para evitar warnings de importação
    crate::dbook! {
        TestBook: u8 {
            pos: Position = Position { x: 10, y: 20 },
            vel: Velocity = Velocity { dx: 1, dy: -1 },
        }
    }

    crate::dbook! {
        InlineBook: u16 {
            alpha: Position = Position { x: 0, y: 0 },
            beta: Velocity = Velocity { dx: 5, dy: 5 }
        }
    }

    #[test]
    fn test_ref_access() {
        let pos_ref = TestBook.pos();
        assert_eq!(pos_ref.id(), TestBook::Ids::pos as u8);
        assert_eq!(pos_ref.get(), &Position { x: 10, y: 20 });

        pos_ref.with_mut(|p| p.x += 5);
        assert_eq!(pos_ref.get(), &Position { x: 15, y: 20 });

        let p_mut = pos_ref.set();
        p_mut.y += 10;
        assert_eq!(pos_ref.get(), &Position { x: 15, y: 30 });

        pos_ref.with_mut(|p| *p = Position { x: 10, y: 20 });
    }

    #[test]
    fn test_book_get() {
        assert!(TestBook.get::<Position>(TestBook::Ids::pos as u8).is_some());
        assert!(TestBook.get::<Velocity>(TestBook::Ids::vel as u8).is_some());

        assert!(TestBook.get::<Velocity>(TestBook::Ids::pos as u8).is_none());
        assert!(TestBook.get::<Position>(TestBook::Ids::vel as u8).is_none());

        assert!(TestBook.get::<Position>(99).is_none());
    }

    #[test]
    fn test_book_get_mut() {
        if let Some(v) = TestBook.get_mut::<Velocity>(TestBook::Ids::vel as u8) {
            v.dx = 100;
        }
        assert_eq!(
            TestBook
                .get::<Velocity>(TestBook::Ids::vel as u8)
                .unwrap()
                .dx,
            100
        );

        if let Some(v) = TestBook.get_mut::<Velocity>(TestBook::Ids::vel as u8) {
            v.dx = 1;
        }
    }

    #[test]
    fn test_book_get_unchecked() {
        let pos = unsafe { TestBook.get_unchecked::<Position>(TestBook::Ids::pos as u8) };
        assert_eq!(pos.x, 10);
    }

    #[test]
    fn test_book_list() {
        let mut pos_count = 0;
        for p in TestBook.list::<Position>() {
            assert_eq!(p.x, 10);
            pos_count += 1;
        }
        assert_eq!(pos_count, 1);

        let mut vel_count = 0;
        for v in TestBook.list::<Velocity>() {
            assert_eq!(v.dx, 1);
            vel_count += 1;
        }
        assert_eq!(vel_count, 1);
    }

    #[test]
    fn test_inline_book() {
        assert!(InlineBook.get::<Position>(0).is_some());
        assert!(InlineBook.get::<Velocity>(1).is_some());
        assert!(InlineBook.get::<Position>(1).is_none());
    }
}

/// Kani bounded model-checking harnesses verifying the dynamic book invariants.
#[cfg(kani)]
mod verification {
    #[derive(Debug, PartialEq)]
    struct A {
        val: u32,
    }
    #[derive(Debug, PartialEq)]
    struct B {
        val: u32,
    }

    dbook! {
        KaniBook: u8 {
            a: A = A { val: 1 },
            b: B = B { val: 2 },
        }
    }

    #[kani::proof]
    fn check_get_bounds() {
        let id: u8 = kani::any();
        let res = KaniBook.get::<A>(id);
        if id == 0 {
            assert!(res.is_some());
        } else {
            assert!(res.is_none());
        }
    }

    #[kani::proof]
    fn check_get_types() {
        let id: u8 = kani::any();
        kani::assume(id == 0);

        let res_a = KaniBook.get::<A>(id);
        let res_b = KaniBook.get::<B>(id);

        assert!(res_a.is_some());
        assert!(res_b.is_none());
    }

    #[kani::proof]
    fn check_get_mut_bounds() {
        let id: u8 = kani::any();
        let res = KaniBook.get_mut::<B>(id);
        if id == 1 {
            assert!(res.is_some());
        } else {
            assert!(res.is_none());
        }
    }
}

/// Fuzz entry point for the dynamic book lookups.
#[cfg(feature = "fuzz")]
#[doc(hidden)]
pub mod fuzz {
    use core::hint::black_box;

    #[derive(Debug, PartialEq)]
    struct FuzzA {
        val: u32,
    }
    #[derive(Debug, PartialEq)]
    struct FuzzB {
        val: u32,
    }

    dbook! {
        FuzzBook: u8 {
            a: FuzzA = FuzzA { val: 1 },
            b: FuzzB = FuzzB { val: 2 },
        }
    }

    #[inline(always)]
    pub fn run(data: &[u8]) {
        if let [id, ..] = data {
            let id = *id;
            let res_a = FuzzBook.get::<FuzzA>(id);
            let res_b = FuzzBook.get::<FuzzB>(id);
            let res_mut_a = FuzzBook.get_mut::<FuzzA>(id);
            let res_mut_b = FuzzBook.get_mut::<FuzzB>(id);

            if id == 0 {
                assert!(res_a.is_some());
                assert!(res_b.is_none());
                assert!(res_mut_a.is_some());
                assert!(res_mut_b.is_none());
            } else if id == 1 {
                assert!(res_a.is_none());
                assert!(res_b.is_some());
                assert!(res_mut_a.is_none());
                assert!(res_mut_b.is_some());
            } else {
                assert!(res_a.is_none());
                assert!(res_b.is_none());
                assert!(res_mut_a.is_none());
                assert!(res_mut_b.is_none());
            }

            black_box((res_a, res_b, res_mut_a, res_mut_b));
        }
    }
}

/// Throughput benchmarks over dynamic book lookups for the nightly `libtest` harness.
#[cfg(all(test, feature = "bench"))]
mod benches {
    extern crate test;
    use core::hint::black_box;
    use test::Bencher;

    #[derive(Debug, PartialEq)]
    struct BenchA {
        val: u32,
    }
    #[derive(Debug, PartialEq)]
    struct BenchB {
        val: u32,
    }

    dbook! {
        BenchBook: u8 {
            a: BenchA = BenchA { val: 1 },
            b: BenchB = BenchB { val: 2 },
        }
    }

    #[bench]
    fn bench_get_hit(b: &mut Bencher) {
        let ids = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        b.iter(|| {
            let mut sum = 0;
            for &id in &ids {
                if let Some(v) = BenchBook.get::<BenchA>(black_box(id)) {
                    sum += v.val;
                }
            }
            black_box(sum);
        });
    }

    #[bench]
    fn bench_get_mut(b: &mut Bencher) {
        b.iter(|| {
            if let Some(v) = BenchBook.get_mut::<BenchB>(black_box(1)) {
                v.val += 1;
            }
        });
    }

    #[bench]
    fn bench_ref_get(b: &mut Bencher) {
        let r = BenchBook.a();
        b.iter(|| {
            black_box(r.get().val);
        });
    }

    #[bench]
    fn bench_list(b: &mut Bencher) {
        b.iter(|| {
            let sum: u32 = BenchBook.list::<BenchA>().map(|v| v.val).sum();
            black_box(sum);
        });
    }
}
