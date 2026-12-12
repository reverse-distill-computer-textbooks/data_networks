//! Offline progressive filling with fixed flow paths.
fn fill(links: &[Vec<bool>], caps: &[f64]) -> Result<Vec<f64>, &'static str> {
    if links.is_empty() || links.len()!=caps.len() || links[0].is_empty() {
        return Err("need at least one link and flow");
    }
    let n=links[0].len();
    if links.iter().any(|r| r.len()!=n) || caps.iter().any(|c| !c.is_finite() || *c<0.) {
        return Err("invalid incidence or capacity");
    }
    if (0..n).any(|i| !links.iter().any(|r| r[i])) {return Err("unconstrained flow");}
    let mut live=vec![true;n];
    let mut rate=vec![0.;n];
    while live.iter().any(|&a| a) {
        let mut best=(f64::INFINITY,0);
        for (j,(row,&cap)) in links.iter().zip(caps).enumerate() {
            let count=(0..n).filter(|&i| row[i] && live[i]).count();
            if count==0 {continue;}
            let used=(0..n).filter(|&i| row[i]).map(|i|rate[i]).sum::<f64>();
            let step=(cap-used).max(0.) / count as f64;
            if step<best.0 {best=(step,j);}
        }
        for i in 0..n {
            if live[i] {
                rate[i]+=best.0;
                if links[best.1][i] {live[i]=false;}
            }
        }
    }
    Ok(rate)
}

fn main() {
    let links=[vec![true,true,false],vec![false,true,true]];
    for caps in [[4.,6.],[0.,6.]] {
        let fields:Vec<_>=fill(&links,&caps).unwrap().iter().map(|x|format!("{x:.6}")).collect();
        println!("rates {}",fields.join(", "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhaustive_grid() {
        let mut checks=0;
        for a in 1..8 { for b in 1..8 {
            if a|b !=7 {continue;}
            let links=[a,b].map(|m| (0..3).map(|i| m & (1<<i)!=0).collect::<Vec<_>>());
            for c in 0..3 { for d in 0..3 {
                let mut best=[-1;3];
                let bound=6*c.max(d);
                for x in 0..=bound { for y in 0..=bound { for z in 0..=bound {
                    let mut v=[x,y,z];
                    let cost=|m:i32| (0..3).filter(|i| m & (1<<i)!=0).map(|i|v[i]).sum::<i32>();
                    if cost(a)<=6*c && cost(b)<=6*d {v.sort();best=best.max(v);}
                }}}
                let mut got=fill(&links,&[c as f64,d as f64]).unwrap();
                for (row,cap) in links.iter().zip([c,d]) {
                    let used: f64=row.iter().zip(&got).filter(|(on,_)| **on).map(|(_,x)|*x).sum();
                    assert!(used <= cap as f64+1e-10);
                }
                got.sort_by(f64::total_cmp);
                for (x,y) in got.iter().zip(best) {assert!((6.*x-y as f64).abs()<1e-10);}
                checks+=1;
            }}
        }}
        assert_eq!(checks,225);
    }
    #[test]
    fn rejects_invalid() {
        assert!(fill(&[],&[]).is_err());
        assert!(fill(&[vec![false]],&[1.]).is_err());
        assert!(fill(&[vec![true]],&[f64::NAN]).is_err());
        assert!(fill(&[vec![true]],&[-1.]).is_err());
    }
}
