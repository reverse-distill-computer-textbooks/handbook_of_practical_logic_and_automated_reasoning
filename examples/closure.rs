type Term = (&'static str, &'static [usize]);

const TERMS: &[Term] = &[
    ("north", &[]), ("south", &[]),
    ("normalize", &[0]), ("normalize", &[1]),
    ("pair", &[2, 0]), ("pair", &[3, 1]),
    ("archive", &[2]), ("archive", &[3]), ("archive", &[]),
];

fn close(terms: &[Term], equations: &[(usize, usize)]) -> Vec<usize> {
    use std::collections::HashMap;
    fn root(p: &mut [usize], mut x: usize) -> usize {
        while x != p[x] {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    fn merge(p: &mut [usize], a: usize, b: usize) -> bool {
        let (x, y) = (root(p, a), root(p, b));
        if x == y { return false; }
        p[x.max(y)] = x.min(y);
        true
    }

    assert!(terms.iter().enumerate().all(|(i, (_, args))|
        args.iter().all(|&arg| arg < i)));
    let mut p: Vec<_> = (0..terms.len()).collect();
    for &(a, b) in equations {
        assert!(a < p.len() && b < p.len());
        merge(&mut p, a, b);
    }

    loop {
        let mut seen = HashMap::new();
        let mut changed = false;
        for (i, &(symbol, args)) in terms.iter().enumerate() {
            let key = (symbol, args.iter().map(|&j| root(&mut p, j)).collect::<Vec<_>>());
            if let Some(k) = seen.insert(key, i) {
                changed |= merge(&mut p, i, k);
            }
        }
        if !changed { return (0..terms.len()).map(|i| root(&mut p, i)).collect(); }
    }
}

fn main() {
    let p = close(TERMS, &[(0, 1)]);
    println!("pair outputs equal: {}", p[4] == p[5]);
    let p = close(TERMS, &[(2, 3)]);
    println!("equal outputs imply equal inputs: {}", p[0] == p[1]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forward_not_backward() {
        for mask in 0..16u8 {
            let candidates = [(0, 1), (2, 3), (4, 5), (6, 7)];
            let eq: Vec<_> = candidates.into_iter().enumerate()
                .filter_map(|(i, pair)| (mask & (1 << i) != 0).then_some(pair)).collect();
            let p = close(TERMS, &eq);
            assert_eq!(p[0] == p[1], mask & 1 != 0);
            assert_eq!(p[2] == p[3], mask & 3 != 0);
            assert_eq!(p[4] == p[5], mask & 5 != 0);
            assert_eq!(p[6] == p[7], mask & 11 != 0);
            assert_ne!(p[6], p[8]);
        }
    }
    #[test]
    fn merges_that_run_against_scan_order() {
        let terms: &[Term] = &[("x", &[]), ("y", &[]), ("a", &[]), ("b", &[]),
            ("early", &[2]), ("early", &[3]), ("late", &[0]), ("late", &[1])];
        let p = close(terms, &[(2, 6), (3, 7), (0, 1)]);
        assert_eq!(p[4], p[5]);
    }
}
