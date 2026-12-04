use kyaaa::prelude::*;

#[kani::proof]
fn verify_lambdas_fast() {
    let ha: i8 = kani::any();
    let hd: i8 = kani::any();
    let aa: i8 = kani::any();
    let ad: i8 = kani::any();
    let adv: i8 = kani::any();

    let step = 1_000_000i64;
    let m = compute_lambdas(
        IQ64::<8>::from_raw((ha as i64) * step),
        IQ64::<8>::from_raw((hd as i64) * step),
        IQ64::<8>::from_raw((aa as i64) * step),
        IQ64::<8>::from_raw((ad as i64) * step),
        IQ64::<8>::from_raw((adv as i64) * step),
        Str::<8>::EMPTY,
    );

    assert!(m.lambda_home.to_raw() >= 1);
    assert!(m.lambda_away.to_raw() >= 1);
}

#[kani::proof]
#[kani::unwind(8)]
fn verify_lambdas_sweep_fast() {
    let lh_b: u8 = kani::any();
    let la_b: u8 = kani::any();

    let lh = UQ64::<8>::from_raw((lh_b as u64) * 1_000_000);
    let la = UQ64::<8>::from_raw((la_b as u64) * 1_000_000);
    let rho = IQ64::<8>::from_raw(-10_000_000);

    let p = compute_match_probs(lh, la, rho, Str::<24>::EMPTY);
    let sum = p.p_home.to_raw() as u128 + p.p_draw.to_raw() as u128 + p.p_away.to_raw() as u128;

    assert!(sum > 0);
    assert!(sum <= 100_050_000);
    assert!(p.p_over_25.to_raw() <= UQ64::<8>::SCALE);
    assert!(p.p_btts.to_raw() <= UQ64::<8>::SCALE);
}

#[kani::proof]
fn verify_odds_and_overround_fast() {
    let p_b: u8 = kani::any();
    let m_b: u8 = kani::any();
    kani::assume(m_b >= 100);

    let prob = UQ64::<8>::from_raw((p_b as u64) * 400_000);
    let margin = UQ64::<8>::from_raw((m_b as u64) * 1_000_000);

    let odd = fair_odd_from_prob(prob, margin);
    if p_b == 0 {
        assert_eq!(odd.to_raw(), 0);
    } else {
        assert!(odd.to_raw() > 0);
    }
}
