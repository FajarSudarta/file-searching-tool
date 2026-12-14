//! Algoritma string matching untuk mencari nama file di index.
//!
//! Saat ini baru Naive. Kalau nanti mau menambah algoritma lain
//! (misalnya KMP atau Boyer-Moore), taruh di modul ini juga.

/// Naive string matching: geser pola satu per satu, bandingkan byte per byte.
///
/// Pola kosong selalu dianggap cocok.
// Indeks eksplisit sengaja dipertahankan supaya langkah algoritmanya terlihat jelas.
#[allow(clippy::needless_range_loop)]
pub fn naive_contains(hay: &[u8], pat: &[u8]) -> bool {
    if pat.len() > hay.len() {
        return false;
    }
    'geser: for i in 0..=hay.len() - pat.len() {
        for j in 0..pat.len() {
            if hay[i + j] != pat[j] {
                continue 'geser;
            }
        }
        return true;
    }
    false
}
#[allow(clippy::needless_range_loop)]
pub fn kmp_str_matching(hay: &[u8], pat: &[u8]) -> bool {
    let n = hay.len();
    let m = pat.len();

    // Tangani kasus edge-case jika pattern kosong atau lebih panjang dari teks
    if m == 0 {
        return true;
    }
    if m > n {
        return false;
    }

    let mut out_lps = vec![0; m];
    lps(pat, &mut out_lps);

    let mut i = 0;
    let mut j = 0;

    while i < n {
        if pat[j] == hay[i] {
            i += 1;
            j += 1;
        }

        // FASE BERHASIL: Seluruh karakter pattern cocok
        if j == m {
            return true;
        } else if i < n && pat[j] != hay[i] {
            if j != 0 {
                j = out_lps[j - 1];
            } else {
                i += 1;
            }
        }
    }

    false
}
fn lps(pat: &[u8], out: &mut [usize]) {
    let m = pat.len();

    // Logika pengisian array LPS (Longest Prefix Suffix)
    let mut j = 0;
    let mut i = 1;
    while i < m {
        if pat[i] == pat[j] {
            j += 1;
            out[i] = j;
            i += 1;
        } else {
            if j != 0 {
                j = out[j - 1]
            } else {
                out[i] = 0;
                i += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::string_matching::kmp_str_matching;

    use super::naive_contains;

    #[test]
    fn cocok_di_awal_tengah_akhir() {
        assert!(naive_contains(b"main.rs", b"main"));
        assert!(naive_contains(b"my_main.rs", b"main"));
        assert!(naive_contains(b"lib.rs", b".rs"));

        assert!(kmp_str_matching(b"main.rs", b"main"));
        assert!(kmp_str_matching(b"my_main.rs", b"main"));
        assert!(kmp_str_matching(b"lib.rs", b".rs"));
    }

    #[test]
    fn tidak_cocok() {
        assert!(!naive_contains(b"lib.rs", b"main"));
        assert!(!naive_contains(b"ab", b"abc")); // pola lebih panjang dari teks
        assert!(!naive_contains(b"Main.rs", b"main")); // case-sensitive

        assert!(!kmp_str_matching(b"lib.rs", b"main"));
        assert!(!kmp_str_matching(b"ab", b"abc")); // pola lebih panjang dari teks
        assert!(!kmp_str_matching(b"Main.rs", b"main")); // case-sensitive
    }

    #[test]
    fn pola_kosong_selalu_cocok() {
        assert!(naive_contains(b"apa saja", b""));
        assert!(naive_contains(b"", b""));
        assert!(kmp_str_matching(b"apa saja", b""));
        assert!(kmp_str_matching(b"", b""));
    }
}
