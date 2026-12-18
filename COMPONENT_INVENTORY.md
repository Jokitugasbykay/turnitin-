# Komponen di src/view.rs

| Fungsi | Tanggung jawab |
| --- | --- |
| render, home | Kerangka, navigasi, penawaran, petunjuk, FAQ dan footer |
| icon, sparkle, snow | Ikon dan ornamen musiman |
| dashboard, tasks, slot | Halaman mahasiswa, progres, bukti dan hadiah |
| preview, proofs | Pratinjau lokal dan tinjauan berkas |
| queue, person, history, badge | Antrean, identitas contoh, riwayat dan status |
| modal, btn, disabled | Dialog interaktif, tindakan dan prasyarat |

Perintah ditangani App::dispatch di src/lib.rs. src/dom.js menangani kaitan dengan API browser.
