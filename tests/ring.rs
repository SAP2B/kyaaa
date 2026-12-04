use kyaaa::prelude::*;
use std::sync::Arc;
use std::thread;

page!(
    align(64) struct Game {
        id: Str<64>,
        name: Str<64>,
    }

    align(64) struct User {
        id: Str<64>,
        name: Str<64>,
    }
);

dbook!(
    pub HLIST {
        nier: Game = Game {
            id: Str::from_str("023456789012345678901234"),
            name: Str::from_str("NieR Automata"),
        },
        sap: User = User {
            id: Str::from_str("223456789012345678901234"),
            name: Str::from_str("SAP2B HFT"),
        },
        admin: User = User {
            id: Str::from_str("423456789012345678901234"),
            name: Str::from_str("admin"),
        },
        zelda: Game = Game {
            id: Str::from_str("323456789012345678901234"),
            name: Str::from_str("LOL"),
        },
    }
);

#[test]
fn spsc_push_peek_advance_eat_and_full() {
    let ring: Spsc<u32, 4> = Spsc::new();
    let (mut p, mut c) = ring.split();

    assert!(c.peek().is_none());
    assert!(p.push(10));
    assert!(p.push(20));
    assert!(p.push(30));
    assert!(p.push(40));
    assert!(!p.push(50));

    assert_eq!(*c.peek().unwrap(), 10);
    c.advance();
    assert_eq!(*c.peek().unwrap(), 20);
    c.advance();

    let mut sum = 0u32;
    assert!(c.eat(|&v| sum += v));
    assert!(c.eat(|&v| sum += v));
    assert!(!c.eat(|&v| sum += v));
    assert_eq!(sum, 70);
    assert!(c.peek().is_none());

    assert!(p.push(99));
    assert!(c.eat(|&v| sum += v));
    assert_eq!(sum, 169);
}

#[test]
fn spsc_reserve_commit_and_wrap() {
    let ring: Spsc<u32, 8> = Spsc::new();
    let (mut p, mut c) = ring.split();

    for i in 0..32u32 {
        let slot = p.reserve().unwrap();
        slot.write(i * 10);
        p.commit();

        let mut got = 0u32;
        assert!(c.eat(|&v| got = v));
        assert_eq!(got, i * 10);
    }
}

#[test]
fn spsc_tuple_update_with_page_entities() {
    let ring: Spsc<(u8, u8), 16> = Spsc::new();
    let (mut p, mut c) = ring.split();

    assert!(p.push((HLIST.nier().id(), HLIST.zelda().id())));

    let mut seen_game_id = false;
    assert!(c.update(|entity_id, other_id| {
        assert_eq!(entity_id, HLIST.nier().id());
        assert_eq!(other_id, HLIST.zelda().id());
        let g = HLIST.get::<Game>(entity_id).unwrap();
        seen_game_id = g.id.as_str() == "023456789012345678901234";
    }));
    assert!(seen_game_id);
}

#[test]
fn spsc_cross_thread_producer_consumer() {
    const TOTAL: usize = 50_000;

    let ring = Arc::new(Spsc::<(u8, u8), 64>::new());
    let p_ring = Arc::clone(&ring);
    let c_ring = Arc::clone(&ring);

    let producer_thread = thread::spawn(move || {
        let (mut p, _c) = p_ring.split();
        let nier_id = HLIST.nier().id();
        let zelda_id = HLIST.zelda().id();

        let mut sent = 0usize;
        while sent < TOTAL {
            let pair = if sent % 2 == 0 {
                (nier_id, zelda_id)
            } else {
                (zelda_id, nier_id)
            };

            if p.push(pair) {
                sent += 1;
            } else {
                thread::yield_now();
            }
        }
    });

    let consumer_thread = thread::spawn(move || {
        let (_p, mut c) = c_ring.split();
        let nier_id = HLIST.nier().id();
        let zelda_id = HLIST.zelda().id();

        let mut received = 0usize;
        let mut nier_first = 0usize;
        let mut zelda_first = 0usize;

        while received < TOTAL {
            let consumed = c.update(|first_id, second_id| {
                if received % 2 == 0 {
                    assert_eq!(first_id, nier_id);
                    assert_eq!(second_id, zelda_id);
                    nier_first += 1;
                } else {
                    assert_eq!(first_id, zelda_id);
                    assert_eq!(second_id, nier_id);
                    zelda_first += 1;
                }
                received += 1;
            });

            if !consumed {
                thread::yield_now();
            }
        }

        (received, nier_first, zelda_first)
    });

    producer_thread.join().unwrap();
    let (received, nier_first, zelda_first) = consumer_thread.join().unwrap();

    assert_eq!(received, TOTAL);
    assert_eq!(nier_first, TOTAL / 2);
    assert_eq!(zelda_first, TOTAL / 2);
}

#[test]
fn spsc_cross_thread_reserve_commit_stream() {
    const TOTAL: u32 = 20_000;

    let ring = Arc::new(Spsc::<u32, 32>::new());
    let p_ring = Arc::clone(&ring);
    let c_ring = Arc::clone(&ring);

    let prod = thread::spawn(move || {
        let (mut p, _) = p_ring.split();
        let mut n = 0u32;
        while n < TOTAL {
            if let Some(slot) = p.reserve() {
                slot.write(n);
                p.commit();
                n += 1;
            } else {
                thread::yield_now();
            }
        }
    });

    let cons = thread::spawn(move || {
        let (_, mut c) = c_ring.split();
        let mut expected = 0u32;
        let mut sum = 0u64;

        while expected < TOTAL {
            let ok = c.eat(|&val| {
                assert_eq!(val, expected);
                sum += val as u64;
                expected += 1;
            });
            if !ok {
                thread::yield_now();
            }
        }

        sum
    });

    prod.join().unwrap();
    let total_sum = cons.join().unwrap();
    let expected_sum = (TOTAL as u64) * ((TOTAL as u64) - 1) / 2;
    assert_eq!(total_sum, expected_sum);
}

#[test]
fn sspsc_single_thread_only() {
    let mut q: Sspsc<u32, 8> = Sspsc::new();
    assert!(q.is_empty());
    assert!(!q.is_full());
    assert_eq!(q.len(), 0);
    assert!(q.peek().is_none());

    for i in 0..8u32 {
        assert!(q.push(i * 100));
    }
    assert!(q.is_full());
    assert!(!q.push(999));

    assert_eq!(*q.peek().unwrap(), 0);
    q.advance();
    assert_eq!(q.len(), 7);

    let mut acc = 0u32;
    while q.eat(|&v| acc += v) {}
    assert_eq!(acc, 100 + 200 + 300 + 400 + 500 + 600 + 700);
    assert!(q.is_empty());
    assert_eq!(q.len(), 0);

    let slot = q.reserve().unwrap();
    slot.write(777);
    q.commit();
    assert_eq!(q.len(), 1);
    assert_eq!(*q.peek().unwrap(), 777);
}

#[test]
fn spsc_capacity_one_and_two_cross_thread() {
    const TOTAL: u32 = 30_000;

    let ring1 = Arc::new(Spsc::<u32, 1>::new());
    let p_r1 = Arc::clone(&ring1);
    let c_r1 = Arc::clone(&ring1);

    let p1 = thread::spawn(move || {
        let (mut p, _) = p_r1.split();
        let mut i = 0u32;
        while i < TOTAL {
            if p.push(i ^ 0xA5A5_5A5A) {
                i += 1;
            } else {
                thread::yield_now();
            }
        }
    });

    let c1 = thread::spawn(move || {
        let (_, mut c) = c_r1.split();
        let mut i = 0u32;
        while i < TOTAL {
            let mut matched = false;
            if c.eat(|&v| {
                assert_eq!(v, i ^ 0xA5A5_5A5A);
                matched = true;
            }) {
                assert!(matched);
                i += 1;
            } else {
                thread::yield_now();
            }
        }
    });

    p1.join().unwrap();
    c1.join().unwrap();

    let ring2 = Arc::new(Spsc::<(u16, u32), 2>::new());
    let p_r2 = Arc::clone(&ring2);
    let c_r2 = Arc::clone(&ring2);

    let p2 = thread::spawn(move || {
        let (mut p, _) = p_r2.split();
        let mut i = 0u32;
        while i < TOTAL {
            if p.push(((i & 0xFFFF) as u16, i.wrapping_mul(7))) {
                i += 1;
            } else {
                thread::yield_now();
            }
        }
    });

    let c2 = thread::spawn(move || {
        let (_, mut c) = c_r2.split();
        let mut i = 0u32;
        while i < TOTAL {
            let mut ok = false;
            if c.update(|lo, hi| {
                assert_eq!(lo, (i & 0xFFFF) as u16);
                assert_eq!(hi, i.wrapping_mul(7));
                ok = true;
            }) {
                assert!(ok);
                i += 1;
            } else {
                thread::yield_now();
            }
        }
    });

    p2.join().unwrap();
    c2.join().unwrap();
}

#[test]
fn spsc_burst_fill_drain_and_drop_publishes_head() {
    const ROUNDS: usize = 4_000;
    const CAP: usize = 8;

    let ring = Arc::new(Spsc::<u64, CAP>::new());
    let p_ring = Arc::clone(&ring);
    let c_ring = Arc::clone(&ring);

    let prod = thread::spawn(move || {
        let (mut p, _) = p_ring.split();
        let mut seq = 0u64;

        for r in 0..ROUNDS {
            let burst = (r % CAP) + 1;
            let mut sent = 0usize;
            while sent < burst {
                let val = seq.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if p.push(val) {
                    seq += 1;
                    sent += 1;
                } else {
                    thread::yield_now();
                }
            }
            if r % 17 == 0 {
                thread::yield_now();
            }
        }
    });

    let cons = thread::spawn(move || {
        let (_, mut c) = c_ring.split();
        let mut seq = 0u64;
        let target: u64 = (0..ROUNDS).map(|r| ((r % CAP) + 1) as u64).sum();

        while seq < target {
            let mut checked = false;
            if c.eat(|&v| {
                assert_eq!(v, seq.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                checked = true;
            }) {
                assert!(checked);
                seq += 1;
            } else {
                thread::yield_now();
            }
        }
    });

    prod.join().unwrap();
    cons.join().unwrap();
    assert_eq!(
        ring.head.0.load(core::sync::atomic::Ordering::Acquire),
        target_u64(ROUNDS, CAP)
    );
}

fn target_u64(rounds: usize, cap: usize) -> usize {
    (0..rounds).map(|r| (r % cap) + 1).sum()
}

#[test]
fn spsc_mixed_peek_advance_and_reserve_commit_stress() {
    const TOTAL: u32 = 40_000;

    let ring = Arc::new(Spsc::<(u32, u8), 16>::new());
    let p_ring = Arc::clone(&ring);
    let c_ring = Arc::clone(&ring);

    let prod = thread::spawn(move || {
        let (mut p, _) = p_ring.split();
        let mut i = 0u32;
        while i < TOTAL {
            let item = (i, (i % 251) as u8);
            if i % 3 == 0 {
                if p.push(item) {
                    i += 1;
                } else {
                    thread::yield_now();
                }
            } else if let Some(slot) = p.reserve() {
                slot.write(item);
                p.commit();
                i += 1;
            } else {
                thread::yield_now();
            }
        }
    });

    let cons = thread::spawn(move || {
        let (_, mut c) = c_ring.split();
        let mut expected = 0u32;

        while expected < TOTAL {
            if expected % 4 == 0 {
                if let Some(item) = c.peek() {
                    assert_eq!(item.0, expected);
                    assert_eq!(item.1, (expected % 251) as u8);
                    c.advance();
                    expected += 1;
                } else {
                    thread::yield_now();
                }
            } else {
                let mut ok = false;
                if c.eat(|v| {
                    assert_eq!(v.0, expected);
                    assert_eq!(v.1, (expected % 251) as u8);
                    ok = true;
                }) {
                    assert!(ok);
                    expected += 1;
                } else {
                    thread::yield_now();
                }
            }
        }
    });

    prod.join().unwrap();
    cons.join().unwrap();
}

#[test]
fn sspsc_repeated_wrap_and_partial_consumption() {
    let mut q: Sspsc<(u8, u64), 4> = Sspsc::new();
    let mut seq = 0u64;
    let mut expected_left = 0usize;

    for cycle in 0..500u64 {
        let to_push = ((cycle % 4) + 1) as usize;
        while expected_left + to_push > 4 {
            assert!(q.eat(|_| {}));
            expected_left -= 1;
        }

        for _ in 0..to_push {
            assert!(q.push(((seq & 0xFF) as u8, seq * 13)));
            seq += 1;
        }
        expected_left += to_push;
        assert_eq!(q.len(), expected_left);

        let to_pop = to_push / 2;
        for _ in 0..to_pop {
            assert!(q.peek().is_some());
            q.advance();
            expected_left -= 1;
        }
        assert_eq!(q.len(), expected_left);
    }

    let mut drained = 0usize;
    while q.eat(|_| drained += 1) {}
    assert_eq!(drained, expected_left);
    assert_eq!(q.len(), 0);
    assert!(q.is_empty());
}
