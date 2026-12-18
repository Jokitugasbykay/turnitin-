# JOKI.IN Christmas Special 2026

**Buka index.html di browser** untuk melihat desain dan mencoba alur mahasiswa serta admin. Aplikasi ini ditulis dalam Rust dan dikompilasi ke WebAssembly. Semua aset, modul Wasm dan penghubung browser sudah tertanam di berkas tersebut. Tidak perlu Cargo atau server untuk melihat hasilnya.

## GitHub Pages

1. Ekstrak ZIP. Di Settings → Pages, periksa branch dan folder yang diterbitkan oleh Pages.
2. Jika pengaturan memakai main dan / (root), tempatkan index.html di direktori paling atas branch main, sejajar dengan README.md. Jika memakai /docs, taruh index.html di dalam docs. Jika memakai workflow sendiri, pastikan hasil publikasinya memuat index.html di akar artefak.
3. Satu berkas index.html cukup untuk menampilkan situs. Simpan juga sumber Rust dalam repositori agar mudah direvisi. Gabungkan perubahan melalui branch kerja jika ada kode lama yang perlu dipertahankan.
4. Sesudah perubahan terbit, buka halaman utama situs dan uji tombol Coba Klaim Gratis. Jika yang tampil masih README, periksa kembali nama index.html, lokasi file dan hasil build Pages. Hindari mengunggah file ZIP mentah atau meletakkan index.html satu folder terlalu dalam.

Lihat [panduan GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/creating-a-github-pages-site). Paket ini tidak mengubah pengaturan atau memublikasikan situs.

## Mengubah desain

- styles/tokens.css memusatkan palet, tema, jenis huruf, jarak dasar dan bentuk panel.
- styles/base.css mengatur navigasi, tombol, dialog dan notifikasi. Tata letak halaman ada di styles/home.css dan styles/dashboard.css.
- src/content.rs memuat langkah, persyaratan dan FAQ. src/view.rs membentuk halaman dan komponen.
- src/lib.rs menangani perintah dan perpindahan halaman. src/model.rs mengatur klaim dan contoh lokal. src/evidence.rs memeriksa berkas.
- src/browser.rs mengatur komunikasi dengan Wasm. src/dom.js menghubungkan DOM, dialog, clipboard dan pratinjau lokal.
- src/bin/pack.rs mengemas semuanya. Jangan menyunting index.html secara manual karena akan ditimpa saat menjalankan build dengan opsi --pages.

## Build ulang setelah revisi

Rust 1.90.0 diuji melalui rustup. Tidak ada dependensi crate eksternal. Dari direktori Cargo.toml jalankan perintah berikut.

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked
cargo run --locked --bin pack -- --pages
```

Hasil di dist/index.html disalin ke index.html di akar proyek. Tanpa opsi --pages hanya dist/index.html yang ditulis. Tidak ada push atau deployment. Panduan tes opsional ada di TEST_REPORT.md.

## Mencoba demo

1. Pilih Coba Klaim Gratis, kemudian Lanjutkan ke demo Google. Gunakan profil Nara Putri. Centang opsi gagal masuk untuk menguji pesan error.
2. Centang ketiga grup, lalu pilih Pakai contoh pada setiap grup. Jangan gunakan data pribadi. Salin hanya menyalin tautan contoh.
3. Tinjau dan kirim klaim. Pilih Lihat status klaim lalu Buka admin demo di tab yang sama.
4. Cari Nara, buka bukti dan berikan keputusan. Penolakan memerlukan catatan. Coba perbaiki bukti dari dasbor mahasiswa lalu ajukan ulang.
5. Setelah disetujui, gunakan kartu hadiah untuk melihat tahap aktivasi, kuota habis dan reset. Untuk mengulang sesi, pilih Keluar atau muat ulang.

Semua identitas, keputusan dan hadiah bersifat simulasi. Tidak ada OAuth, unggahan jaringan, database, uang, layanan Turnitin atau penyimpanan produksi. Prototipe hanya memakai memori tab. Nama dan logo mengikuti pemegang merek masing-masing. Informasi lisensi font dan ikon ada di assets serta di bagian credits pada hasil build.
