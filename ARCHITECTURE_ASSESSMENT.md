# Arsitektur

Pilihan pemilik adalah frontend Rust yang dikompilasi ke WebAssembly. Paket Cargo terpisah mempertahankan aset visual tanpa ketergantungan runtime Next.js. Rust memiliki state sesi, transisi dan pembentukan tampilan. Modul JavaScript memetakan event browser dan operasi asinkron. Alat pack menghasilkan dokumen pemuat saat build. Browser memerlukan JavaScript dan WebAssembly.
