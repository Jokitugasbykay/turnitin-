# Panduan integrasi mendatang

Gunakan README untuk membangun artefak. Keluaran tunggal menyematkan Wasm dan aset. Pastikan kebijakan konten host mengizinkan modul dan gaya tersemat serta WebAssembly. Bila diperlukan, pisahkan kembali aset melalui pack.rs dan sesuaikan penghubung browser. Selaraskan router fragmen dengan router situs induk sebelum menyematkan modul. Isolasi CSS global dan tangani mount satu kali.

| Batas simulasi | Lokasi | Penggantian saat integrasi |
| --- | --- | --- |
| Identitas | App::dispatch, enter dan reset | Gunakan sesi situs yang telah ada dan ID stabil, hapus pemilihan peran demo |
| Deklarasi dan bukti | Draft, evidence::check, src/dom.js | Ganti URL blob dengan referensi privat tervalidasi dan simpan deklarasi terpisah |
| Klaim | Session::submit, Session::mine | Pemetaan ID dan status layanan, penanganan retry dan idempotensi |
| Keputusan | Session::review | Terapkan izin, alasan, konflik perubahan dan riwayat dari layanan resmi |
| Kuota | Reward::next | Ambil status, sisa dan jadwal reset dari aturan yang disetujui |

Session saat ini merupakan implementasi mock sinkron. Untuk integrasi asinkron, kirim hasil sukses atau gagal ke dispatcher sesudah respons layanan. Jangan menetapkan status final berdasarkan klik lokal. Ganti LINK sebelum membuka kampanye. Hilangkan akses admin demo dan profil contoh pada konfigurasi produksi.
