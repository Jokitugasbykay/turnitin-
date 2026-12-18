# Hasil pengujian Rust dan WebAssembly

Rust 1.90.0. Format, Clippy native dan Clippy wasm32 dengan peringatan sebagai error lulus. Kompilasi release menghasilkan turnitin_free.wasm.

Delapan tes Rust lulus. Pengujian meliputi tamu, kelengkapan deklarasi dan pratinjau, duplikasi, pengajuan ulang beserta riwayat, isolasi hadiah, validasi berkas palsu dan terlalu besar, filter serta escaping, dan penghapusan sesi.

Chromium 141.0.7390.0 menjalankan alur penuh pada 390 dan 1280 piksel. Pengujian mencakup tema, fokus tautan lompat, Escape, pengurangan gerakan, FAQ, masuk demo, penyalinan tanpa centang otomatis, penolakan berkas palsu, JPEG, PNG, drag and drop, ganti dan hapus, pengajuan, filter kosong, pratinjau admin, penolakan, revisi, persetujuan, aktivasi, kuota habis, reset dan keluar. Simulasi gagal masuk diuji pada 390 piksel. Tidak ada permintaan HTTP lintas origin atau galat halaman yang tidak tertangani selama kedua alur.

Pemeriksaan tambahan lebar dokumen pada rute beranda, admin dan dasbor tanpa sesi di 320, 360, 375, 414, 768, 820, 1024 dan 1440 piksel lulus. Belum diuji dengan perangkat fisik, pembaca layar, Firefox atau Safari. Hasil ini tidak menyatakan kepatuhan penuh WCAG.

## Mengulang

Jalankan perintah README untuk build dan pratinjau di port 7933. Untuk uji browser opsional, dari terminal kedua di akar proyek jalankan perintah berikut. Node hanya diperlukan untuk Playwright.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --lib --target wasm32-unknown-unknown -- -D warnings
npm install --no-save --package-lock=false playwright@1.56.1
npx playwright install chromium
node tests/journeys.mjs
```
