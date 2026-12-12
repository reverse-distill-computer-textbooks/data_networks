//! Stop-and-wait under an offline, non-reordering erasure model.
#[derive(Default)]
struct State { delivered: usize, confirmed: usize }

impl State {
    fn attempt(&mut self, data_reaches: bool, ack_reaches: bool) {
        if !data_reaches { return; }
        let seq = self.confirmed % 2;
        if seq == self.delivered % 2 {
            self.delivered += 1;
        }
        // Reply to a duplicate without delivering it a second time.
        if ack_reaches {
            self.confirmed += 1;
        }
    }
}

fn main() {
    let mut s = State::default();
    let trace = [(true,false),(false,true),(true,true),(true,true)];
    for (i,(data,ack)) in trace.into_iter().enumerate() {
        s.attempt(data,ack);
        println!("attempt {}: delivered={}; confirmed={}",i+1,s.delivered,s.confirmed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_short_traces() {
        let mut cases = 0;
        for len in 1..=6 {
            for bits in 0..(1usize<<(2*len)) {
                let trace: Vec<_> = (0..len).map(|i| (
                    bits & (1<<(2*i)) != 0, bits & (2<<(2*i)) != 0)).collect();
                let mut s = State::default();
                for end in 1..=len {
                    s.attempt(trace[end-1].0, trace[end-1].1);
                    let t = &trace[..end];
                    let confirmed = t.iter().filter(|p|p.0&&p.1).count();
                    let last = t.iter().rposition(|p|p.0&&p.1).map_or(0,|i|i+1);
                    let pending = t[last..].iter().any(|p|p.0);
                    assert_eq!(s.confirmed, confirmed);
                    assert_eq!(s.delivered, confirmed + usize::from(pending));
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 30948);
    }
}
