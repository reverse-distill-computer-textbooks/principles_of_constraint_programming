"""Apt-inspired finite table propagation for paper-tile labels."""
TABLES = [[(x,y,int(x<y)) for x in range(3) for y in range(3)],
          [(x,y) for x in range(3) for y in range(3) if x!=y]]
SCOPES = [(0,1,2),(1,3)]


def propagate(ds, reverse=False):
    ds = list(ds)
    pending = [1,0] if reverse else [0,1]
    while pending:
        i = pending.pop(0)
        scope = SCOPES[i]
        supports = [0]*len(scope)
        for row in TABLES[i]:
            if all(ds[v] & (1<<a) for v,a in zip(scope,row)):
                for j,a in enumerate(row):
                    supports[j] |= 1<<a
        changed = False
        for v,s in zip(scope,supports):
            if ds[v] != s:
                ds[v] = s
                changed = True
        if changed and (1-i) not in pending:
            pending.append(1-i)
    return tuple(ds)


def oracle(ds):
    out = [0,0,0,0]
    for x in range(3):
        for y in range(3):
            for z in range(3):
                bits = (1<<x, 1<<y, 1<<int(x<y), 1<<z)
                if y!=z and all(d & v for d,v in zip(ds,bits)):
                    for i,v in enumerate(bits):
                        out[i] |= v
    return tuple(out)


def checks():
    for x in range(8):
        for y in range(8):
            for flag in range(4):
                for z in range(8):
                    d = (x,y,flag,z)
                    assert propagate(d) == propagate(d, True) == oracle(d), d
    print("2048 domain cases; two fair orders and exhaustive oracle agree")


if __name__ == "__main__":
    import sys
    if "--test" in sys.argv[1:]:
        checks()
    else:
        x,y,b,z = propagate((7,7,2,1))
        print(f"Require X<Y: domain masks X={x}, Y={y}, B={b}, Z={z}")
