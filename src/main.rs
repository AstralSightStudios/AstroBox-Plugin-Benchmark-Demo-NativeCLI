use std::time::Instant;

fn parse_arg_u64(args: &[String], key: &str, default: u64) -> u64 {
    let mut i = 0usize;
    while i < args.len() {
        if args[i] == key && i + 1 < args.len() {
            if let Ok(v) = args[i + 1].parse::<u64>() {
                return v;
            }
        }
        i += 1;
    }
    default
}

fn parse_arg_usize(args: &[String], key: &str, default: usize) -> usize {
    parse_arg_u64(args, key, default as u64) as usize
}

fn median(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    }
}

fn p95(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    let idx = ((n as f64 - 1.0) * 0.95).round() as usize;
    sorted[idx.min(n - 1)]
}

// -------- xorshift32 PRNG (pure 32-bit, cross-lang) --------
struct XorShift32 {
    x: u32,
}

impl XorShift32 {
    fn new(seed: u32) -> Self {
        let x = if seed == 0 { 0x6D2B_79F5 } else { seed };
        Self { x }
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        let mut x = self.x;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.x = x;
        x
    }

    #[inline]
    fn next_f64_01(&mut self) -> f64 {
        (self.next_u32() as f64) / 4_294_967_296.0
    }
}

// -------- Benchmarks --------
#[inline(never)]
fn bench_int32_mix(seed: u32, n: u64) -> u32 {
    let mut rng = XorShift32::new(seed);
    let mut acc: u32 = 0x1234_5678;

    for i in 0..n {
        let x = rng.next_u32();
        let mut v = x ^ acc;
        v = v.rotate_left((i as u32) & 31);
        v = v.wrapping_mul(0x9E37_79B1);
        v ^= v >> 16;
        acc = acc.wrapping_add(v);
        if (v & 0x8000) != 0 {
            acc ^= 0xA5A5_A5A5;
        }
    }

    std::hint::black_box(acc)
}

#[inline(never)]
fn bench_fp64_dot(seed: u32, n: u64) -> u64 {
    let mut rng = XorShift32::new(seed ^ 0xDEAD_BEEF);
    let mut sum: f64 = 0.0;
    let c: f64 = 1e-9;

    for _ in 0..n {
        let a = rng.next_f64_01();
        let b = rng.next_f64_01();
        sum = sum + (a * b + c);
    }

    std::hint::black_box(sum.to_bits())
}

fn run_bench<F>(name: &str, warmup: usize, repeats: usize, mut f: F) -> (u64, Vec<f64>)
where
    F: FnMut() -> u64,
{
    let mut last = 0u64;
    for _ in 0..warmup {
        last = f();
    }

    let mut times: Vec<f64> = Vec::with_capacity(repeats);
    for _ in 0..repeats {
        let t0 = Instant::now();
        last = f();
        times.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    eprintln!("{} done. last_digest={:016x}", name, last);
    (last, times)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let seed = parse_arg_u64(&args, "--seed", 12345) as u32;
    let n1 = parse_arg_u64(&args, "--n1", 300_000_000);
    let n2 = parse_arg_u64(&args, "--n2", 200_000_000);
    let warmup = parse_arg_usize(&args, "--warmup", 3);
    let repeats = parse_arg_usize(&args, "--repeats", 9);

    let (d1, mut t1) = run_bench("T1_INT32_MIX", warmup, repeats, || {
        bench_int32_mix(seed, n1) as u64
    });

    let (d2, mut t2) = run_bench("T2_FP64_DOT", warmup, repeats, || {
        bench_fp64_dot(seed, n2)
    });

    t1.sort_by(|a, b| a.partial_cmp(b).unwrap());
    t2.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let final_digest = d1 ^ d2;

    let out = format!(
        r#"{{
  "lang": "rust",
  "seed": {seed},
  "params": {{ "n1": {n1}, "n2": {n2}, "warmup": {warmup}, "repeats": {repeats} }},
  "results": [
    {{
      "id": "T1_INT32_MIX",
      "digest_u64": "{d1:016x}",
      "time_ms": {{ "min": {t1min:.3}, "p50": {t1p50:.3}, "p95": {t1p95:.3}, "max": {t1max:.3} }}
    }},
    {{
      "id": "T2_FP64_DOT",
      "digest_u64": "{d2:016x}",
      "time_ms": {{ "min": {t2min:.3}, "p50": {t2p50:.3}, "p95": {t2p95:.3}, "max": {t2max:.3} }}
    }}
  ],
  "final_digest_u64": "{final_digest:016x}"
}}"#,
        seed = seed,
        n1 = n1,
        n2 = n2,
        warmup = warmup,
        repeats = repeats,
        d1 = d1,
        d2 = d2,
        t1min = t1.first().copied().unwrap_or(0.0),
        t1p50 = median(&t1),
        t1p95 = p95(&t1),
        t1max = t1.last().copied().unwrap_or(0.0),
        t2min = t2.first().copied().unwrap_or(0.0),
        t2p50 = median(&t2),
        t2p95 = p95(&t2),
        t2max = t2.last().copied().unwrap_or(0.0),
        final_digest = final_digest
    );

    println!("{}", out);
}
