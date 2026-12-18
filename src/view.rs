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
        r##"<svg aria-hidden="true" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><use href="#{id}"/></svg>"##
    )
}
fn sparkle(size: u32) -> String {
    format!(
        r#"<svg aria-hidden="true" width="{size}" height="{size}" viewBox="0 0 40 40" fill="currentColor"><path d="M20 0C22 16 24 18 40 20C24 22 22 24 20 40C18 24 16 22 0 20C16 18 18 16 20 0"/></svg>"#
    )
}
fn snow() -> String {
    let mut h = String::from("<div class='winter' aria-hidden='true'>");
    for i in 0..92u32 {
        let x = (i * 713 + i * i * 37) % 10000;
        let size = match i % 10 {
            0..=4 => 2,
            5..=7 => 3,
            8 => 4,
            _ => 5,
        };
        let dur = 7.0 + (i % 9) as f32 * 1.15;
        let delay = -((i as f32 * 0.73) % dur);
        let sway = if i % 2 == 0 {
            16 + (i % 24) as i32
        } else {
            -(16 + (i % 24) as i32)
        };
        let op = match size {
            2 => 38 + (i % 25),
            3 => 52 + (i % 28),
            4 => 64 + (i % 24),
            _ => 50 + (i % 24),
        };
        let kind = if i % 13 == 0 {
            " gold"
        } else if size >= 5 {
            " soft"
        } else {
            ""
        };
        write!(
            h,
            "<i class='flake{kind}' style='left:{:.2}%;width:{size}px;height:{size}px;--dur:{dur:.2}s;--delay:{delay:.2}s;--sway:{sway}px;opacity:.{op}'></i>",
            x as f32 / 100.
        )
        .unwrap();
    }
    for (i, (x, y, s)) in [
        (4, 62, 11),
        (42, 16, 13),
        (48, 54, 22),
        (94, 60, 20),
        (39, 77, 10),
        (82, 9, 14),
        (55, 27, 10),
        (90, 81, 9),
        (23, 6, 8),
    ]
    .into_iter()
    .enumerate()
    {
        write!(
            h,
            "<b style='left:{x}%;top:{y}%;animation-delay:-{}s'>{}</b>",
            i as f32 * 0.65,
            sparkle(s)
        )
        .unwrap();
    }
    h + "</div>"
}
fn pendants() -> String {
    format!(
        r#"<div class="pendants" aria-hidden="true"><span>{}</span><span>{}</span><span>{}</span></div>"#,
        sparkle(18),
        icon("Snowflake"),
        sparkle(13)
    )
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
    format!("<button class='thumb' data-zoom='{i}' aria-label='Perbesar bukti grup {i}'><img data-file='{}' alt='Bukti grup {i}'>{}</button>",escape(&p.url),icon("ZoomIn"))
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
    use crate::content::*;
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
        "primary",
    );
    let mut html = format!(
        r##"<section class="hero">{}{}<div class="wrap heroGrid">
    <div class="intro">
    <h1>Cek Turnitin<br><em>Gratis<span class="stars" aria-hidden="true">{}{}{}</span>
    <svg class="swoop" aria-hidden="true" viewBox="0 0 300 22" fill="currentColor"><path d="M2 19Q112 -5 292 6C300 6 299 9 290 9Q161 3 11 21Z"/><path d="M141 13Q212 7 268 13L256 14Q209 11 141 15Z"/></svg></em></h1>
    <p>Hadiah Natal untuk mahasiswa dari JOKI.IN. Bagikan tautan ke <strong>3 grup</strong> untuk mengajukan klaim gratis.</p>
    <div class="actions">{cta}<a class="learn" href="#cara">Cara Ikut {}</a></div>
    </div>
    <div class="art"><img data-file="./assets/gift.webp" width="1402" height="1122" alt="Kampus bersalju dalam bola kaca Natal, dikelilingi hadiah dan pohon berlampu emas."></div>
    </div></section>
    <section class="steps wrap section" id="cara"><div class="orn">{}</div><div class="kicker">Cara ikut</div><h2>Tiga langkah menuju <em>hadiahmu</em></h2><div class="stepgrid">"##,
        snow(),
        pendants(),
        sparkle(36),
        sparkle(16),
        sparkle(11),
        icon("ArrowDown"),
        icon("Snowflake")
    );
    for (i, (symbol, title, copy)) in STEPS.iter().enumerate() {
        write!(html,"<article><div class='stephead'><div class='seal'>{}</div><span>0{}</span></div><h3>{title}</h3><p>{copy}</p></article>",icon(symbol),i+1).unwrap();
    }
    html.push_str("</div></section><section class='requirements' id='syarat'><div class='wrap split'><div><div class='kicker'>Syarat partisipasi</div><h2>Siapkan <em>buktimu</em></h2><p>Di versi demo, kamu bisa mencoba seluruh alur tanpa mengirim pesan atau dokumen asli. Jumlah kuota dan periode kampanye belum ditetapkan.</p></div><div class='paper'><h3>Yang perlu kamu siapkan</h3>");
    for (symbol, text) in RULES {
        write!(
            html,
            "<div class='rule'>{}<span>{text}</span></div>",
            icon(symbol)
        )
        .unwrap();
    }
    html.push_str("</div></div></section><section class='wrap section faq' id='faq'><div class='faqHead'><div class='kicker'>FAQ</div><h2>Pertanyaan <em>umum</em></h2><p>Temukan jawaban cepat seputar syarat, bukti, dan alur klaim gratis di JOKI.IN.</p></div><div class='faqGrid'>");
    for (q, a) in FAQ {
        write!(
            html,
            "<details class='faqItem'><summary><span class='faqIcon' aria-hidden='true'>{}</span><span class='faqQ'>{q}</span></summary><div class='faqAns'><p>{a}</p></div></details>",
            icon("ChevronDown")
        )
        .unwrap();
    }
    format!("{html}</div></section><section class='final'>{}<div class='wrap'><div class='kicker'>{} Christmas Special 2026</div><h2>Siap klaim <em>hadiahmu?</em></h2>{cta}</div></section>",snow(),icon("Snowflake"))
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
fn approved_panel(s: &Session, c: &Claim) -> String {
    let ch = &s.check;
    let active = s.reward == Reward::Active;
    let empty = s.reward == Reward::Empty;
    let mut h = format!(
        "<article class='paper approvedHero'><div class='approvedTop'><div class='approvedIcon' aria-hidden='true'>{}</div><div><div class='kicker ribbon'>Klaim disetujui · XMS-{}</div><h2>Cek Turnitin Gratis siap digunakan</h2><p>Bukti tiga grupmu sudah diverifikasi peninjau. Pilih dokumen di bawah untuk mencoba simulasi pengecekan lokal tanpa mengirim berkas ke server.</p></div></div></article>",
        icon("CircleCheck"),
        c.id
    );
    if let Some(res) = &ch.latest {
        let tone = if res.similarity <= 20 {
            "low"
        } else if res.similarity <= 35 {
            "mid"
        } else {
            "high"
        };
        let label = if res.similarity <= 20 {
            "Kemiripan rendah"
        } else if res.similarity <= 35 {
            "Perlu tinjauan"
        } else {
            "Kemiripan tinggi"
        };
        write!(
            h,
            "<article class='paper resultCard'><div class='between'><div><div class='kicker ribbon'>Hasil simulasi · TRT-{}</div><h2>{}</h2></div><span class='badge approved'>{label}</span></div><div class='resultGrid'><div class='scoreRing score-{tone}' style='--pct:{}%' role='img' aria-label='Skor kemiripan {} persen'><div><strong>{}%</strong><small>Similarity</small></div></div><div class='breakdown'><div class='breakRow'><span>Sumber internet</span><strong>{}%</strong></div><div class='breakBar'><span style='width:{}%'></span></div><div class='breakRow'><span>Publikasi akademik</span><strong>{}%</strong></div><div class='breakBar'><span style='width:{}%'></span></div><div class='breakRow'><span>Arsip mahasiswa</span><strong>{}%</strong></div><div class='breakBar'><span style='width:{}%'></span></div><small>Filter: Kutipan {} · Daftar pustaka {}</small></div></div><div class='actions'><button class='btn' data-cmd='doc_new' {}>{} Dokumen baru</button><button class='btn line' data-report='{}|{}|{}|{}|{}'>{} Unduh ringkasan demo</button></div></article>",
            res.id,
            escape(&res.doc_name),
            res.similarity.min(100),
            res.similarity,
            res.similarity,
            res.internet,
            (res.internet.saturating_mul(4)).min(100),
            res.publications,
            (res.publications.saturating_mul(4)).min(100),
            res.student_papers,
            (res.student_papers.saturating_mul(4)).min(100),
            if res.quotes_excluded { "dikecualikan" } else { "dihitung" },
            if res.bib_excluded { "dikecualikan" } else { "dihitung" },
            disabled(!active),
            icon("Upload"),
            escape(&res.doc_name),
            res.similarity,
            res.internet,
            res.publications,
            res.student_papers,
            icon("ArrowDown")
        )
        .unwrap();
        if !active {
            h.push_str("<div class='notice'>Kuota demo sudah terpakai. Tekan <strong>Simulasi reset</strong> di kartu hadiah untuk mencoba cek dokumen lagi.</div>");
        }
    } else {
        let busy = ch.progress > 0;
        let has_doc = !ch.doc_name.is_empty();
        write!(
            h,
            "<article class='paper checkCard'><div class='between'><h2>Unggah dokumen</h2><span class='badge'>{}</span></div><p>Pilih berkas PDF, DOC, atau DOCX (maks. 20 MB untuk simulasi). Tidak ada dokumen yang dikirim keluar dari tab ini.</p><input type='file' hidden id='docInput' accept='.pdf,.doc,.docx,application/pdf,application/msword,application/vnd.openxmlformats-officedocument.wordprocessingml.document'>",
            if active {
                "Kuota tersedia"
            } else if empty {
                "Kuota habis"
            } else {
                "Menunggu kuota"
            }
        )
        .unwrap();
        if busy {
            write!(
                h,
                "<div class='docZone busy' aria-live='polite'>{}<strong>Memindai dokumen… {}%</strong><progress value='{}' max='100'></progress><small>{}</small></div>",
                icon("Clock3"),
                ch.progress,
                ch.progress,
                escape(&ch.doc_name)
            )
            .unwrap();
        } else if has_doc {
            write!(
                h,
                "<div class='docPicked'><div class='docMeta'><span class='docBadge' aria-hidden='true'>{}</span><div><strong>{}</strong><small>{} · Siap dipindai</small></div></div><div class='row'><button class='plain' data-doc-pick>{}Ganti</button><button class='icon red' data-cmd='doc_clear' aria-label='Hapus dokumen'>{}</button></div></div>",
                icon("Images"),
                escape(&ch.doc_name),
                escape(&ch.doc_size),
                icon("Replace"),
                icon("Trash2")
            )
            .unwrap();
        } else {
            write!(
                h,
                "<div class='docZone' data-doc-drop><button class='docTrigger' data-doc-pick>{}<strong>Pilih dokumen tugas</strong><small>atau seret PDF / DOC / DOCX ke sini</small></button><button class='plain sample' data-cmd='doc_sample'>Pakai contoh dokumen</button></div>",
                icon("Upload")
            )
            .unwrap();
        }
        if !ch.error.is_empty() {
            write!(h, "<p class='error' role='alert'>{}</p>", escape(&ch.error)).unwrap();
        }
        write!(
            h,
            "<div class='docOpts'><h3>Opsi pengecekan</h3><label class='check'><input type='checkbox' data-doc-opt='0' {}>Kecualikan kutipan (Exclude quotes)</label><label class='check'><input type='checkbox' data-doc-opt='1' {}>Kecualikan daftar pustaka (Exclude bibliography)</label><label class='check'><input type='checkbox' data-doc-opt='2' {}>Kecualikan kecocokan kecil (&lt; 1%)</label></div><button class='btn full' data-doc-run {}>{} Mulai Cek Turnitin {}</button>",
            if ch.exclude_quotes { "checked" } else { "" },
            if ch.exclude_bib { "checked" } else { "" },
            if ch.exclude_small { "checked" } else { "" },
            disabled(!(active && ch.ready())),
            icon("Send"),
            icon("ArrowRight")
        )
        .unwrap();
        if empty {
            h.push_str("<small class='center'>Kuota demo sedang habis. Pilih Simulasi reset pada kartu hadiah.</small>");
        } else if !has_doc {
            h.push_str("<small class='center'>Pilih berkas atau gunakan contoh dokumen untuk memulai.</small>");
        }
        h.push_str("</article>");
    }
    if !ch.history.is_empty() {
        h.push_str("<article class='paper checkHistory'><h3>Riwayat cek sesi ini</h3>");
        for item in &ch.history {
            write!(
                h,
                "<div class='checkRow'><div><strong>{}</strong><small>TRT-{} · Kutipan {} · Daftar pustaka {}</small></div><span class='badge approved'>{}%</span></div>",
                escape(&item.doc_name),
                item.id,
                if item.quotes_excluded { "nonaktif" } else { "aktif" },
                if item.bib_excluded { "nonaktif" } else { "aktif" },
                item.similarity
            )
            .unwrap();
        }
        h.push_str("</article>");
    }
    write!(
        h,
        "<article class='paper decision'><h3>Bukti klaim · XMS-{}</h3>{}{}</article>",
        c.id,
        proofs(&c.files),
        history(c)
    )
    .unwrap();
    h
}
fn dashboard(s: &Session) -> String {
    if !s.signed_in {
        return format!("<div class='wrap workspace'><h1>Dasbor mahasiswa</h1><p>Gunakan profil demo untuk melihat klaim.</p>{}</div>",btn("login","Masuk ke demo",""));
    }
    let stage = s.stage();
    let (status, next) = s.reward.labels();
    let active = s.reward == Reward::Active;
    let empty = s.reward == Reward::Empty;
    let mut h=format!("<div class='wrap workspace'><div class='kicker ribbon'><svg aria-hidden='true' width='17' height='17' fill='none' stroke='currentColor' stroke-width='1.7'><use href='#Snowflake'/></svg>Christmas Special 2026</div><div class='between'><h1>Dasbor mahasiswa</h1><span class='badge'>Simulasi lokal</span></div><div class='board'><aside><article class='paper'>{}<p class='eligible'>{}Memenuhi syarat demo</p><small>Status klaim</small><strong aria-live='polite'>{stage}</strong></article><article class='reward'><div class='rosette' aria-hidden='true'>{}</div><div class='kicker'>{} Hadiahmu</div><h2>Cek Turnitin Gratis</h2><span class='badge'>{status}</span><div class='quota'>Kuota mingguan demo<strong>{}</strong></div><div class='meter'><span style='width:{}%'></span></div><small>{} Jumlah, masa berlaku, dan jadwal reset belum ditetapkan.</small>",person(STUDENT),icon("Check"),icon("Snowflake"),icon("Gift"),if active{"Tersedia"}else if empty{"Habis"}else{"—"},if active{100}else{0},if empty{"Kuota contoh telah digunakan."}else{"Belum ada pemakaian."});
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
        if !s.receipt && c.status == Status::Approved {
            h.push_str(&approved_panel(s, c));
        } else {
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
            write!(h,"<article class='paper decision'><div class='kicker ribbon'>Klaim mahasiswa</div><h2>{stage}</h2><p>{copy}</p>{action}<h3>XMS-{} · 3 grup dinyatakan</h3>{}{}</article>",c.id,proofs(&c.files),history(c)).unwrap()
        }
    }
    h + "</div></div></div>"
}
fn queue(app: &App) -> String {
    let mut h=String::from("<div class='wrap workspace'><div class='kicker ribbon'><svg aria-hidden='true' width='17' height='17' fill='none' stroke='currentColor' stroke-width='1.7'><use href='#Snowflake'/></svg>Christmas Special 2026</div><div class='between'><h1>Tinjauan klaim</h1><span class='badge'>Admin demo</span></div><div class='between'><p>Tinjau bukti dan beri catatan. Keputusan hanya berlaku di tab ini.</p><button class='plain' data-cmd='login'>Dasbor mahasiswa</button></div><div class='stats'>");
    let mut options = String::from("<option value='all'>Semua status</option>");
    for status in [Status::Pending, Status::Approved, Status::Rejected] {
        let key = status.key();
        let selected = app.filter == key;
        write!(h,"<button class='paper stat-{key}' data-cmd='stat' data-value='{key}' aria-pressed='{selected}'>{}<b>{}</b></button>",badge(status),app.s.claims.iter().filter(|c|c.status==status).count()).unwrap();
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
 ("Masuk ke JOKI.IN".into(),format!("<p>Gunakan profil contoh ini untuk mencoba klaim. Kamu tidak perlu masuk ke akun Google asli.</p>{}{err}<button class='btn line full' data-enter><span class=google aria-hidden=true></span>Lanjutkan ke demo Google</button><label class='check'><input type='checkbox' id='fail'>Coba simulasi gagal masuk</label>",person(STUDENT)),false)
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
    format!("<dialog id='modal' class='{}' aria-labelledby='subject'><div class='kicker ribbon'>JOKI.IN &nbsp; / &nbsp; Demo</div><div class='dialogHead'><h2 id='subject'>{title}</h2><button class='icon' data-cmd='close' aria-label='Tutup'>{}</button></div>{body}</dialog>",if wide{"wide"}else{""},icon("X"))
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
    let mut nav_links = String::new();
    let mut foot_nav = String::new();
    for (hash, text) in [
        ("beranda", "Beranda"),
        ("cara", "Cara Ikut"),
        ("syarat", "Syarat"),
        ("faq", "FAQ"),
    ] {
        let current = if app.page == hash {
            "aria-current='page'"
        } else {
            ""
        };
        write!(nav_links, "<a href='#{hash}' {current}>{text}</a>").unwrap();
        write!(foot_nav, "<a href='#{hash}' {current}>{text}</a>").unwrap();
    }
    let dash_label = if app.s.signed_in {
        "Buka Dasbor"
    } else {
        "Masuk Demo"
    };
    let content = match app.page.as_str() {
        "admin" => queue(app),
        "dasbor" => dashboard(&app.s),
        _ => home(app.s.signed_in),
    };
    let up = "<svg aria-hidden='true' width='18' height='18' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M12 19V5'/><path d='m5 12 7-7 7 7'/></svg>";
    let drawer = format!(
        "<nav id='nav' aria-label='Menu navigasi'>{nav_links}<div class='drawerDivider'></div><button class='btn full' data-cmd='login'>{} {}</button><div class='drawerLinks'><a href='#admin'>Admin demo</a><button class='footLink' data-cmd='demo'>Mode demo</button></div></nav>",
        if app.s.signed_in {
            "Buka Dasbor"
        } else {
            "Coba Klaim Gratis"
        },
        icon("ArrowRight")
    );
    format!("<button class='skip' data-skip>Lewati ke konten</button><header id='beranda'><div class='barWrap'><div class='bar'>{logo}<div class='account'><button class='enter' data-cmd='{action}'>{label}</button><button class='hamburger' aria-label='Menu' data-menu aria-expanded='false' aria-controls='nav'><span class='iconMenu'>{}</span><span class='iconClose'>{}</span></button></div></div>{drawer}</div></header><div class='navBackdrop' data-nav-close aria-hidden='true'></div><main id='konten' tabindex='-1'>{content}</main><footer><div class='wrap foot'><div class='footGrid'><div class='footBrand'>{logo}<p>Cek Turnitin Gratis untuk mahasiswa dari JOKI.IN.</p></div><nav class='footCol' aria-label='Navigasi'><h3>Navigasi</h3>{foot_nav}</nav><div class='footCol'><h3>Dasbor</h3><button class='footLink' data-cmd='login'>{dash_label}</button><a href='#admin'>Admin demo {}</a><button class='footLink' data-cmd='demo'>Mode demo</button></div></div><div class='footBottom'><span class='footNote'>Simulasi lokal · Tanpa unggahan server</span><div class='footMeta'><span>JOKI.IN © 2026</span><button class='backTop' data-top aria-label='Kembali ke atas'>{up}</button></div></div></div></footer>{}",icon("Menu"),icon("X"),icon("ArrowRight"),modal(app))
}
