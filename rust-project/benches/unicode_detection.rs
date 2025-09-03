use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use find_unicode_control::unicode::{
    DetectionMode, create_disallowed_set, analyze_text, BIDI_CONTROL_CHARS
};
use std::collections::HashSet;

fn create_test_strings() -> Vec<(&'static str, String)> {
    vec![
        ("clean", "Hello, world! This is a clean ASCII string with no control characters.".repeat(100)),
        ("with_bidi", format!("Hello {}world! This contains bidi controls.", 
                             char::from_u32(0x202A).unwrap()).repeat(50)),
        ("mixed", format!("Mixed content {} with various {} Unicode {} characters.",
                         char::from_u32(0x202A).unwrap(),
                         char::from_u32(0x200B).unwrap(), // Zero Width Space
                         char::from_u32(0x2069).unwrap()).repeat(30)),
        ("large_clean", "A".repeat(10000)),
        ("large_with_controls", format!("{}A{}", 
                                       char::from_u32(0x202A).unwrap(),
                                       "B".repeat(9998)).repeat(1)),
    ]
}

fn bench_create_disallowed_sets(c: &mut Criterion) {
    let mut group = c.benchmark_group("create_disallowed_sets");
    
    group.bench_function("format_mode", |b| {
        b.iter(|| create_disallowed_set(black_box(DetectionMode::Format)))
    });
    
    group.bench_function("all_mode", |b| {
        b.iter(|| create_disallowed_set(black_box(DetectionMode::All)))
    });
    
    group.bench_function("bidi_mode", |b| {
        b.iter(|| create_disallowed_set(black_box(DetectionMode::Bidi)))
    });
    
    group.finish();
}

fn bench_text_analysis_simple(c: &mut Criterion) {
    let test_strings = create_test_strings();
    let bidi_set = create_disallowed_set(DetectionMode::Bidi);
    let format_set = create_disallowed_set(DetectionMode::Format);
    let all_set = create_disallowed_set(DetectionMode::All);
    
    let mut group = c.benchmark_group("text_analysis_simple");
    
    for (name, text) in &test_strings {
        group.bench_with_input(
            BenchmarkId::new("bidi_mode", name),
            text,
            |b, text| {
                b.iter(|| analyze_text(black_box(text), black_box(&bidi_set), black_box(false)))
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("format_mode", name),
            text,
            |b, text| {
                b.iter(|| analyze_text(black_box(text), black_box(&format_set), black_box(false)))
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("all_mode", name),
            text,
            |b, text| {
                b.iter(|| analyze_text(black_box(text), black_box(&all_set), black_box(false)))
            }
        );
    }
    
    group.finish();
}

fn bench_text_analysis_detailed(c: &mut Criterion) {
    let test_strings = create_test_strings();
    let bidi_set = create_disallowed_set(DetectionMode::Bidi);
    
    let mut group = c.benchmark_group("text_analysis_detailed");
    
    for (name, text) in &test_strings {
        group.bench_with_input(
            BenchmarkId::new("simple", name),
            text,
            |b, text| {
                b.iter(|| analyze_text(black_box(text), black_box(&bidi_set), black_box(false)))
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("detailed", name),
            text,
            |b, text| {
                b.iter(|| analyze_text(black_box(text), black_box(&bidi_set), black_box(true)))
            }
        );
    }
    
    group.finish();
}

fn bench_character_lookup_performance(c: &mut Criterion) {
    let bidi_set = create_disallowed_set(DetectionMode::Bidi);
    let format_set = create_disallowed_set(DetectionMode::Format);
    let all_set = create_disallowed_set(DetectionMode::All);
    
    let test_chars = vec![
        ('a', "ascii_letter"),
        ('\t', "ascii_control"),
        (char::from_u32(0x202A).unwrap(), "bidi_control"),
        (char::from_u32(0x200B).unwrap(), "zero_width_space"),
        ('€', "unicode_symbol"),
    ];
    
    let mut group = c.benchmark_group("character_lookup");
    
    for (ch, name) in test_chars {
        let codepoint = ch as u32;
        
        group.bench_with_input(
            BenchmarkId::new("bidi_set", name),
            &codepoint,
            |b, &cp| {
                b.iter(|| bidi_set.contains(black_box(&cp)))
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("format_set", name),
            &codepoint,
            |b, &cp| {
                b.iter(|| format_set.contains(black_box(&cp)))
            }
        );
        
        group.bench_with_input(
            BenchmarkId::new("all_set", name),
            &codepoint,
            |b, &cp| {
                b.iter(|| all_set.contains(black_box(&cp)))
            }
        );
    }
    
    group.finish();
}

fn bench_string_iteration_methods(c: &mut Criterion) {
    let test_text = "Hello, world! ".repeat(1000);
    let bidi_set = create_disallowed_set(DetectionMode::Bidi);
    
    let mut group = c.benchmark_group("string_iteration");
    
    group.bench_function("chars_iterator", |b| {
        b.iter(|| {
            let mut found = HashSet::new();
            for c in black_box(&test_text).chars() {
                let codepoint = c as u32;
                if bidi_set.contains(&codepoint) {
                    found.insert(codepoint);
                }
            }
            found
        })
    });
    
    group.bench_function("char_indices", |b| {
        b.iter(|| {
            let mut found = Vec::new();
            for (idx, c) in black_box(&test_text).char_indices() {
                let codepoint = c as u32;
                if bidi_set.contains(&codepoint) {
                    found.push((idx, codepoint));
                }
            }
            found
        })
    });
    
    group.finish();
}

fn bench_real_world_scenarios(c: &mut Criterion) {
    // Simulate realistic file content
    let source_code = r#"
    function processText(text) {
        // Process the input text
        const result = text.replace(/\s+/g, ' ').trim();
        return result;
    }
    "#.repeat(100);
    
    let markdown_content = r#"
    # Unicode Control Characters
    
    This document discusses various Unicode control characters and their security implications.
    
    ## Bidirectional Controls
    
    - LEFT-TO-RIGHT EMBEDDING (U+202A)
    - RIGHT-TO-LEFT EMBEDDING (U+202B) 
    - POP DIRECTIONAL FORMATTING (U+202C)
    
    These characters can be used in attacks.
    "#.repeat(50);
    
    let bidi_set = create_disallowed_set(DetectionMode::Bidi);
    let all_set = create_disallowed_set(DetectionMode::All);
    
    let mut group = c.benchmark_group("real_world");
    
    group.bench_function("source_code_bidi_simple", |b| {
        b.iter(|| analyze_text(black_box(&source_code), black_box(&bidi_set), black_box(false)))
    });
    
    group.bench_function("source_code_bidi_detailed", |b| {
        b.iter(|| analyze_text(black_box(&source_code), black_box(&bidi_set), black_box(true)))
    });
    
    group.bench_function("markdown_all_simple", |b| {
        b.iter(|| analyze_text(black_box(&markdown_content), black_box(&all_set), black_box(false)))
    });
    
    group.bench_function("markdown_all_detailed", |b| {
        b.iter(|| analyze_text(black_box(&markdown_content), black_box(&all_set), black_box(true)))
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_create_disallowed_sets,
    bench_text_analysis_simple,
    bench_text_analysis_detailed,
    bench_character_lookup_performance,
    bench_string_iteration_methods,
    bench_real_world_scenarios
);
criterion_main!(benches);
