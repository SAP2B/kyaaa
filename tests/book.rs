use kyaaa::prelude::*;

pub struct Alpha {
    pub code: u32,
    pub tag: u8,
}

pub struct Beta {
    pub code: u32,
    pub flag: bool,
}

sbook! {
    pub StaticBook => Alpha {
        first  = Alpha { code: 10, tag: 1 },
        second = Alpha { code: 20, tag: 2 },
        third  = Alpha { code: 30, tag: 3 },
    }
}

sbook! {
    pub StaticBookU16 : u16 => Alpha {
        a = Alpha { code: 100, tag: 7 },
        b = Alpha { code: 200, tag: 8 },
    }
}

dbook! {
    pub DynBook {
        x : Alpha = Alpha { code: 1, tag: 9 },
        y : Beta  = Beta  { code: 2, flag: false },
    }
}

dbook! {
    pub DynBookU16 : u16 {
        m : Alpha = Alpha { code: 50, tag: 4 },
    }
}

#[test]
fn test_sbook_ids_and_direct_access() {
    assert_eq!(StaticBook::N, 3);
    assert_eq!(StaticBook::first().id(), 0u8);
    assert_eq!(StaticBook::second().id(), 1u8);
    assert_eq!(StaticBook::third().id(), 2u8);

    assert_eq!(StaticBook::first().get().code, 10);
    assert_eq!(StaticBook::second().get().tag, 2);
    assert_eq!(StaticBook::third().get().code, 30);
}

#[test]
fn test_sbook_book_methods_and_custom_id_type() {
    assert_eq!(StaticBook.entries().len(), 3);
    assert_eq!(StaticBook.get(1).unwrap().code, 20);
    assert!(StaticBook.get(3).is_none());
    assert_eq!(StaticBook.get_unchecked(2).code, 30);

    assert_eq!(StaticBookU16::a().id(), 0u16);
    assert_eq!(StaticBookU16::b().id(), 1u16);
    assert_eq!(StaticBookU16.get(1).unwrap().code, 200);
    assert!(StaticBookU16.get(2).is_none());
}

#[test]
fn test_dbook_ref_set_and_get() {
    assert_eq!(DynBook.x().id(), 0u8);
    assert_eq!(DynBook.y().id(), 1u8);
    assert_eq!(DynBook.x().get().code, 1);
    assert_eq!(DynBook.y().get().flag, false);

    *DynBook.x().set() = Alpha { code: 999, tag: 88 };
    assert_eq!(DynBook.x().get().code, 999);
    assert_eq!(DynBook.x().get().tag, 88);

    DynBook.y().set().flag = true;
    DynBook.y().set().code = 777;
    assert_eq!(DynBook.y().get().flag, true);
    assert_eq!(DynBook.y().get().code, 777);
}

#[test]
fn test_dbook_typed_queries_and_iterators() {
    assert_eq!(
        DynBook.get::<Alpha>(0).unwrap().code,
        DynBook.x().get().code
    );
    assert!(DynBook.get::<Beta>(0).is_none());
    assert_eq!(DynBook.get::<Beta>(1).unwrap().flag, DynBook.y().get().flag);
    assert!(DynBook.get::<Alpha>(99).is_none());

    assert_eq!(
        DynBook.get_unchecked::<Alpha>(0).code,
        DynBook.x().get().code
    );

    let alphas: [u32; 1] = {
        let mut out = [0u32; 1];
        let mut it = DynBook.list::<Alpha>();
        out[0] = it.next().unwrap().code;
        assert!(it.next().is_none());
        out
    };
    assert_eq!(alphas[0], DynBook.x().get().code);

    for b in DynBook.list_mut::<Beta>() {
        b.code += 10;
    }
    assert_eq!(DynBook.y().get().code, 787);

    let local = dbook!(
        u16 =>
        p : Alpha = Alpha { code: 12, tag: 3 },
        q : Alpha = Alpha { code: 34, tag: 5 }
    );
    assert_eq!(local.p().id(), 0u16);
    assert_eq!(local.q().id(), 1u16);
    assert_eq!(local.get::<Alpha>(1).unwrap().code, 34);
    assert_eq!(DynBookU16.m().id(), 0u16);
}
