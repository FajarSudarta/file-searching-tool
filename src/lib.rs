use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
#[derive(Default)]
pub struct Tree {
    pub name_pool: String, // satu alokasi besar untuk semua nama
    list_files: Vec<Node>,
    list_folders: Vec<Node>,
}

struct Node {
    name_start: u32,           // indeks byte mulai di name_pool (4 byte)
    name_len: u16,             // panjang nama dalam byte, bukan karakter; maks 65.535 (2 byte)
    parent_index: Option<u32>, // 8 byte: u32 + penanda Some/None
}

impl fmt::Debug for Node {
    // Node tidak menyimpan nama, jadi yang dicetak adalah isi mentahnya
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{},{},{:?}]",
            self.name_start, self.name_len, self.parent_index
        )
    }
}
impl fmt::Debug for Tree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "String pool: {}", self.name_pool)?;
        writeln!(f, "List files: {:?}", self.list_files)?;
        write!(f, "List folders: {:?}", self.list_folders)
    }
}
impl Tree {
    // menulis nama ke name_pool, mengembalikan (posisi mulai, panjang)
    fn push_name(&mut self, name: &str) -> (u32, u16) {
        let start = u32::try_from(self.name_pool.len()).expect("name_pool melebihi u32");
        let len = u16::try_from(name.len()).expect("nama melebihi 65.535 byte");
        self.name_pool.push_str(name);
        (start, len)
    }

    // mengambil nama sebuah node dari name_pool.
    // Aman dari panic: start dan len selalu batas &str utuh yang ditulis push_name,
    // jadi tidak pernah jatuh di tengah karakter UTF-8.
    fn name(&self, node: &Node) -> &str {
        let start = node.name_start as usize;
        let end = start + node.name_len as usize;
        &self.name_pool[start..end]
    }

    fn insert_folder(&mut self, parent: Option<u32>, name: &str) -> u32 {
        let (name_start, name_len) = self.push_name(name);
        self.list_folders.push(Node {
            name_start,
            name_len,
            parent_index: parent,
        });
        u32::try_from(self.list_folders.len() - 1).expect("jumlah folder melebihi u32")
    }

    fn insert_file(&mut self, parent: u32, name: &str) {
        let (name_start, name_len) = self.push_name(name);
        self.list_files.push(Node {
            name_start,
            name_len,
            parent_index: Some(parent),
        });
    }

    // mengembalikan path folder
    fn folder_path(&self, mut i: u32) -> PathBuf {
        let mut parts: Vec<&str> = Vec::new();
        loop {
            let node = &self.list_folders[i as usize];
            parts.push(self.name(node));
            match node.parent_index {
                Some(p) => i = p,
                None => break,
            }
        }
        parts.iter().rev().collect() // PathBuf menangani "/" di root dengan benar
    }

    /// Cetak isi mentah array untuk debugging, format sama dengan v2: `[nama, parent]`.
    pub fn print_raw_data(&self) {
        for node in self.list_files.iter() {
            print!("[{:?},{:?}] ", self.name(node), node.parent_index);
        }
        println!();
        for node in self.list_folders.iter() {
            print!("[{:?},{:?}] ", self.name(node), node.parent_index);
        }
        println!();
    }
}

impl Tree {
    pub fn scan(root: &Path) -> Self {
        scan(root)
    }

    pub fn file_count(&self) -> usize {
        self.list_files.len()
    }

    pub fn folder_count(&self) -> usize {
        self.list_folders.len()
    }

    pub fn file_name(&self, i: usize) -> &[u8] {
        self.name(&self.list_files[i]).as_bytes()
    }

    pub fn file_path(&self, i: &usize) -> PathBuf {
        let f = &self.list_files[*i];
        let mut p = self.folder_path(f.parent_index.expect("file selalu punya parent"));
        p.push(self.name(f));
        p
    }
    // fn search<'a, F>(&'a self, pattern: &'a [u8], f: F) -> impl Iterator<Item = usize> + 'a
    // where
    //     F: Fn(&[u8], &[u8]) -> bool + 'a,
    // {
    //     (0..self.file_count()).filter(move |&i| f(self.file_name(i), pattern))
    // }
}

/// DFS iteratif single-thread dengan `Vec` sebagai stack.
pub fn scan(root: &Path) -> Tree {
    let mut tree = Tree::default();
    // menambahkan direktori root ke pohon yang mengembalikan index nya
    let root_idx = tree.insert_folder(None, &root.to_string_lossy());

    // tipe data vector digunakan sebagai struktur data stack
    // digunakan untuk menyimpan percabangan dfs
    let mut stack: Vec<(PathBuf, u32)> = vec![(root.to_path_buf(), root_idx)];

    // implementasi Depth First Search
    while let Some((dir, directory_index)) = stack.pop() {
        // membaca tiap percabangan pada parent
        let Ok(entries) = fs::read_dir(&dir) else {
            // jika tidak bisa maka lanjut (ulangi perulangan)
            continue;
        };
        // lakukan perulangan tiap percabangan
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else { continue }; // tanpa stat tambahan, tidak mengikuti symlink
            let name = entry.file_name();
            let name = name.to_string_lossy();

            if ft.is_dir() {
                let idx = tree.insert_folder(Some(directory_index), &name);
                stack.push((entry.path(), idx));
            } else if ft.is_file() {
                tree.insert_file(directory_index, &name);
            }
        }
    }
    tree
}

//tujuan bagaimana mendesain algoritma dfs dengan penerapan multi thread.
// pub fn multithread_scan(root: &Path) -> Tree {}
