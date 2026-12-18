# file-searching-tool
Sebuah alat berbasis Command-Line Interface yang di tulis menggunakan Bahasa Pemrograman Rust, untuk melakukan pencarian file pada filesystem di sistem operasi.

Implementasi dan kombinasi 2 jenis Algoritma sebagai  jenis peran masing masing.
# Ide Dasar
 Jika di Visualisasikan Direktori pada filesystem, mirip dengan struktur data Tree.
Maka dari struktur data tree bisa digunakan untuk menyimpan hasil indexing dari nama - nama folder direktori dan beserta juga nama file. 

Perhatian: Ide dasar yang dijelaskan berbeda dengan implementasi secara mekanisme dan alur.
dikarenakan optimasi alokasi memori.

semua Node pada Struktur data tree disusun dalam array, keterhubungan antar folder dan file dihubungkan melalui atributnya yaitu parent_index.


## Representasi data (Struktur) 

Akan ada dua tipe data struktur (Struct) yang merepresentasikan dari data, yang berperan dalam menyimpan hasil indexing.
### Tree
tree menyimpan dua atribut:
1. list_folders : tipe data array dinamis yang menyimpan Struct Node 
2. list_files :  tipe data array dinamis yang menyimpan Struct Node 

Berguna untuk membedakan mana yang merupakan file atau folder dibedakan di variable mana dimasukkan.

### Node
Node menyimpan 2 atribut.
1. Nama Folder / File (String):  Mentimpan nama folder atau bisa juga nama file sebagai String.
2. Parent_Index (Option<u32>): Menyimpan alamat index dari file / folder tersenut berada.


dalam mengembalikan full path dari sebuah file,alat ini bekerja dengan cara me-rekonstruksi melalui penelurusan dari parent_index pada Node.

## Peran Indexing
Alat Command Line ini mengimplementasikan Algoritma Depth-First-Search untuk melakukan indexing direktori yang ada di filesystem.
Algoritma DFS berperan dalam melakukan penelusuran ke semua direktori sampai dasar dari filesystem.

## Peran Matching
Alat CLi ini mengimpelementasikan Knutt-Moore-Pratt dan Naive Matching sebagai algoritma pencocokan string.

Ketika melakukan matching string, algoritma matching hanya akan berfokus pada mencocokkan string yang ada pada list_files yang ada pada struktur data Tree.
Sehingga sisanya ketika suaut node pada list_files terpilih atau termasuk dalam klasifikasi matching, Node hanya perlu merekonstruksi direktori fuill path berdasrkan parent index.


perubahan 123
