use super::{App, Modal};
use crate::model::*;
use std::fmt::Write;
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn icon(id: &str) -> String {
    format!(
        r##"<svg aria-hidden="true" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><use href="./assets/icons.svg#{id}"/></svg>"##
    )
}
fn sparkle(size: u32) -> String {
    format!(
        r#"<svg aria-hidden="true" width="{size}" height="{size}" viewBox="0 0 40 40" fill="currentColor"><path d="M20 0C22 16 24 18 40 20C24 22 22 24 20 40C18 24 16 22 0 20C16 18 18 16 20 0"/></svg>"#
    )
}
fn snow(tag: &str) -> String {
    let mut h = String::from("<div class='winter' aria-hidden='true'>");
    for i in 0..148u32 {
        let x = (i * 7134 + i * i * 140) % 10000;
        let y = (i * 3980 + i * i * 88) % 10000;
        let s = 1 + i % 4;
        write!(h,"<i style='left:{}%;top:{}%;width:{s}px;height:{s}px;animation-delay:-{}s;opacity:.{}'></i>",x as f32/100.,y as f32/100.,i as f32*0.36,2+i%5).unwrap();
    }
    for (x, y, s) in [
        (2, 35, 16),
        (46, 13, 13),
        (49, 42, 24),
        (93, 30, 32),
        (95, 63, 12),
        (51, 71, 15),
        (6, 77, 12),
        (88, 12, 14),
        (54, 18, 21),
        (42, 87, 19),
    ] {
        write!(h, "<b style='left:{x}%;top:{y}%'>{}</b>", sparkle(s)).unwrap();
    }
    write!(h,"<svg class='forest' viewBox='0 0 1440 220' preserveAspectRatio='none'><defs><path id='tree{tag}' d='M0 0L-9 23L-5 21L-14 37L-8 35L-20 54L-12 51L-24 70L-14 66L-31 88L-3 82L-3 100H3V82L30 88L14 66L24 70L12 51L20 54L8 35L14 37L5 21L9 23Z'/></defs>").unwrap();
    for i in 0..142 {
        let x = (i * 457) % 1520 - 35;
        let edge = ((x as f32 - 720.).abs() / 720.).powi(5);
        let height = (30 + (i * 83) % 91) as f32 * (0.42 + edge * 1.12);
        let (fill, opacity) = if i % 2 == 0 {
            ("#407262", 0.35)
        } else {
            ("#042f2c", 0.92)
        };
        write!(h,"<use href='#tree{tag}' fill='{fill}' opacity='{opacity}' transform='translate({x} {}) scale({})'/>",228.-edge*35.-height+(i%3) as f32*8.,height/100.).unwrap();
    }
    h + "</svg></div>"
}
fn person(name: &str) -> String {
    let initials: String = name
        .split_whitespace()
        .filter_map(|p| p.chars().next())
        .collect();
    let first = name
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase();
    format!("<div class='person'><span class='avatar'>{initials}</span><div><strong>{name}</strong><small>{first}@example.invalid</small></div></div>")
}
fn badge(s: Status) -> String {
    format!("<span class='badge {}'>{}</span>", s.key(), s.label())
}
fn history(c: &Claim) -> String {
    let mut list = String::from("<div class='history'><h3>Riwayat klaim</h3><ol>");
    for (action, note) in &c.history {
        write!(
            list,
            "<li><strong>{action}</strong><p>{}</p></li>",
            escape(note)
        )
        .unwrap()
    }
    list + "</ol></div>"
}
fn preview(p: &Proof, i: usize) -> String {
    format!("<button class='thumb' data-zoom='{i}' aria-label='Perbesar bukti grup {i}'><img src='{}' alt='Bukti grup {i}'>{}</button>",escape(&p.url),icon("ZoomIn"))
}
fn proofs(files: &Files) -> String {
    let mut list = String::from("<div class='proofgrid'>");
    for (i, file) in files.iter().enumerate() {
        if let Some(p) = file {
            write!(
                list,
                "<div>{}<small>Grup {}</small></div>",
                preview(p, i + 1),
                i + 1
            )
            .unwrap()
        }
    }
    list + "</div>"
}
fn disabled(off: bool) -> &'static str {
    if off {
        "disabled"
    } else {
        ""
    }
}
fn btn(cmd: &str, label: &str, variant: &str) -> String {
    format!("<button class='btn {variant}' data-cmd='{cmd}'>{label}</button>")
}
fn home(logged: bool) -> String {
    let cta = btn(
        "login",
        &format!(
            "{} {} {}",
            icon("Gift"),
            if logged {
                "Buka Dasbor"
            } else {
                "Coba Klaim Gratis"
            },
            icon("ArrowRight")
        ),
        "gold",
    );
    let mut html = format!(
        r##"<section class="hero">{}<div class="wrap heroGrid"><div class="intro">
 <div class="kicker">{} Christmas Special 2026</div>
 <h1>Cek Turnitin<br><em>Gratis<span class="stars">{}{}{}</span></em></h1>
 <p>Hadiah Natal untuk mahasiswa. Coba alur berbagi ke <strong>3 grup</strong> dan pengajuan kuota cek kemiripan tulisan.</p>
 <div class="actions">{cta}<a class="learn" href="#cara"><span>{}</span>Cara Ikut</a></div></div>
 <div class="art"><img src="./assets/campus.webp" width="1400" height="1122" alt="Kampus bersalju di dalam bola kaca Natal"></div></div></section>
 <section class="steps wrap section" id="cara"><div class="orn">{}</div><h2>Cara Ikut <em>Versi Demo</em></h2><div class="stepgrid">"##,
        snow("hero"),
        icon("Snowflake"),
        sparkle(40),
        sparkle(18),
        sparkle(12),
        icon("ArrowDown"),
        sparkle(20)
    );
    for (i,(symbol,title,copy)) in [("Share2","Bagikan tautan","Masuk dengan profil contoh dan tandai tiga grup. Kamu tidak perlu mengirim pesan."),("Images","Unggah bukti","Lampirkan tangkapan layar berformat PNG atau JPEG untuk setiap grup. Kamu juga bisa memakai contoh."),("Gift","Klaim hadiah","Coba tinjauan admin dan lihat bagaimana status hadiah berubah di dasbor.")].iter().enumerate(){
 write!(html,"<article><div class='stephead'><div class='seal'>{}</div><span>0{}</span></div><h3>{title}</h3><p>{copy}</p></article>",icon(symbol),i+1).unwrap();
 }
    html.push_str("</div></section><section class='requirements' id='syarat'><div class='wrap split'><div><div class='kicker'>Hadiah mahasiswa</div><h2>Cek kemiripan<br><em>tulisanmu</em></h2><p>Jumlah kuota, periode, dan ketentuan peserta belum ditetapkan. Gunakan demonstrasi ini untuk menjelajahi alurnya.</p></div><div class='paper'><h3>Skenario partisipasi demo</h3>");
    for (symbol, text) in [
        ("GraduationCap", "Masuk dengan akun mahasiswa fiktif."),
        (
            "Share2",
            "Tandai tiga grup sebagai simulasi berbagi tautan.",
        ),
        (
            "ShieldCheck",
            "Lampirkan gambar contoh tanpa informasi pribadi.",
        ),
        (
            "CalendarSync",
            "Tunggu persetujuan untuk melihat simulasi kuota.",
        ),
    ] {
        write!(html, "<div class='rule'>{}{text}</div>", icon(symbol)).unwrap();
    }
    html.push_str("</div></div></section><section class='wrap section split faq' id='faq'><div><div class='kicker'>FAQ</div><h2>Pertanyaan<br><em>umum</em></h2></div><div>");
    for (q,a) in [("Apa yang saya dapatkan?","Kampanye ini menawarkan kuota cek kemiripan tulisan dengan Turnitin. Demo ini tidak memproses dokumen."),("Apakah harus menggunakan email kampus?","Syarat email belum ditentukan. Di sini kamu bisa mencoba dengan profil fiktif."),("Bukti apa yang perlu disiapkan?","Gunakan contoh yang tersedia atau satu PNG atau JPEG per grup, maksimal 5 MB dan 20 megapiksel dalam demo. Hindari data pribadi."),("Kapan kuota diperbarui?","Jumlah, masa berlaku, dan frekuensi pemberian kuota belum ditetapkan."),("Bagaimana jika klaim ditolak?","Baca alasan penolakan di dasbor. Di versi demo kamu bisa memperbaiki dan mengajukan ulang."),("Apakah harus mengirim tautan?","Tidak. Tautan di sini hanya contoh. Kamu dapat mencoba seluruh alur tanpa mengirim pesan.")]{
 write!(html,"<details><summary>{q}{}</summary><p>{a}</p></details>",icon("ChevronDown")).unwrap();
 }
    format!("{html}</div></section><section class='final'>{}<div class='wrap'><h2>Siap mencoba <em>demonya?</em></h2>{cta}</div></section>",snow("end"))
}
fn slot(d: &Draft, i: usize) -> String {
    let n = i + 1;
    let mut h=format!("<div class='slot' data-slot='{i}'><strong>Grup {n}</strong><input type='file' hidden aria-label='Gambar grup {n}' accept='.png,.jpeg,.jpg,image/png,image/jpeg' data-input='{i}'>");
    if d.progress[i] > 0 {
        let pct = d.progress[i];
        write!(h,"<div class='loading' aria-live='polite'>Simulasi unggah {pct}%<progress value='{pct}' max='100' aria-label='Progres grup {n}'></progress></div>").unwrap();
    } else if let Some(p) = &d.files[i] {
        write!(h,"{}<small>{}</small><div class='row'><button class='plain' aria-label='Ganti grup {n}' data-pick='{i}'>{}Ganti</button><button class='icon red' data-cmd='remove' data-i='{i}' aria-label='Hapus grup {n}'>{}</button></div>",preview(p,n),escape(&p.name),icon("Replace"),icon("Trash2")).unwrap()
    } else {
        write!(h,"<button class='drop' data-pick='{i}' aria-label='Pilih gambar grup {n}'>{}<b>Pilih gambar</b><small>atau seret ke sini</small></button><button class='plain sample' data-cmd='sample' data-i='{i}' aria-label='Pakai contoh grup {n}'>Pakai contoh</button>",icon("ImagePlus")).unwrap()
    }
    if !d.errors[i].is_empty() {
        write!(
            h,
            "<div class='error' role='alert'>{}</div>",
            escape(&d.errors[i])
        )
        .unwrap()
    }
    h + "</div>"
}
fn tasks(d: &Draft) -> String {
    let groups = d.groups.iter().filter(|x| **x).count();
    let total = d.files.iter().flatten().count();
    let mut h=format!("<article class='paper'><div class='between'><h2>1. Bagikan tautan</h2><span class='badge'>{groups}/3 grup</span></div><p>Ini tautan contoh. Cukup tandai grup untuk simulasi. Pernyataanmu tidak diverifikasi otomatis.</p><div class='copy'><input id='link' aria-label='Tautan contoh' readonly value='{LINK}'><button class='btn' data-copy>{}Salin</button></div><div class='progress' aria-hidden='true'>",icon("Copy"));
    for g in d.groups {
        h.push_str(if g {
            "<span class='done'></span>"
        } else {
            "<span></span>"
        })
    }
    h.push_str("</div>");
    for (i, g) in d.groups.iter().enumerate() {
        write!(h,"<label class='check'><input type='checkbox' data-group='{i}' {}>Saya sudah membagikan tautan ke grup {}.</label>",if *g{"checked"}else{""},i+1).unwrap()
    }
    write!(h,"</article><article class='paper'><div class='between'><h2>2. Unggah bukti</h2><span class='badge'>{total}/3 gambar</span></div><p>Gambar tetap di tab ini. Batas demo 5 MB dan 20 megapiksel per PNG atau JPEG. Gunakan contoh tanpa data pribadi.</p><div class='proofgrid'>{}{}{}</div><button class='btn full' data-cmd='confirm' {}>Tinjau klaim {}</button>",slot(d,0),slot(d,1),slot(d,2),disabled(!d.ready()),icon("ArrowRight")).unwrap();
    if !d.ready() {
        h.push_str("<small class='center'>Lengkapi tiga pernyataan dan tiga bukti untuk melanjutkan.</small>")
    }
    h + "</article>"
}
fn dashboard(s: &Session) -> String {
    if !s.signed_in {
        return format!("<div class='wrap workspace'><h1>Dasbor mahasiswa</h1><p>Gunakan profil demo untuk melihat klaim.</p>{}</div>",btn("login","Masuk ke demo",""));
    }
    let stage = s.stage();
    let (status, next) = s.reward.labels();
    let active = s.reward == Reward::Active;
    let empty = s.reward == Reward::Empty;
    let mut h=format!("<div class='wrap workspace'><div class='between'><h1>Dasbor mahasiswa</h1><span class='badge'>Simulasi lokal</span></div><div class='board'><aside><article class='paper'>{}<p class='eligible'>{}Memenuhi syarat demo</p><small>Status klaim</small><strong aria-live='polite'>{stage}</strong></article><article class='reward'><div class='kicker'>Hadiahmu</div><h2>Cek Turnitin Gratis</h2><span class='badge'>{status}</span><div class='quota'>Kuota contoh<strong>{}</strong></div><div class='meter'><span style='width:{}%'></span></div><small>{} Jumlah, masa berlaku, dan jadwal reset belum ditetapkan.</small>",person(STUDENT),icon("Check"),if active{"Tersedia"}else if empty{"Habis"}else{"—"},if active{100}else{0},if empty{"Kuota contoh telah digunakan."}else{"Belum ada pemakaian."});
    if next.is_empty() {
        h.push_str("<p>Hadiah tersedia setelah klaim disetujui.</p>")
    } else {
        h.push_str(&btn("reward", next, "gold full"))
    }
    h.push_str("</article></aside><div class='stack'>");
    if s.editable() {
        if let Some(c) = s.mine() {
            write!(
                h,
                "<div class='notice'>Catatan peninjau · {}</div>",
                escape(&c.history.last().unwrap().1)
            )
            .unwrap()
        }
        h.push_str(&tasks(&s.draft));
    } else if let Some(c) = s.mine() {
        let (copy, action) = if s.receipt {
            (
                "Bukti telah masuk ke antrean simulasi. Tidak ada berkas yang dikirim ke server."
                    .to_string(),
                btn("ack", "Lihat status klaim", ""),
            )
        } else {
            match c.status {
                Status::Pending => (
                    "Coba keputusan peninjau melalui menu admin demo.".into(),
                    "<a class='btn' href='#admin'>Buka admin demo</a>".into(),
                ),
                Status::Rejected => (
                    escape(&c.history.last().unwrap().1),
                    btn("reopen", "Perbaiki bukti", ""),
                ),
                Status::Approved => (
                    "Klaim disetujui. Buka kartu hadiah untuk mencoba simulasi kuota.".into(),
                    String::new(),
                ),
            }
        };
        write!(h,"<article class='paper decision'><h2>{stage}</h2><p>{copy}</p>{action}<h3>XMS-{} · 3 grup dinyatakan</h3>{}{}</article>",c.id,proofs(&c.files),history(c)).unwrap()
    }
    h + "</div></div></div>"
}
fn queue(app: &App) -> String {
    let mut h=String::from("<div class='wrap workspace'><div class='between'><h1>Tinjauan klaim</h1><span class='badge'>Admin demo</span></div><div class='between'><p>API admin belum terhubung. Profil dan keputusan hanya untuk simulasi.</p><button class='plain' data-cmd='login'>Dasbor mahasiswa</button></div><div class='stats'>");
    let mut options = String::from("<option value='all'>Semua status</option>");
    for status in [Status::Pending, Status::Approved, Status::Rejected] {
        let key = status.key();
        let selected = app.filter == key;
        write!(h,"<button class='paper' data-cmd='stat' data-value='{key}' aria-pressed='{selected}'>{}<b>{}</b></button>",badge(status),app.s.claims.iter().filter(|c|c.status==status).count()).unwrap();
        write!(
            options,
            "<option value='{key}' {}>{}</option>",
            if selected { "selected" } else { "" },
            status.label()
        )
        .unwrap();
    }
    let rows: Vec<_> = app
        .s
        .claims
        .iter()
        .filter(|c| c.matches(&app.query, &app.filter))
        .collect();
    write!(h,"</div><div class='paper queue'><div class='filters'><div class='search'>{}<input id='search' type='search' aria-label='Cari klaim' placeholder='Cari nama, email, atau ID' value='{}'></div><select id='filter' aria-label='Filter status'>{options}</select></div><small aria-live='polite'>{} klaim ditampilkan</small>",icon("Search"),escape(&app.query),rows.len()).unwrap();
    if rows.is_empty() {
        h.push_str("<div class='section center'><h2>Tidak ada hasil</h2><button class='plain' data-cmd='clear'>Hapus filter</button></div>")
    }
    for c in rows {
        write!(h,"<button class='claim' data-cmd='inspect' data-i='{}'>{}<span>XMS-{}</span>{}{}</button>",c.id,person(c.name),c.id,badge(c.status),icon("ArrowRight")).unwrap();
    }
    h + "</div></div>"
}
fn modal(app: &App) -> String {
    let (title,body,wide)=match app.modal{
 Modal::None=>return String::new(),
 Modal::Login=>{
 let err=if app.failed{"<p role='alert' class='error'>Simulasi masuk gagal. Silakan coba lagi.</p>"}else{""};
 ("Masuk ke JOKI.IN".into(),format!("<p>Login JOKI.IN belum terhubung. Gunakan profil fiktif untuk mencoba simulasi tanpa akun Google.</p>{}{err}<button class='btn line full' data-enter>Lanjutkan ke demo Google</button><label class='check'><input type='checkbox' id='fail'>Coba simulasi gagal masuk</label>",person(STUDENT)),false)
 }
 Modal::Demo=>("Mode demo".into(),format!("<p>Semua aksi hanya berlaku di tab ini. Muat ulang untuk menghapus perubahan.</p><div class='stack'>{}{}<button class='plain red' data-cmd='logout'>Atur ulang demo</button></div>",btn("login","Dasbor mahasiswa",""),btn("admin","Tinjau sebagai admin","line")),false),
 Modal::Logout=>("Atur ulang sesi?".into(),format!("<p>Kamu akan keluar. Semua perubahan lokal dan gambar demo akan dilepas dari sesi.</p><div class='actions'>{}{}</div>",btn("close","Batal","line"),btn("reset","Ya, atur ulang","danger")),false),
 Modal::Submit=>("Kirim klaim demo?".into(),format!("<p>Periksa bukti untuk tiga grup. Selama peninjauan simulasi, pengajuan tidak bisa diubah.</p>{}<div class='actions'>{}{}</div>",proofs(&app.s.draft.files),btn("close","Kembali","line"),btn("submit","Kirim klaim","")),true),
 Modal::Inspect(id)=>{
 let Some(c)=app.s.claims.iter().find(|c|c.id==id)else{return String::new()};
 let mut b=format!("{}{}<p>3 grup dinyatakan · Pilih gambar untuk memperbesar bukti.</p>{}",person(c.name),badge(c.status),proofs(&c.files));
 if c.status==Status::Pending&&c.name!=ADMIN{
 write!(b,"<label class='label'>Catatan untuk mahasiswa (wajib jika ditolak)<textarea id='note' maxlength='500' rows='3'>{}</textarea></label><div class='actions'><button class='btn danger' data-cmd='reject' {}>Tolak</button>{}</div>",escape(&app.note),disabled(app.note.trim().is_empty()),btn("approve","Setujui","")).unwrap()
 }
 b.push_str(&history(c));(format!("Tinjau XMS-{id}"),b,true)
 }
 Modal::Decide(_,decision)=>(if decision==Status::Approved{"Setujui klaim?"}else{"Tolak klaim?"}.into(),format!("<p>Keputusan ini hanya berlaku dalam simulasi.</p><p>{}</p><div class='actions'>{}{}</div>",escape(&app.note),btn("close","Batal","line"),btn("decide","Konfirmasi","")),false)
 };
    format!("<dialog id='modal' class='{}' aria-labelledby='subject'><div class='dialogHead'><h2 id='subject'>{title}</h2><button class='icon' data-cmd='close' aria-label='Tutup'>{}</button></div>{body}</dialog>",if wide{"wide"}else{""},icon("X"))
}
pub fn render(app: &App) -> String {
    let logo="<a class='logo' href='#beranda' aria-label='JOKI.IN Beranda'><span class='brandmark'><span class='srOnly'>JOKI.IN</span></span></a>";
    let (action, label) = if app.s.signed_in {
        if app.page == "dasbor" {
            ("logout", "Keluar")
        } else {
            ("login", "Dasbor")
        }
    } else {
        ("login", "Masuk")
    };
    let mut nav = String::new();
    for (hash, text) in [
        ("beranda", "Beranda"),
        ("cara", "Cara Ikut"),
        ("syarat", "Syarat"),
        ("faq", "FAQ"),
    ] {
        write!(
            nav,
            "<a href='#{hash}' {}>{text}</a>",
            if app.page == hash {
                "aria-current='page'"
            } else {
                ""
            }
        )
        .unwrap();
    }
    let content = match app.page.as_str() {
        "admin" => queue(app),
        "dasbor" => dashboard(&app.s),
        _ => home(app.s.signed_in),
    };
    format!("<button class='skip' data-skip>Lewati ke konten</button><header id='beranda'><div class='wrap bar'>{logo}<nav id='nav' aria-label='Navigasi utama'>{nav}</nav><div class='account'><button class='icon theme' aria-label='Tema terang' data-theme-switch><span class='sun'>{}</span><span class='moon'>{}</span></button><button class='enter' data-cmd='{action}'>{}{label}</button><button class='hamburger icon' aria-label='Menu' data-menu aria-expanded='false' aria-controls='nav'>{}</button></div></div></header><main id='konten' tabindex='-1'>{content}</main><footer><div class='wrap foot'>{logo}<span>© 2026 JOKI.IN · Simulasi lokal</span><a href='#admin'>Admin demo {}</a><button class='tools' data-cmd='demo'>{}Mode demo</button></div></footer>{}",icon("Sun"),icon("Moon"),if app.s.signed_in{icon("UserRound")}else{"<img src='./assets/g.svg' width='18' height='18' alt=''>".into()},icon("Menu"),icon("ArrowRight"),icon("Settings2"),modal(app))
}
