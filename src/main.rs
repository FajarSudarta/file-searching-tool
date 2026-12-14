mod string_matching;
use file_searching_tool::Tree;
use file_searching_tool::scan;
use std::env;
use std::io;
use std::path::Path;
// use std::path::PathBuf;
use std::process::{self, Command};
// use std::sync::Arc;
use std::thread;
use std::time::Instant;
use string_matching::kmp_str_matching;

fn main() {
    let mut args = env::args();
    let prog = args.next().unwrap_or_default();

    let (Some(folder), Some(mut pola)) = (args.next(), args.next()) else {
        usage_error(&prog, "folder dan pola wajib diisi");
    };
    let mut case_sensitive = false;
    let mut open_index: Option<usize> = None;
    let mut multi_matching = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--case-sensitive" => case_sensitive = true,
            "--open" => {
                let id = args
                    .next()
                    .unwrap_or_else(|| usage_error(&prog, "flag --open membutuhkan nomor indeks"));
                let n = id.parse::<usize>().unwrap_or_else(|_| {
                    usage_error(&prog, &format!("'{id}' bukan indeks yang valid"))
                });
                open_index = Some(n);
            }
            "--multi-search" => multi_matching = true,
            lain => usage_error(&prog, &format!("argumen tidak dikenal: {lain}")),
        }
    }

    if !case_sensitive {
        pola = pola.to_ascii_lowercase();
    }

    let tree = scan(folder.as_ref());
    if let Some(i) = open_index {
        if i >= tree.file_count() {
            eprintln!(
                "Error: indeks {i} di luar jangkauan (0..{})",
                tree.file_count()
            );
            process::exit(1);
        }
        let path = tree.file_path(&i);
        println!("membuka: {}", path.display());
        if let Err(e) = open_default(&path) {
            eprintln!("Gagal membuka file: {e}");
            process::exit(1);
        }
        return;
    }
    let hasil;
    let start;
    let duration;
    if multi_matching {
        start = Instant::now();
        hasil = claude_multithread_matching(&tree, case_sensitive, pola.as_bytes());
        // multithread_matching(Arc::new(tree), case_sensitive, Arc::new(pola), 75);
        duration = start.elapsed(); // hanya pencarian, tanpa print
    } else {
        start = Instant::now();
        hasil = single_thread_matching(&tree, case_sensitive, &pola);
        duration = start.elapsed();
        println!("Waktu eksekusi: {:?}", duration);
    }
    for i in hasil.iter() {
        println!("{} {}", i, tree.file_path(i).display());
    }
    println!(
        "terindeks: {} folder, {} file",
        tree.folder_count(),
        tree.file_count()
    );
    println!("Ditemukan : {} file dengan pola {}", &hasil.len(), &pola);
    println!("Waktu eksekusi: {:?}", duration);
}
fn single_thread_matching(tree: &Tree, case_sensitive: bool, pola: &String) -> Vec<usize> {
    let mut result = vec![];
    for i in 0..tree.file_count() {
        let raw_name = tree.file_name(i);
        let cocok = if case_sensitive {
            kmp_str_matching(raw_name, pola.as_bytes())
        } else {
            kmp_str_matching(&raw_name.to_ascii_lowercase(), pola.as_bytes())
        };
        if cocok {
            result.push(i);
        }
    }
    result
}
//design oleh  claude
fn claude_multithread_matching(tree: &Tree, case_sensitive: bool, pola: &[u8]) -> Vec<usize> {
    let n = tree.file_count();
    let workers = thread::available_parallelism().map_or(4, |x| x.get());
    let chunk = n.div_ceil(workers).max(1);

    thread::scope(|s| {
        let handles: Vec<_> = (0..n)
            .step_by(chunk)
            .map(|start| {
                s.spawn(move || {
                    let mut buf = Vec::new(); // dipakai ulang, satu per thread
                    let mut hasil = Vec::new();
                    for i in start..(start + chunk).min(n) {
                        let name = tree.file_name(i);
                        let cocok = if case_sensitive {
                            kmp_str_matching(name, pola)
                        } else {
                            buf.clear();
                            buf.extend(name.iter().map(u8::to_ascii_lowercase));
                            kmp_str_matching(&buf, pola)
                        };
                        if cocok {
                            hasil.push(i);
                        }
                    }
                    hasil
                })
            })
            .collect();

        // di-join berurutan, jadi urutan hasil sama dengan single thread
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    })
}

fn usage_error(prog: &str, msg: &str) -> ! {
    eprintln!("Error: {msg}");
    eprintln!("Pakai: {prog} <folder> <pola> [--case-sensitive] [--open <index>]");
    process::exit(1);
}

fn open_default(path: &Path) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    Command::new("explorer").arg(path).spawn()?;
    #[cfg(target_os = "macos")]
    Command::new("open").arg(path).spawn()?;
    #[cfg(target_os = "linux")]
    Command::new("xdg-open").arg(path).spawn()?;
    Ok(())
}
