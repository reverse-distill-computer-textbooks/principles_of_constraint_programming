//! Apt-inspired finite table propagation for paper-tile labels.
use std::collections::VecDeque;

fn propagate(mut ds: [u8; 4], reverse: bool) -> [u8; 4] {
    let mut pending = VecDeque::from(if reverse {[1,0]} else {[0,1]});
    while let Some(rule) = pending.pop_front() {
        let mut supports = [0; 4];
        if rule == 0 {
            supports[3] = ds[3];
            for x in 0..3 {
                for y in 0..3 {
                    let b = (x < y) as u8;
                    let bits = [1 << x, 1 << y, 1 << b];
                    if (0..3).all(|i| ds[i] & bits[i] != 0) {
                        for i in 0..3 { supports[i] |= bits[i]; }
                    }
                }
            }
        } else {
            supports[0] = ds[0];
            supports[2] = ds[2];
            for y in 0..3 {
                for z in 0..3 {
                    if y != z && ds[1] & (1 << y) != 0 && ds[3] & (1 << z) != 0 {
                        supports[1] |= 1 << y;
                        supports[3] |= 1 << z;
                    }
                }
            }
        }
        if ds != supports {
            ds = supports;
            if !pending.contains(&(1 - rule)) {
                pending.push_back(1 - rule);
            }
        }
    }
    ds
}

fn oracle(ds: [u8; 4]) -> [u8; 4] {
    let mut out = [0; 4];
    for code in 0..27 {
        let (x,y,z) = (code % 3, (code / 3) % 3, code / 9);
        let bits = [1 << x, 1 << y, 1 << ((x < y) as u8), 1 << z];
        if y != z && (0..4).all(|i| ds[i] & bits[i] != 0) {
            for i in 0..4 { out[i] |= bits[i]; }
        }
    }
    out
}

fn checks() {
    for x in 0..8 {
        for y in 0..8 {
            for b in 0..4 {
                for z in 0..8 {
                let d = [x,y,b,z];
                assert_eq!(propagate(d, false), oracle(d), "{d:?}");
                assert_eq!(propagate(d, true), oracle(d), "{d:?}");
                }
            }
        }
    }
    println!("2048 domain cases; two fair orders and exhaustive oracle agree");
}

#[test]
fn both_orders() { checks(); }

fn main() {
    if std::env::args().any(|s| s == "--test") {
        checks();
    } else {
        let [x,y,b,z] = propagate([7,7,2,1], false);
        println!("Require X<Y: domain masks X={x}, Y={y}, B={b}, Z={z}");
    }
}
