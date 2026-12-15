fn closure(edges: [u8;3]) -> [u8;3] {
    let mut r = std::array::from_fn(|i| edges[i] | 1<<i);
    for k in 0..3 { for i in 0..3 { if r[i]>>k&1 != 0 { r[i] |= r[k]; } } }
    r
}
fn realize(r: [u8;3], facts: u8) -> u8 {
    (0..3).filter(|i| facts>>i&1 != 0).fold(0, |m,i| m | r[i])
}
fn main() { println!("entailed types: {:03b}", realize(closure([2,4,2]),1)); }
#[test]
fn exhaustive() {
    for mask in 0..512u16 {
        let e = std::array::from_fn(|i| ((mask>>(3*i))&7) as u8);
        for f in 0..8 {
            let mut seen = f;
            for _ in 0..3 { let old=seen; for (i,v) in e.iter().enumerate() { if old>>i&1!=0 {seen |= v;} } }
            assert_eq!(realize(closure(e),f),seen);
        }
    }
}
