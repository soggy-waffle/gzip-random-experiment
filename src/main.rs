//! Text classifier that uses gzip sizes: the class whose text helps gzip most wins.

use std::{env, error::Error, io::Write, time::Instant};

use flate2::{Compression, write::GzEncoder};
use rayon::prelude::*;

const CLASSES: [&str; 4] = ["World", "Sports", "Business", "Sci/Tech"];
const THREADS: usize = 8;
/// Gzip can look back 32 KB. Stay below that to leave space for the new text.
const PIECE_BYTES: usize = 31_000;

struct Article {
    class: usize,
    text: String,
}

/// A part of one class's training text, with its gzip size before new text is added.
struct Piece {
    text: String,
    baseline: usize,
}

fn gzip_size(parts: &[&str]) -> usize {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    for part in parts {
        encoder.write_all(part.as_bytes()).expect("write to memory");
    }
    encoder.finish().expect("write to memory").len()
}

/// Each CSV row is: class number (from 1), title, description.
fn read_articles(path: &str) -> Result<Vec<Article>, Box<dyn Error>> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(path)
        .map_err(|e| format!("{path}: {e} (run `make data` first)"))?;
    reader
        .deserialize()
        .map(|row| {
            let (class, title, description): (usize, String, String) = row?;
            Ok(Article {
                class: class - 1,
                text: format!("{title} {description}\n"),
            })
        })
        .collect()
}

/// Cuts the text of one class into pieces and keeps `count` of them, evenly spread.
fn make_pieces(articles: &[Article], class: usize, count: usize) -> Vec<Piece> {
    let mut texts = vec![String::new()];
    for article in articles.iter().filter(|a| a.class == class) {
        if texts[texts.len() - 1].len() + article.text.len() > PIECE_BYTES {
            texts.push(String::new());
        }
        texts
            .last_mut()
            .expect("never empty")
            .push_str(&article.text);
    }
    evenly_spread(&texts, count)
        .map(|text| Piece {
            text: text.clone(),
            baseline: gzip_size(&[text]),
        })
        .collect()
}

fn evenly_spread<T>(items: &[T], count: usize) -> impl Iterator<Item = &T> {
    let count = count.min(items.len());
    (0..count).map(move |i| &items[i * items.len() / count])
}

/// Average number of bytes that `text` adds to the pieces of each class.
fn average_increases(pieces: &[Vec<Piece>], text: &str) -> Vec<f64> {
    pieces
        .iter()
        .map(|class_pieces| {
            let total: usize = class_pieces
                .iter()
                .map(|piece| gzip_size(&[&piece.text, text]) - piece.baseline)
                .sum();
            total as f64 / class_pieces.len() as f64
        })
        .collect()
}

fn best_class(increases: &[f64]) -> usize {
    (0..increases.len())
        .min_by(|&a, &b| increases[a].total_cmp(&increases[b]))
        .expect("at least one class")
}

fn classify(pieces: &[Vec<Piece>], text: &str) {
    let increases = average_increases(pieces, text);
    for (class, increase) in CLASSES.iter().zip(&increases) {
        println!("{class:<10} +{increase:.2} bytes");
    }
    println!("answer: {}", CLASSES[best_class(&increases)]);
}

fn eval(pieces: &[Vec<Piece>], tests: usize) -> Result<(), Box<dyn Error>> {
    let articles = read_articles("data/test.csv")?;
    let sample: Vec<&Article> = evenly_spread(&articles, tests).collect();
    let start = Instant::now();
    let guesses: Vec<usize> = sample
        .par_iter()
        .map(|a| best_class(&average_increases(pieces, &a.text)))
        .collect();
    let seconds = start.elapsed().as_secs_f64();

    // counts[label][guess]
    let mut counts = [[0; CLASSES.len()]; CLASSES.len()];
    for (article, guess) in sample.iter().zip(guesses) {
        counts[article.class][guess] += 1;
    }
    print_report(&counts);
    println!("\n{} pieces per class, {seconds:.1} s", pieces[0].len());
    Ok(())
}

/// Prints a Markdown table: one row per correct label, one column per guess.
fn print_report(counts: &[[usize; CLASSES.len()]; CLASSES.len()]) {
    let percent = |correct: usize, total: usize| 100.0 * correct as f64 / total as f64;
    println!(
        "| Label | Articles | Correct | Accuracy | Guessed {} |",
        CLASSES.join(" | Guessed ")
    );
    println!("|---|{}", "---|".repeat(3 + CLASSES.len()));
    for (class, row) in counts.iter().enumerate() {
        let total = row.iter().sum();
        println!(
            "| {} | {total} | {} | {:.1}% | {} |",
            CLASSES[class],
            row[class],
            percent(row[class], total),
            row.map(|n| n.to_string()).join(" | ")
        );
    }
    let total = counts.iter().flatten().sum();
    let correct = (0..CLASSES.len()).map(|class| counts[class][class]).sum();
    println!(
        "\nTotal: {correct}/{total} correct = {:.1}%",
        percent(correct, total)
    );
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (command, count, value) = match args[..] {
        [command @ ("classify" | "eval"), count, value] => {
            (command, count.parse::<usize>()?, value)
        }
        _ => return Err("usage: classify <pieces> <text> | eval <pieces> <tests>".into()),
    };
    if count == 0 || value.trim().is_empty() || value == "0" {
        return Err(
            "the number of pieces, the number of tests and the text must not be empty or 0".into(),
        );
    }

    rayon::ThreadPoolBuilder::new()
        .num_threads(THREADS)
        .build_global()?;
    let train = read_articles("data/train.csv")?;
    let pieces: Vec<Vec<Piece>> = (0..CLASSES.len())
        .map(|class| make_pieces(&train, class, count))
        .collect();

    match command {
        "classify" => classify(&pieces, value),
        _ => eval(&pieces, value.parse()?)?,
    }
    Ok(())
}
