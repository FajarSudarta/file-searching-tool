use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Condvar;
use std::sync::Mutex;
use std::thread;
use std::vec;
// mod nonutf8;
// use std::thread;
#[derive(Default)]
pub struct Tree {
    // satu alokasi besar untuk semua nama
    name_pool: Vec<u8>,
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
        writeln!(
            f,
            "String pool: {}",
            String::from_utf8_lossy(&self.name_pool)
        )?;
        writeln!(f, "List files: {:?}", self.list_files)?;
        write!(f, "List folders: {:?}", self.list_folders)
    }
}
impl Tree {
    // menulis nama ke name_pool, mengembalikan (posisi mulai, panjang)
    fn push_name(&mut self, name: &OsStr) -> (u32, u16) {
        // byte asli nama, tanpa konversi ke UTF-8 (tidak ada U+FFFD pengganti)
        let bytes = name.as_encoded_bytes();
        let start = u32::try_from(self.name_pool.len()).expect("name_pool melebihi u32");
        let len = u16::try_from(bytes.len()).expect("nama melebihi 65.535 byte");
        self.name_pool.extend_from_slice(bytes);
        (start, len)
    }

    // mengambil byte nama sebuah node dari name_pool.
    // Aman dari panic: start dan len selalu batas utuh dari satu nama yang ditulis push_name.
    fn name_bytes(&self, node: &Node) -> &[u8] {
        let start = node.name_start as usize;
        let end = start + node.name_len as usize;
        &self.name_pool[start..end]
    }

    // mengambil nama sebagai &OsStr, dipakai untuk merekonstruksi path.
    fn name(&self, node: &Node) -> &OsStr {
        // SAFETY: byte ini berasal persis dari OsStr::as_encoded_bytes() pada proses dan
        // platform yang sama (lihat push_name), dan selalu diambil utuh satu nama,
        // tidak pernah dipotong di tengah.
        unsafe { OsStr::from_encoded_bytes_unchecked(self.name_bytes(node)) }
    }

    fn insert_folder(&mut self, parent: Option<u32>, name: &OsStr) -> u32 {
        let (name_start, name_len) = self.push_name(name);
        self.list_folders.push(Node {
            name_start,
            name_len,
            parent_index: parent,
        });
        u32::try_from(self.list_folders.len() - 1).expect("jumlah folder melebihi u32")
    }

    fn insert_file(&mut self, parent: u32, name: &OsStr) {
        let (name_start, name_len) = self.push_name(name);
        self.list_files.push(Node {
            name_start,
            name_len,
            parent_index: Some(parent),
        });
    }

    // mengembalikan path folder
    fn folder_path(&self, mut i: u32) -> PathBuf {
        let mut parts: Vec<&OsStr> = Vec::new();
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
    pub fn single_thread_scan(root: &Path) -> Self {
        dfs_scan(root)
    }
    pub fn multi_thread_scan(root: &Path) -> Self {
        multithread_scan_dfs(root)
    }

    pub fn file_count(&self) -> usize {
        self.list_files.len()
    }

    pub fn folder_count(&self) -> usize {
        self.list_folders.len()
    }

    pub fn file_name(&self, i: usize) -> &[u8] {
        self.name_bytes(&self.list_files[i])
    }

    pub fn file_path(&self, i: &usize) -> PathBuf {
        let f = &self.list_files[*i];
        let mut p = self.folder_path(f.parent_index.expect("file selalu punya parent"));
        p.push(self.name(f));
        p
    }
}

/// DFS iteratif single-thread dengan `Vec` sebagai stack.
fn dfs_scan(root: &Path) -> Tree {
    let mut tree = Tree::default();
    // menambahkan direktori root ke pohon yang mengembalikan index nya
    let root_idx = tree.insert_folder(None, &root.as_os_str());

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

struct Shared {
    tree: Tree,
    stack: Vec<(PathBuf, u32)>, // folder yang menunggu dibaca
    active: usize,              // jumlah worker yang sedang membaca folder
}

fn worker(shared: &Mutex<Shared>, cv: &Condvar) {
    // buffer lokal, kapasitasnya dipakai ulang antar folder
    let mut files: Vec<OsString> = Vec::new();
    let mut dirs: Vec<(OsString, PathBuf)> = Vec::new();

    loop {
        // FASE 1 (pegang lock): ambil satu pekerjaan
        let (dir, dir_index) = {
            let guard = shared.lock().unwrap();
            // tidur selama stack kosong TAPI masih ada yang bisa menghasilkan kerjaan
            let mut s = cv
                .wait_while(guard, |s| s.stack.is_empty() && s.active > 0)
                .unwrap();
            // stack kosong dan active == 0: seluruh scan selesai
            let Some(job) = s.stack.pop() else { return };
            s.active += 1;
            job
        }; // lock dilepas di sini

        // FASE 2 (tanpa lock): semua syscall terjadi paralel
        //melakukan eksplorasi pada satu percabangan
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let Ok(ft) = entry.file_type() else { continue };
                if ft.is_dir() {
                    dirs.push((entry.file_name(), entry.path()));
                } else if ft.is_file() {
                    files.push(entry.file_name());
                }
            }
            //bagaimana jika melakukan perbangan lagi sampai bottom berdasarkan hanya semua dari dirs?
        }

        // FASE 3 (pegang lock): commit hasil satu folder sekaligus
        let wake = {
            let mut guard = shared.lock().unwrap();
            let s = &mut *guard;
            let found_dirs = !dirs.is_empty();

            for name in files.drain(..) {
                s.tree.insert_file(dir_index, &name);
            }
            for (name, path) in dirs.drain(..) {
                let idx = s.tree.insert_folder(Some(dir_index), &name);
                s.stack.push((path, idx));
            }

            // dikurangi SETELAH anak-anaknya masuk stack
            s.active -= 1;
            found_dirs || (s.active == 0 && s.stack.is_empty())
        };

        // bangunkan worker lain kalau ada kerjaan baru, atau kalau sudah selesai
        if wake {
            cv.notify_all();
        }
    }
}
fn multithread_scan_dfs(root: &Path) -> Tree {
    let threads = thread::available_parallelism().map_or(4, NonZeroUsize::get);
    multithread_scan_with(root, threads)
}

fn multithread_scan_with(root: &Path, threads: usize) -> Tree {
    let mut tree = Tree::default();
    let root_idx = tree.insert_folder(None, &root.as_os_str());

    let shared = Mutex::new(Shared {
        tree,
        stack: vec![(root.to_path_buf(), root_idx)],
        active: 0,
    });
    let cv = Condvar::new();

    thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| worker(&shared, &cv));
        }
    }); // otomatis join semua worker

    shared.into_inner().unwrap().tree
}
