fn fit(x: [i32; 3], y: [i32; 3], lam: i32) -> f64 {
    let cross: i32 = x.iter().zip(y).map(|(a,b)| a*b).sum();
    let energy: i32 = x.iter().map(|v| v*v).sum();
    f64::from(cross)/f64::from(energy+lam)
}

fn triple(i: i32) -> [i32; 3] {
    [i/25-2,i/5%5-2,i%5-2]
}

fn tests() {
    let mut n=0;
    for i in 0..125 {
        let x=triple(i);
        for j in 0..125 {
            let y=triple(j);
            for lam in [1,2,4] {
                let b=fit(x,y,lam);
                let objective=|t: f64| {
                    x.iter().zip(y).map(|(&v,u)| (f64::from(u)-t*f64::from(v)).powi(2))
                        .sum::<f64>()+f64::from(lam)*t*t
                };
                let (mut lo,mut hi)=(-20.0,20.0);
                for _ in 0..60 {
                    let (l,r)=((2.0*lo+hi)/3.0,(lo+2.0*hi)/3.0);
                    if objective(l)<objective(r) {hi=r;} else {lo=l;}
                }
                assert!((b-(lo+hi)/2.0).abs()<1e-6);
                n+=1;
            }
        }
    }
    println!("passed {n} objective comparisons");
}

fn main() {
    if std::env::args().any(|a| a=="--test") {
        tests();
    } else {
        for lam in [0,2,6] {
            println!("lambda={lam} slope={:.6}",fit([-1,0,1],[-3,0,3],lam));
        }
    }
}
