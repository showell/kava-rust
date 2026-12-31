// Plant for rust_find_seams.shale self_test=1:
// Two clean halves (alpha_* and beta_*) sharing one fan-in hub (SharedState)
// and driven by two orchestrator hubs (run_alpha, run_beta).

pub struct SharedState {
    pub count: i64,
    pub total: i64,
}

pub fn run_alpha(s: &mut SharedState) -> i64 {
    let a = alpha_entry(s);
    let b = alpha_step(s, a);
    alpha_leaf(s, b)
}

pub fn run_beta(s: &mut SharedState) -> i64 {
    let a = beta_entry(s);
    let b = beta_step(s, a);
    beta_leaf(s, b)
}

fn alpha_entry(s: &mut SharedState) -> i64 {
    let x = s.count + 1;
    let y = alpha_step(s, x);
    y + 1
}

fn alpha_step(s: &mut SharedState, v: i64) -> i64 {
    let w = v + s.total;
    alpha_leaf(s, w)
}

fn alpha_leaf(s: &mut SharedState, v: i64) -> i64 {
    s.count += 1;
    s.total += v;
    s.total
}

fn beta_entry(s: &mut SharedState) -> i64 {
    let x = s.count + 2;
    let y = beta_step(s, x);
    y + 2
}

fn beta_step(s: &mut SharedState, v: i64) -> i64 {
    let w = v * 2 + s.total;
    beta_leaf(s, w)
}

fn beta_leaf(s: &mut SharedState, v: i64) -> i64 {
    s.count += 2;
    s.total += v;
    s.total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke() {
        let mut s = SharedState { count: 0, total: 0 };
        let _ = run_alpha(&mut s);
        let _ = run_beta(&mut s);
    }
}
