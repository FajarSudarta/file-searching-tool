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

//Versi terbaru dari kmp string matching menghilangkan alokasi berulang per matching.
// Dengan cara membuat objek strct tersendiri untuk matching yang menyimpan lps dan pola yang mau di matching.
pub struct KmpPattern {
    pattern: Vec<u8>,
    lps: Vec<usize>,
}
impl KmpPattern {
    pub fn new(pattern: &[u8]) -> Self {
        let mut lps = vec![0; pattern.len()];
        build_lps(pattern, &mut lps);

        Self {
            pattern: pattern.to_vec(),
            lps,
        }
    }
    pub fn contains(&self, hay: &[u8]) -> bool {
        // Algoritma KMP menggunakan
        // self.pattern dan self.lps
        let n = hay.len();
        let m = self.pattern.len();

        // Tangani kasus edge-case jika pattern kosong atau lebih panjang dari teks
        if m == 0 {
            return true;
        }
        if m > n {
            return false;
        }

        let mut i = 0;
        let mut j = 0;

        while i < n {
            if self.pattern[j] == hay[i] {
                i += 1;
                j += 1;
            }

            // FASE BERHASIL: Seluruh karakter pattern cocok
            if j == m {
                return true;
            } else if i < n && self.pattern[j] != hay[i] {
                if j != 0 {
                    j = self.lps[j - 1];
                } else {
                    i += 1;
                }
            }
        }

        false
    }
}
fn build_lps(pat: &[u8], out: &mut [usize]) {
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
    use crate::string_matching::KmpPattern;

    use super::naive_contains;

    #[test]
    fn cocok_di_awal_tengah_akhir() {
        assert!(naive_contains(b"main.rs", b"main"));
        assert!(naive_contains(b"my_main.rs", b"main"));
        assert!(naive_contains(b"lib.rs", b".rs"));

        let kmp_obj = KmpPattern::new(b"main");
        assert!(kmp_obj.contains(b"main.rs"));
        assert!(kmp_obj.contains(b"my_main.rs"));
        assert!(kmp_obj.contains(b"mainlib.rs"));
    }

    #[test]
    fn tidak_cocok() {
        assert!(!naive_contains(b"lib.rs", b"main"));
        assert!(!naive_contains(b"ab", b"abc")); // pola lebih panjang dari teks
        assert!(!naive_contains(b"Main.rs", b"main")); // case-sensitive

        let kmp_obj = KmpPattern::new(b"main");
        assert!(kmp_obj.contains(b"lib.rs"));
        assert!(kmp_obj.contains(b"mai")); // pola lebih panjang dari teks
        assert!(kmp_obj.contains(b"Main")); // kasus sensitif
    }

    #[test]
    fn pola_kosong_selalu_cocok() {
        assert!(naive_contains(b"apa saja", b""));
        assert!(naive_contains(b"", b""));

        let kmp_obj = KmpPattern::new(b"");
        assert!(kmp_obj.contains(b"apa saja"));
        assert!(kmp_obj.contains(b""));
    }
}
