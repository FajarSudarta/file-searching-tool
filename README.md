# file-searching-tool
Sebuah alat berbasis Commnad-Line Interface untuk melakukan pencarian file pada filesystem di sistem operasi.
tool CLI ini ditulis menggunakan Bahasa Pemrograman Rust.

Implementasi dan kombinasi 2 Algoritma sebagai 2 jenis peran.
# Ide Dasar
 JIka di Visualisasikan Direktori pada filesystem, mirip dengan struktur data Tree.
Maka dari struktur data tree bisa digunakan untuk menyimpan hasil indexing dari nama - nama folder direktori dan beserta juga nama file. 

<!--Perhatian: Ide dasar yang dijelaskan akan berbeda dengan implementasi secara mekanisme dan alur.
dikarenakan optimasi alokasi memori.-->

## Representasi data (Struktur) 

Akan ada dua tipe data struktur (Struct) yang merepresentasikan dari data, yang berperan dalam menyimpan hasil indexing.
### Tree
tree menyimpan dua atribut:
1. list_folders : tipe data array dinamis yang menyimpan Struct Node 
2. list_files :  tipe data array dinamis yang menyimpan Struct Node 
### Node
Node menyimpan 2 atribut.
1. Nama Folder / File (String):  Mentimpan nama folder atau bisa juga nama file sebagai String.
2. Parent_Index (Option<u32>): Menyimpan alamat index dari file / folder tersenut berada.


mengembalikan full path dari sebuah file, dengan cara me rekonstruksi melalui penelurusan dari parent_index. 

## Indexing
Alat Command Line ini mengimplementasikan Algoritma Depth-First-Search untuk melakukan indexing direktori yang ada di filesystem.

## Matching
Alat CLi ini mengimpelementasikan Knutt-Moore-Pratt dan Naive Matching sebagai algoritma pencocokan string.  

Implementasi Depth-First-Search sebagai Indexing.
dan Naive dan Knutt-Moore-Pratt Matching sebagai String Mathing.
