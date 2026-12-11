#[macro_export]
macro_rules! page {
    ($(
        $vis:vis align($align:expr) struct $name:ident {
            $( $field_name:ident : $field_type:ty ),* $(,)?
        }
    )*) => {
        $(
            #[repr(C, align($align))]
            #[derive(Debug, Clone, Copy, PartialEq)]
            $vis struct $name {
                $( pub $field_name: $field_type, )*
            }

            const _: () = {
                let declared_align = $align;
                let struct_size = core::mem::size_of::<$name>();
                let fields_size = 0 $( + core::mem::size_of::<$field_type>() )*;

                assert!(
                    fields_size % declared_align == 0,
                    concat!("Alignment mismatch in struct `", stringify!($name), "`!")
                );

                assert!(
                    fields_size == struct_size,
                    concat!("Struct `", stringify!($name), "` has internal/tail padding!")
                );
            };

            #[allow(dead_code)]
            impl $name {
                /// Reinterprets the struct as a fixed-size byte array.
                #[inline(always)]
                pub const fn as_bytes(&self) -> &[u8; core::mem::size_of::<Self>()] {
                    unsafe {
                        &*(self as *const Self as *const [u8; core::mem::size_of::<Self>()])
                    }
                }

                /// Reinterprets a fixed-size byte array as a reference to the struct.
                #[inline(always)]
                pub const fn from_bytes(bytes: &[u8; core::mem::size_of::<Self>()]) -> &Self {
                    unsafe { &*(bytes.as_ptr() as *const Self) }
                }

                $(
                    #[inline(always)]
                    pub fn $field_name<V: $crate::Assign<$field_type>>(&mut self, new: V) -> &mut Self {
                        $crate::Assign::assign_to(new, &mut self.$field_name);
                        self
                    }
                )*
            }
        )*
    };
}

#[cfg(feature = "example")]
#[doc(hidden)]
pub mod example {
    crate::page! {
        pub align(4) struct Vec2 {
            x: u16,
            y: u16,
        }
    }

    #[inline(always)]
    pub fn black_box<T>(dummy: T) -> T {
        core::hint::black_box(dummy)
    }

    pub fn run() {
        let mut v = Vec2 { x: 10, y: 20 };
        v.x(black_box(100u16)).y(black_box(200u16));
        let bytes = v.as_bytes();
        let recovered = Vec2::from_bytes(bytes);
        black_box((v, bytes, recovered));
    }

    #[cfg(feature = "clock")]
    pub fn clock() {
        crate::trace::clock::start(run);
    }
}

#[cfg(test)]
mod tests {
    crate::page! {
        align(1) struct Byte1 { a: u8 }
        align(2) struct Short2 { a: u8, b: u8 }
        align(4) struct Int4 { a: u16, b: u16 }
        align(8) struct Long8 { a: u32, b: u32 }
        align(16) struct Huge16 { a: u64, b: u64 }
    }

    #[test]
    fn test_layout_guarantees() {
        assert_eq!(core::mem::size_of::<Byte1>(), 1);
        assert_eq!(core::mem::align_of::<Byte1>(), 1);
        assert_eq!(core::mem::size_of::<Short2>(), 2);
        assert_eq!(core::mem::size_of::<Int4>(), 4);
        assert_eq!(core::mem::size_of::<Long8>(), 8);
        assert_eq!(core::mem::size_of::<Huge16>(), 16);
    }

    #[test]
    fn test_to_from_bytes_roundtrip() {
        let b1 = Byte1 { a: 0xFF };
        assert_eq!(b1.as_bytes(), &[0xFF]);

        let l8 = Long8 {
            a: 0xDEADBEEF,
            b: 0xCAFEBABE,
        };
        assert_eq!(&l8, Long8::from_bytes(l8.as_bytes()));

        let h16 = Huge16 {
            a: u64::MAX,
            b: u64::MIN,
        };
        assert_eq!(&h16, Huge16::from_bytes(h16.as_bytes()));
    }

    #[test]
    fn test_builder_chaining() {
        let mut s2 = Short2 { a: 0, b: 0 };
        s2.a(42u8).b(100u8);
        assert_eq!(s2.a, 42);
        assert_eq!(s2.b, 100);
    }
}

#[cfg(kani)]
mod verification {
    crate::page! { align(4) struct KaniPacket { a: u16, b: u16 } }

    #[kani::proof]
    fn check_bytes_roundtrip() {
        let p = KaniPacket {
            a: kani::any(),
            b: kani::any(),
        };
        let bytes = p.as_bytes();
        let recovered = KaniPacket::from_bytes(bytes);
        assert_eq!(p, *recovered);
    }

    #[kani::proof]
    fn check_builder() {
        let mut p = KaniPacket { a: 0, b: 0 };
        let new_val: u16 = kani::any();
        p.a(new_val);
        assert_eq!(p.a, new_val);
    }
}

#[cfg(feature = "fuzz")]
#[doc(hidden)]
pub mod fuzz {
    crate::page! { align(4) struct FuzzPacket { x: u16, y: u16 } }

    #[inline(always)]
    pub fn fuzz_one(data: &[u8]) {
        if let [b0, b1, b2, b3, ..] = data {
            let arr = [*b0, *b1, *b2, *b3];
            let packet = FuzzPacket::from_bytes(&arr);
            let back = packet.as_bytes();
            assert_eq!(back, &arr);
            core::hint::black_box((packet, back));
        }
    }
}

#[cfg(all(test, feature = "bench"))]
mod benches {
    extern crate test;
    use test::Bencher;
    crate::page! { align(8) struct BenchPacket { a: u32, b: u32 } }

    #[bench]
    fn bench_as_bytes(b: &mut Bencher) {
        let p = BenchPacket { a: 1, b: 2 };
        b.iter(|| core::hint::black_box(p.as_bytes()));
    }
}
