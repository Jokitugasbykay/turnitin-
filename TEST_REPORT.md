# Uji versi kandidat desain

- Rust 1.90.0, kompilasi release wasm32-unknown-unknown, cargo fmt dan Clippy dengan peringatan sebagai error untuk native dan Wasm.
- Sembilan tes Rust mencakup pengemasan Base64, login sebagai prasyarat, kelengkapan draf, duplikasi, revisi, pemisahan hadiah, validasi bukti, escaping dan reset.
- Chromium 141.0.7390.0 menjalankan alur pada 390 dan 1280 piksel dari server statis lokal di jalur /turnitin-/. Pemeriksaan meliputi navigasi, tema, fokus awal, pengurangan gerakan, FAQ, Escape, masuk demo, kesalahan autentikasi di mobile, salin, deklarasi, berkas palsu, PNG, JPEG, drag and drop, ganti, hapus, pengajuan dan keputusan. Alur mencakup pencarian, filter, hasil kosong, pembesaran gambar, penolakan, revisi, persetujuan, aktivasi, kuota habis, reset dan keluar.
- Uji lebar tambahan pada 320, 360, 375, 414, 768, 820, 1024 dan 1440 piksel menilai luapan horizontal pada rute beranda, admin dan dasbor tanpa sesi.
- axe-core 4.10.3 memeriksa beranda, login, mahasiswa, admin dan dialog peninjau pada tema gelap serta terang melalui file lokal.
- Tidak termasuk sertifikasi WCAG, perangkat fisik, pembaca layar, Safari, Firefox, layanan produksi atau verifikasi deployment GitHub.

## Menjalankan kembali

Gunakan langkah build README. Untuk uji browser opsional jalankan perintah berikut di akar proyek dengan Node dan Python tersedia. Di Windows, python3 dapat diganti py.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --lib --target wasm32-unknown-unknown -- -D warnings
npm install --no-save --package-lock=false playwright@1.56.1 axe-core@4.10.3
npx playwright install chromium
node tests/contrast.mjs
python3 -m http.server 7933 --bind 127.0.0.1 --directory dist
```

Di terminal kedua, jalankan node tests/journeys.mjs. Secara default tes memakai http://127.0.0.1:7933/. Gunakan variabel TEST_URL untuk alamat lokal lain, termasuk subdirektori bila diuji di situ.

## Hasil

Format, Clippy, build dan 9 tes Rust lulus. Kedua alur Chromium serta pemeriksaan lebar lulus. Tidak ada permintaan HTTP lintas origin atau error browser yang tidak ditangani selama alur. Sepuluh pemeriksaan otomatis axe tidak melaporkan pelanggaran.
