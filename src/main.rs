//hello wolrd
mod string_matching;
use file_searching_tool::scan;
use std::env;
use std::io;
use std::path::Path;
use std::process::{self, Command};
use string_matching::kmp_str_matching;

fn main() {
    let mut args = env::args();
    let prog = args.next().unwrap_or_default();

    let (Some(folder), Some(mut pola)) = (args.next(), args.next()) else {
        usage_error(&prog, "folder dan pola wajib diisi");
    };
    let mut case_sensitive = false;
    let mut open_index: Option<usize> = None;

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
            lain => usage_error(&prog, &format!("argumen tidak dikenal: {lain}")),
        }
    }

    if !case_sensitive {
        pola = pola.to_ascii_lowercase();
    }

    let tree = scan(folder.as_ref());
    println!(
        "terindeks: {} folder, {} file",
        tree.folder_count(),
        tree.file_count()
    );
    if let Some(i) = open_index {
        if i >= tree.file_count() {
            eprintln!(
                "Error: indeks {i} di luar jangkauan (0..{})",
                tree.file_count()
            );
            process::exit(1);
        }
        let path = tree.file_path(i);
        println!("membuka: {}", path.display());
        if let Err(e) = open_default(&path) {
            eprintln!("Gagal membuka file: {e}");
            process::exit(1);
        }
        return;
    }
    for i in 0..tree.file_count() {
        let raw_name = tree.file_name(i);
        let cocok = if case_sensitive {
            kmp_str_matching(raw_name, pola.as_bytes())
        } else {
            kmp_str_matching(&raw_name.to_ascii_lowercase(), pola.as_bytes())
        };
        if cocok {
            println!("{i} {}", tree.file_path(i).display());
        }
    }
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
