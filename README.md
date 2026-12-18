# JOKI.IN • Christmas Special 2026

Frontend Rust dan WebAssembly untuk acara Free Turnitin Check. Tidak ada aplikasi server baru atau layanan produksi. Sumber utama ada di src/lib.rs, src/model.rs dan src/view.rs.

## Menjalankan di komputer

Dari direktori yang berisi Cargo.toml, gunakan Rust melalui rustup. Versi yang diuji adalah Rust 1.90.0.

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked
cargo run --locked --bin pack
```

Perintah terakhir menjalankan pengemas lokal dan membangun modul Wasm versi release. Folder dist/ siap dilayani melalui HTTP sebagai situs statis. Misalnya, di Windows dengan Python terpasang jalankan perintah ini.

```powershell
py -m http.server 7933 --bind 127.0.0.1 --directory dist
```

Di Linux atau macOS ganti py dengan python3. Kunjungi http://127.0.0.1:7933/ dan hentikan pratinjau dengan Ctrl+C. Membuka berkas dari file:// tidak didukung karena browser harus memuat modul Wasm.

## Isi repositori

- Cargo.toml dan Cargo.lock berada langsung di akar proyek. Tidak ada dependensi crate eksternal.
- src/model.rs menangani draf tiga grup, riwayat, keputusan, hadiah, serta data contoh.
- src/view.rs merender seluruh antarmuka dari Rust. Nilai masukan di-escape sebelum digunakan dalam markup.
- src/lib.rs menangani perintah, rute fragmen dan dialog. src/browser.rs adalah antarmuka memori WebAssembly.
- src/evidence.rs memeriksa ekstensi, MIME jika ada, ukuran, tanda pengenal biner dan dimensi awal PNG.
- src/dom.js menghubungkan WebAssembly ke DOM, dialog, clipboard dan pemilih berkas. Browser memeriksa dekode gambar, dimensi serta membuat pratinjau lokal.
- src/bin/pack.rs adalah alat build, bukan layanan web. Ia menghasilkan berkas pemuat index.html, modul turnitin_free.wasm dan menyalin aset. Seluruh UI kampanye muncul dari kode Rust.
- styles/ dan assets/ mempertahankan dua tema, logo dan warna situs JOKI.IN. Tipografi Plus Jakarta Sans, ikon Lucide dan lisensi terkait disertakan. Merek JOKI.IN dan Google tetap milik pemegang masing-masing.
- tests/campaign.rs memuat pengujian Rust. tests/journeys.mjs adalah tes opsional Playwright, bukan dependensi aplikasi.

## GitHub dan hosting

Gunakan isi ZIP sumber di root repositori frontend yang dituju. Simpan perubahan di branch terpisah bila repositori sudah berisi versi lama. Mengunggah berkas ke direktori yang sudah berisi Next.js tidak menghapus berkas lama. Jangan campurkan bundel HTML lama atau direktori dist/ ke sumber ini.

Pada host statis yang menyediakan rustup dan Cargo, gunakan perintah build di bawah dan pilih dist sebagai direktori publikasi. Jika menggunakan ZIP hasil build, ekstrak dan layani isinya langsung sebagai aset statis. Server statis perlu melayani .wasm sebagai application/wasm. Paket tidak melakukan push atau deploy.

```sh
rustup target add wasm32-unknown-unknown && cargo run --locked --bin pack
```

## Skenario demo

1. Klik Coba Klaim Gratis dan pilih profil demo. Untuk mencoba kondisi gagal, centang simulasi gagal sebelum masuk.
2. Tandai tiga pernyataan. Tombol Salin hanya menyalin tautan contoh. Tidak ada verifikasi berbagi melalui browser.
3. Pilih contoh di setiap grup atau gunakan PNG/JPEG fiktif. Jangan masukkan data pribadi. Angka 5 MB dan 20 megapiksel adalah batas demonstrasi.
4. Tinjau dan kirim klaim, lihat status, lalu buka admin demo di tab yang sama. Cari Nara Putri dan periksa bukti.
5. Tolak dengan alasan, perbaiki dan ajukan ulang, atau setujui. Kembali ke dasbor untuk mencoba status pencatatan, aktivasi, kuota habis dan reset.

## Batas layanan

Semua identitas dan keputusan bersifat simulasi. State hanya hidup selama tab aktif dan hilang saat refresh. Tidak ada upload ke jaringan, Google OAuth, R2, pemrosesan TURNITIN, pembayaran, akses admin asli, ataupun perubahan database. Tidak ada jaminan keamanan dari validasi klien. Aturan bisnis akhir tetap memerlukan persetujuan pemilik. Sebelum integrasi, gunakan otorisasi server, kepemilikan bukti, validasi biner, proteksi duplikasi dan rekonsiliasi dari layanan JOKI.IN yang telah diverifikasi.
