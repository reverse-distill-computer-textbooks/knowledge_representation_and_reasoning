import sys
def closure(edges):
    r=[(1<<i)|v for i,v in enumerate(edges)]
    for k in range(3):
        for i in range(3):
            if r[i]>>k&1: r[i]|=r[k]
    return r
def realize(r, facts):
    return sum(1<<j for j in range(3) if any(facts>>i&1 and r[i]>>j&1 for i in range(3)))
def test():
    for mask in range(512):
        e=[(mask>>(3*i))&7 for i in range(3)]
        r=closure(e)
        for f in range(8):
            seen={i for i in range(3) if f>>i&1}
            for _ in range(3):
                seen |= {j for i in seen for j in range(3) if e[i]>>j&1}
            assert realize(r,f)==sum(1<<i for i in seen)
if __name__=="__main__":
    if "--test" in sys.argv: test()
    else: print(f"entailed types: {realize(closure([2,4,2]),1):03b}")
