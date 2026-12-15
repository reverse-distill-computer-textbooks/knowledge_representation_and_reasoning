fn diagnose(mask:u8, observed:u8) -> Vec<u8> {
    let mut out = Vec::new();
    for relaxed in 0..8 {
        if (0..8u8).any(|v| {
            let expected=3 | (u8::from(v&3==3)<<2);
            v&mask==observed && (v^expected)&!relaxed==0
        }) && !out.iter().any(|&d| d&relaxed==d) { out.push(relaxed); }
    }
    out
}
fn main() {println!("minimal diagnosis masks: {:?}",diagnose(4,0));}
#[test]
fn exhaustive() {
    use std::collections::BTreeSet;
    for m in 0..8 { for o in 0..8 {
        let mut sets=BTreeSet::new();
        for v in 0..8u8 { if v&m!=o {continue;}
            let mut d=0;
            if v&1==0 {d+=1;}
            if v&2==0 {d+=2;}
            if (v&4!=0)!=(v&1!=0 && v&2!=0) {d+=4;}
            sets.insert(d);
        }
        let expect:Vec<_>=sets.iter().copied().filter(|&x| !sets.iter().any(|&y|y!=x && y&!x==0)).collect();
        assert_eq!(diagnose(m,o),expect);
    } }
    assert_eq!(diagnose(4,0),vec![1,2,4]);
}
