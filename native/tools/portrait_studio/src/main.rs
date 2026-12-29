//! Procedural portrait renderer.
//!
//! `portrait-studio out.ppm size=512 ss=3 key=value ...` renders one fictional
//! person from numbers only. `tools/generate_portraits.py` holds the cast.
mod body;
mod hair;
mod math;
mod paint;
mod render;

use std::collections::HashMap;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

static THREADS: OnceLock<usize> = OnceLock::new();

/// `(0..n).map(f)` over worker threads, in order.
pub fn par<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let chunk = (n / 256).max(1);
    let threads = *THREADS.get().unwrap_or(&4);
    let mut parts: Vec<(usize, Vec<T>)> = std::thread::scope(|s| {
        let work: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let a = next.fetch_add(chunk, Ordering::Relaxed);
                        if a >= n {
                            return mine;
                        }
                        mine.push((a, (a..(a + chunk).min(n)).map(&f).collect()));
                    }
                })
            })
            .collect();
        work.into_iter()
            .flat_map(|w| w.join().expect("worker"))
            .collect()
    });
    parts.sort_by_key(|p| p.0);
    parts.into_iter().flat_map(|p| p.1).collect()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args
        .next()
        .expect("usage: portrait-studio out.ppm key=value ...");
    let map: HashMap<String, String> = args
        .filter_map(|a| {
            a.split_once('=')
                .map(|(k, v)| (k.to_string(), v.to_string()))
        })
        .collect();
    let int = |k: &str, d: usize| map.get(k).map_or(d, |v| v.parse().expect("integer"));
    THREADS.get_or_init(|| int("threads", 6));
    let size = int("size", 512);
    let who = body::Person::parse(&map);
    let rgb = render::portrait(
        &who,
        size,
        int("ss", 3),
        map.get("finish").is_none_or(|f| f == "oil"),
    );
    let mut f = std::fs::File::create(out).expect("output file");
    write!(f, "P6\n{size} {size}\n255\n").expect("write");
    f.write_all(&rgb).expect("write");
}
