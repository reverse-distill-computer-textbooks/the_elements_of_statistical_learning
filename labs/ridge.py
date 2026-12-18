import sys
from itertools import product

def fit(x, y, lam):
    return sum(a*b for a,b in zip(x,y))/(sum(a*a for a in x)+lam)

def tests():
    n=0
    for x in product(range(-2,3),repeat=3):
        for y in product(range(-2,3),repeat=3):
            for lam in (1,2,4):
                b=fit(x,y,lam)
                def objective(t):
                    return sum((u-t*v)**2 for u,v in zip(y,x))+lam*t*t
                # Independent minimizer: compare objective values in a ternary search.
                lo,hi=-20.0,20.0
                for _ in range(60):
                    l,r=(2*lo+hi)/3,(lo+2*hi)/3
                    if objective(l)<objective(r):
                        hi=r
                    else:
                        lo=l
                assert abs(b-(lo+hi)/2)<1e-6
                n+=1
    print(f"passed {n} objective comparisons")

if __name__=="__main__":
    if "--test" in sys.argv:
        tests()
    else:
        for lam in (0,2,6):
            print(f"lambda={lam} slope={fit([-1,0,1],[-3,0,3],lam):.6f}")
