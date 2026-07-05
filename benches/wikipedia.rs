mod corpus;

use alyze::analyze::{
    AnalysisOptions, Analyzer, LanguageWithStopwords, ReusableBuffer, StemmingLanguage,
    StopwordRemoval, TokenizerOptions,
};
use alyze::uax29;
use criterion::{Criterion, Throughput, criterion_group, criterion_main};

criterion_group!(benches, wikipedia_benchmark, analysis_benchmark);
criterion_main!(benches);

pub fn wikipedia_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("wikipedia");

    let n_bytes = 64 << 20; // 64 MiB
    let texts = corpus::load_n_bytes(corpus::WikipediaLanguage::English, n_bytes);

    group.throughput(Throughput::Bytes(n_bytes));
    group.sample_size(16);

    group.bench_function("word break", |b| {
        b.iter(|| {
            let mut count = 0;
            for text in &texts {
                uax29::word::tokenize(text, uax29::word::Options::default(), |_, _| {
                    count += 1;
                    true
                });
            }
            std::hint::black_box(&count);
        })
    });

    group.bench_function("word break + word_like", |b| {
        b.iter(|| {
            let mut count = 0;
            let mut word_like = 0;
            for text in &texts {
                uax29::word::tokenize(text, uax29::word::Options::default(), |_, props| {
                    count += 1;
                    if props.is_word_like() {
                        word_like += 1;
                    }
                    true
                });
            }
            std::hint::black_box((&count, &word_like));
        })
    });

    group.bench_function("sentence break", |b| {
        b.iter(|| {
            let mut count = 0;
            for text in &texts {
                uax29::sentence::tokenize(text, uax29::sentence::Options::default(), |_| {
                    count += 1;
                    true
                });
            }
            std::hint::black_box(&count);
        })
    });

    group.finish();
}

pub fn analysis_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("analysis");

    let n_bytes = 64 << 20; // 64 MiB

    group.throughput(Throughput::Bytes(n_bytes));
    group.sample_size(16);

    let base = AnalysisOptions {
        tokenizer: TokenizerOptions::UAX29Word(uax29::word::Options::default()),
        maximum_token_length: None,
        case_sensitive: false,
        stopword_removal: None,
        stemming: None,
        ascii_folding: false,
    };

    let configs: &[(&str, AnalysisOptions)] = &[
        (
            "tokenize only (case sensitive)",
            AnalysisOptions {
                case_sensitive: true,
                ..base
            },
        ),
        ("+ lowercase", base),
        (
            "+ stopwords",
            AnalysisOptions {
                stopword_removal: Some(StopwordRemoval::ForLanguage(
                    LanguageWithStopwords::English,
                )),
                ..base
            },
        ),
        (
            "+ stemming",
            AnalysisOptions {
                stemming: Some(StemmingLanguage::English),
                ..base
            },
        ),
        (
            "full pipeline",
            AnalysisOptions {
                maximum_token_length: Some(40),
                stopword_removal: Some(StopwordRemoval::ForLanguage(
                    LanguageWithStopwords::English,
                )),
                stemming: Some(StemmingLanguage::English),
                ascii_folding: true,
                ..base
            },
        ),
    ];

    for (name, options) in configs {
        bench_analysis_config(&mut group, name, *options, corpus::WikipediaLanguage::English, n_bytes);
    }

    bench_analysis_config(
        &mut group,
        "full pipeline (es)",
        AnalysisOptions {
            maximum_token_length: Some(40),
            stopword_removal: Some(StopwordRemoval::ForLanguage(
                LanguageWithStopwords::Spanish,
            )),
            stemming: Some(StemmingLanguage::Spanish),
            ascii_folding: true,
            ..base
        },
        corpus::WikipediaLanguage::Spanish,
        n_bytes,
    );

    group.finish();
}

fn bench_analysis_config(
    group: &mut criterion::BenchmarkGroup<criterion::measurement::WallTime>,
    name: &str,
    options: AnalysisOptions,
    language: corpus::WikipediaLanguage,
    n_bytes: u64,
) {
    assert!(options.valid(), "invalid options for benchmark '{name}'");
    let texts = corpus::load_n_bytes(language, n_bytes);
    let analyzer = Analyzer::new(options);
    let mut buffer = ReusableBuffer::new();
    group.bench_function(name, |b| {
        b.iter(|| {
            let mut count = 0;
            for text in &texts {
                analyzer.analyze(text, &mut buffer, |token| {
                    count += 1;
                    std::hint::black_box(&token.text);
                    true
                });
            }
            std::hint::black_box(&count);
        })
    });
}
