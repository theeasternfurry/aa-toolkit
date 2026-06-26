use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::env;
use std::time::Instant;

fn process_rule(rule: &str, rule_index: usize) -> io::Result<Vec<u8>> {
    let rule_start = Instant::now();
    let line = rule.trim();
    
    if line.is_empty() || line.starts_with('#') {
        return Ok(Vec::new());
    }

    // Đếm số lượng '?' trong rule
    let digit_count = line.matches('?').count();
    let prefix = if digit_count > 0 {
        line.split('?').next().unwrap_or("")
    } else {
        line
    };

    if digit_count == 0 {
        return Ok(format!("{}\n", line).into_bytes());
    }

    // Sinh các số từ 0 đến 10^digit_count - 1
    let max_value = 10_u64.pow(digit_count as u32);
    
    // Pre-allocate buffer
    let estimated_size = (max_value as usize) * (prefix.len() + digit_count + 1);
    let mut result = Vec::with_capacity(estimated_size.min(100_000_000));
    
    // Tạo buffer tạm cho số
    let mut num_buffer = vec![b'0'; digit_count];
    
    for num in 0..max_value {
        // Convert số sang chuỗi với leading zeros
        let mut n = num;
        for i in (0..digit_count).rev() {
            num_buffer[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }
        
        // Ghi prefix + số + newline
        result.extend_from_slice(prefix.as_bytes());
        result.extend_from_slice(&num_buffer);
        result.push(b'\n');
    }
    
    let elapsed = rule_start.elapsed();
    let speed = if elapsed.as_secs() > 0 {
        max_value as f64 / elapsed.as_secs_f64()
    } else {
        0.0
    };
    
    println!("[{}] ✅ Rule {}: {:.2?} @ {:.2}M/s", 
             chrono::Local::now().format("%H:%M:%S"),
             rule_index, 
             elapsed, 
             speed / 1_000_000.0);
    
    Ok(result)
}

fn generate_wordlist(rule_file: &str, output_file: &str) -> io::Result<()> {
    let start_total = Instant::now();
    
    // Đọc tất cả rules
    let file = File::open(rule_file)?;
    let reader = BufReader::new(file);
    let rules: Vec<String> = reader
        .lines()
        .filter_map(|line| {
            let line = line.ok()?;
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                None
            } else {
                Some(trimmed.to_string())
            }
        })
        .collect();

    let total_rules = rules.len();
    println!("[*] Found {} rules", total_rules);

    // Mở file output
    let mut outfile = File::create(output_file)?;
    let mut total_lines = 0;
    
    // Xử lý từng rule một
    for (idx, rule) in rules.iter().enumerate() {
        let result = process_rule(rule, idx + 1)?;
        
        // Ghi ngay ra file
        if !result.is_empty() {
            outfile.write_all(&result)?;
            let lines = result.iter().filter(|&&b| b == b'\n').count();
            total_lines += lines;
            outfile.flush()?;
        }
        
        println!("    📝 Total lines so far: {} ({:.2} million)", 
                 total_lines, 
                 total_lines as f64 / 1_000_000.0);
    }

    // Hiển thị tổng kết
    let total_elapsed = start_total.elapsed();
    let avg_speed = if total_elapsed.as_secs() > 0 {
        total_lines as f64 / total_elapsed.as_secs_f64()
    } else {
        0.0
    };

    println!("\n═══════════════════════════════════════");
    println!("✅ COMPLETED!");
    println!("📊 Total rules: {}", total_rules);
    println!("📝 Total lines: {} ({:.2} million)", 
             total_lines, 
             total_lines as f64 / 1_000_000.0);
    println!("⏱️  Total time: {:.2?}", total_elapsed);
    println!("⚡ Average speed: {:.2} million words/sec", 
             avg_speed / 1_000_000.0);
    println!("💾 Output file: {}", output_file);
    println!("═══════════════════════════════════════");

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <rule_file> <output_file>", args[0]);
        eprintln!("Example: {} rules.txt output.txt", args[0]);
        std::process::exit(1);
    }

    let rule_file = &args[1];
    let output_file = &args[2];

    println!("═══════════════════════════════════════");
    println!("🚀 Wordlist Generator (Rust)");
    println!("═══════════════════════════════════════");
    println!("📂 Rule file: {}", rule_file);
    println!("💾 Output file: {}", output_file);
    println!("⏱️  Start time: {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    println!("═══════════════════════════════════════\n");

    if let Err(e) = generate_wordlist(rule_file, output_file) {
        eprintln!("❌ Error: {}", e);
        std::process::exit(1);
    }
}
