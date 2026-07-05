mod corpus;

use std::hint::black_box;

use alyze::analyze::__bench::{ascii_fold, ascii_fold_lower};
use criterion::{Criterion, Throughput, criterion_group, criterion_main};

criterion_group!(benches, ascii_fold_benchmark);
criterion_main!(benches);

const N_BYTES: u64 = 8 << 20;

fn ascii_fold_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("ascii_fold");
    group.sample_size(20);
    group.throughput(Throughput::Bytes(N_BYTES));

    let synthetic = corpus::synthetic_tokens();
    let mixed = corpus::expand_tokens(&synthetic, N_BYTES);

    let ascii_only: Vec<String> = (0..mixed.len())
        .map(|i| synthetic[i % 5].clone())
        .collect();
    let ascii_bytes: u64 = ascii_only.iter().map(|s| s.len() as u64).sum();
    group.throughput(Throughput::Bytes(ascii_bytes.min(N_BYTES)));

    group.bench_function("synthetic/mixed", |b| {
        let mut out = String::new();
        b.iter(|| {
            out.clear();
            for token in &mixed {
                let _ = ascii_fold_lower(black_box(token), &mut out);
                out.clear();
            }
        });
    });

    group.bench_function("synthetic/ascii_only", |b| {
        let mut out = String::new();
        b.iter(|| {
            for token in &ascii_only {
                let _ = ascii_fold_lower(black_box(token), &mut out);
                out.clear();
            }
        });
    });

    group.bench_function("synthetic/cjk_identity", |b| {
        let cjk: Vec<String> = (0..500_000).map(|_| "日本語".to_string()).collect();
        let mut out = String::new();
        b.iter(|| {
            for token in &cjk {
                let changed = ascii_fold(black_box(token), &mut out);
                assert!(!changed);
                out.clear();
            }
        });
    });

    group.throughput(Throughput::Bytes(N_BYTES));

    for (name, lang) in [
        ("wikipedia/en", corpus::WikipediaLanguage::English),
        ("wikipedia/es", corpus::WikipediaLanguage::Spanish),
    ] {
        let texts = corpus::load_n_bytes(lang, N_BYTES);
        group.bench_function(format!("{name}/fold_lower"), |b| {
            let mut out = String::new();
            b.iter(|| {
                for text in &texts {
                    for token in text.split_whitespace() {
                        let _ = ascii_fold_lower(black_box(token), &mut out);
                        out.clear();
                    }
                }
            });
        });
    }

    group.finish();
}
