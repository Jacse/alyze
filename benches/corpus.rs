use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

use parquet::{
    file::reader::{FileReader, SerializedFileReader},
    record::{Row, RowAccessor, reader::RowIter},
    schema::types::Type,
};

pub enum WikipediaLanguage {
    English,
    Spanish,
}

impl WikipediaLanguage {
    pub fn cache_dir(&self) -> PathBuf {
        let subdir = match self {
            Self::English => "wikipedia",
            Self::Spanish => "wikipedia-es",
        };
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(".cache/{subdir}"));
        std::fs::create_dir_all(&dir).expect("failed to create cache directory");
        dir
    }

    fn files_and_urls(&self) -> Vec<(String, String)> {
        let (lang, n_shards) = match self {
            Self::English => ("en", 41),
            Self::Spanish => ("es", 13),
        };
        (0..n_shards)
            .map(|i| {
                let file = format!("train-{i:05}-of-{n_shards:05}.parquet");
                let url = format!(
                    "https://huggingface.co/datasets/wikimedia/wikipedia/resolve/main/20231101.{lang}/{file}?download=true"
                );
                (file, url)
            })
            .collect()
    }
}

pub fn load_n_bytes(language: WikipediaLanguage, n: u64) -> Vec<String> {
    let cache_dir = language.cache_dir();
    let files_and_urls = language.files_and_urls();
    let mut texts = Vec::new();
    let mut total_bytes = 0;
    for (file_name, url) in files_and_urls {
        let file = download_file_with_cache(&file_name, &url, &cache_dir);
        let reader = SerializedFileReader::new(file).expect("failed to create parquet reader");
        let rows = iter_parquet_rows(Box::new(reader), &["text"]);
        for row in rows {
            let text = row.get_string(0).cloned().unwrap();
            total_bytes += text.len() as u64;
            texts.push(text);
            if total_bytes >= n {
                return texts;
            }
        }
    }
    panic!("not enough data in parquet files to reach {n} bytes");
}

fn download_file_with_cache(file_name: &str, url: &str, cache_dir: &Path) -> File {
    let cache_file = cache_dir.join(file_name);
    if !cache_file.exists() {
        println!(
            "wikipedia: downloading '{file_name}' (from {url}) for benchmark"
        );
        let response = ureq::get(url).call().expect("failed to download file");
        let mut tmp_file = tempfile::Builder::new()
            .tempfile_in(cache_dir)
            .expect("failed to create temporary file");
        std::io::copy(&mut response.into_body().into_reader(), &mut tmp_file)
            .expect("failed to write response body to temporary file");
        tmp_file
            .as_file_mut()
            .flush()
            .expect("failed to flush temporary file");
        tmp_file
            .persist(&cache_file)
            .expect("rename failed to move temporary file to cache");
    }
    File::open(cache_file).expect("failed to open cached file")
}

fn iter_parquet_rows(
    reader: Box<dyn FileReader>,
    column_names: &[&str],
) -> impl Iterator<Item = Row> {
    let parquet_metadata = reader.metadata();
    let fields = parquet_metadata.file_metadata().schema().get_fields();
    let mut selected_fields = fields.to_vec();
    selected_fields.retain(|f| column_names.contains(&f.name()));
    let schema_proj = Type::group_type_builder("schema")
        .with_fields(selected_fields)
        .build()
        .unwrap();
    RowIter::from_file_into(reader)
        .project(Some(schema_proj))
        .unwrap()
        .map(|result| result.unwrap())
}

pub fn synthetic_tokens() -> Vec<String> {
    vec![
        "hello".to_string(),
        "world".to_string(),
        "the".to_string(),
        "quick".to_string(),
        "brown".to_string(),
        "café".to_string(),
        "Müller".to_string(),
        "José".to_string(),
        "España".to_string(),
        "niño".to_string(),
        "Straße".to_string(),
        "Zürich".to_string(),
        "résumé".to_string(),
        "日本語".to_string(),
        "中文测试".to_string(),
        "hello 世界".to_string(),
    ]
}

pub fn expand_tokens(tokens: &[String], target_bytes: u64) -> Vec<String> {
    let mut out = Vec::new();
    let mut total = 0u64;
    while total < target_bytes {
        for token in tokens {
            total += token.len() as u64;
            out.push(token.clone());
            if total >= target_bytes {
                break;
            }
        }
    }
    out
}
