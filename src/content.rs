//! Owner-editable campaign copy. Demo rules here are not production terms.
pub const STEPS: [(&str,&str,&str);3]=[
    ("Share2","Bagikan tautan","Masuk dengan profil demo. Salin tautan kampanye dan tandai tiga grup sebagai pernyataan berbagi."),
    ("Images","Lampirkan bukti","Pilih satu tangkapan layar untuk setiap grup. Kamu bisa memakai gambar contoh yang tersedia."),
    ("Gift","Ajukan klaim","Periksa kembali buktimu. Setelah peninjau menyetujui klaim, coba aktifkan hadiah di dasbor.")
];
pub const RULES: [(&str, &str); 4] = [
    ("GraduationCap", "Cukup login untuk mulai."),
    ("Share2", "Bagikan ke tiga grup yang berbeda."),
    (
        "Images",
        "Kirim bukti dalam bentuk JPG tanpa diedit atau di-crop per grup.",
    ),
    (
        "ShieldCheck",
        "Samarkan nama, nomor, dan isi percakapan pribadi.",
    ),
];
pub const FAQ:[(&str,&str);6]=[
("Apa yang saya dapatkan?","Kampanye ini menawarkan cek kemiripan tulisan dengan Turnitin secara gratis. Dalam simulasi ini kamu bisa mencoba alur klaim tanpa mengirim dokumen akademik."),
("Apakah harus menggunakan email kampus?","Ketentuan email belum ditetapkan. Untuk mencoba alur ini, cukup pilih profil mahasiswa contoh."),
("Haruskah saya mengirim tautan sekarang?","Tidak perlu. Tautan di sini hanya contoh. Kamu bisa menandai tiga grup untuk mencoba alurnya. Situs tidak memeriksa apakah pesan benar-benar terkirim."),
("Bukti apa yang perlu disiapkan?","Siapkan satu gambar PNG atau JPEG per grup. Batas untuk simulasi adalah 5 MB dan 20 megapiksel per gambar. Pakai gambar contoh agar data pribadi tetap aman."),
("Kapan kuota diperbarui?","Jumlah kuota mingguan dan jadwal pembaruan belum ditetapkan. Kamu bisa mencoba simulasi kuota habis dan reset setelah klaim disetujui."),
("Bagaimana jika klaim ditolak?","Buka dasbor mahasiswa, baca catatan peninjau dan pilih Perbaiki bukti. Ganti gambar yang perlu diperbaiki lalu ajukan kembali.")
];
