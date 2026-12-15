import sys
def output(values):
    # Two buffers feed a third component, an AND gate; input signals are 1.
    return int(values&3==3)
def diagnose(obs_mask, obs_values):
    candidates=[]
    for relaxed in range(8):
        if any(v&obs_mask==obs_values and not ((v ^ (3 | output(v)<<2)) & ~relaxed)
               for v in range(8)):
            if not any(d&relaxed==d for d in candidates): candidates.append(relaxed)
    return candidates
def oracle(m,o):
    failures=set()
    for v in range(8):
        if v&m!=o: continue
        broken=(1 if not v&1 else 0)+(2 if not v&2 else 0)
        if bool(v&4)!=(bool(v&1) and bool(v&2)): broken+=4
        failures.add(broken)
    return sorted(x for x in failures if not any(y!=x and not y&~x for y in failures))
def test():
    for m in range(8):
        for o in range(8):
            assert diagnose(m,o)==oracle(m,o)
    assert diagnose(4,0)==[1,2,4]
if __name__=="__main__":
    if "--test" in sys.argv: test()
    else: print(f"minimal diagnosis masks: {diagnose(4,0)}")
