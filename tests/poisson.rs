use kyaaa::prelude::*;

#[inline(always)]
fn abs_diff_u64(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { b - a }
}

#[test]
fn test_poisson_pmf_sum_and_mode() {
    let lambda = UQ64::parse_ascii(b"2.0");
    let mut dist = Poisson::new(lambda);

    let p0 = dist.prob;
    let p1 = dist.next();
    let p2 = dist.next();
    let p3 = dist.next();
    let p4 = dist.next();
    let p5 = dist.next();

    assert!(abs_diff_u64(p1.to_raw(), p2.to_raw()) <= 1);
    assert!(p2.to_raw() > p0.to_raw());
    assert!(p2.to_raw() > p3.to_raw());
    assert!(p3.to_raw() > p4.to_raw());
    assert!(p4.to_raw() > p5.to_raw());

    let mut sum = p0.to_raw() + p1.to_raw() + p2.to_raw() + p3.to_raw() + p4.to_raw() + p5.to_raw();
    let mut k = 6u64;
    while k <= 20 {
        sum += dist.next().to_raw();
        k += 1;
    }

    assert!(abs_diff_u64(sum, UQ64::<8>::ONE.to_raw()) <= 50);
}

#[test]
fn test_poisson_zero_lambda() {
    let mut dist = Poisson::new(UQ64::ZERO);
    assert_eq!(dist.k, 0);
    assert_eq!(dist.lambda, UQ64::ZERO);
    assert_eq!(dist.prob, UQ64::ONE);

    assert_eq!(dist.next(), UQ64::ZERO);
    assert_eq!(dist.k, 1);
    assert_eq!(dist.next(), UQ64::ZERO);
    assert_eq!(dist.k, 2);

    assert_eq!(Poisson::at(UQ64::ZERO, 0), UQ64::ONE);
    assert_eq!(Poisson::at(UQ64::ZERO, 1), UQ64::ZERO);
    assert_eq!(Poisson::at(UQ64::ZERO, 10), UQ64::ZERO);
}

#[test]
fn test_poisson_known_values_lambda_1_5() {
    let lambda = UQ64::parse_ascii(b"1.5");
    let mut dist = Poisson::new(lambda);

    assert!(abs_diff_u64(dist.prob.to_raw(), 22_313_016) <= 2);

    let p1 = dist.next();
    assert_eq!(dist.k, 1);
    assert!(abs_diff_u64(p1.to_raw(), 33_469_524) <= 2);

    let p2 = dist.next();
    assert_eq!(dist.k, 2);
    assert!(abs_diff_u64(p2.to_raw(), 25_102_143) <= 2);

    let p3 = dist.next();
    assert_eq!(dist.k, 3);
    assert!(abs_diff_u64(p3.to_raw(), 12_551_072) <= 2);

    let p4 = dist.next();
    assert_eq!(dist.k, 4);
    assert!(abs_diff_u64(p4.to_raw(), 4_706_652) <= 2);
}

#[test]
fn test_poisson_at_matches_sequential_next() {
    let lambda = UQ64::parse_ascii(b"2.35");
    let mut dist = Poisson::new(lambda);

    assert_eq!(Poisson::at(lambda, 0), dist.prob);

    let mut idx = 1u64;
    while idx <= 8 {
        let seq_val = dist.next();
        let direct_val = Poisson::at(lambda, idx);
        assert_eq!(seq_val, direct_val);
        idx += 1;
    }
}

#[test]
fn test_poisson_monotonic_decay_in_tail() {
    let lambda = UQ64::parse_ascii(b"3.0");
    let mut dist = Poisson::new(lambda);

    let mut prev = dist.prob;
    let mut k = 0u64;
    while k < 15 {
        let curr = dist.next();
        if k >= 3 {
            assert!(curr.to_raw() < prev.to_raw());
        }
        prev = curr;
        k += 1;
    }
}

#[test]
fn test_poisson_high_lambda_underflow() {
    let high_lambda = UQ64::from_integer(100);
    let mut dist = Poisson::new(high_lambda);

    assert_eq!(dist.prob, UQ64::ZERO);
    assert_eq!(dist.next(), UQ64::ZERO);
    assert_eq!(Poisson::at(high_lambda, 5), UQ64::ZERO);
}
