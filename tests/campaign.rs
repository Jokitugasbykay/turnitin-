use turnitin_free::{
    evidence::{check, LIMIT},
    model::*,
    App,
};

fn draft() -> Session {
    let mut s = Session {
        signed_in: true,
        ..Session::default()
    };
    s.draft.groups = [true; 3];
    s.draft.files = std::array::from_fn(|i| Some(sample(i + 1)));
    s
}
#[test]
fn guest_cannot_submit() {
    let mut s = draft();
    s.signed_in = false;
    assert!(!s.submit());
    assert!(s.mine().is_none())
}
#[test]
fn require_groups_and_finished_previews() {
    let mut s = draft();
    s.draft.groups[0] = false;
    assert!(!s.submit());
    s.draft.groups[0] = true;
    s.draft.progress[1] = 50;
    assert!(!s.submit());
    s.draft.progress[1] = 0;
    s.draft.files[2] = None;
    assert!(!s.submit());
    s.draft.files[2] = Some(sample(3));
    s.draft.errors[2] = "bad".into();
    assert!(!s.submit());
}
#[test]
fn prevent_duplicate() {
    let mut s = draft();
    assert!(s.submit());
    assert!(!s.submit());
    assert_eq!(s.stage(), "Terkirim");
    s.receipt = false;
    assert_eq!(s.stage(), "Menunggu tinjauan");
    assert_eq!(s.claims.len(), 5);
    assert!(!s.review(105, STUDENT, Status::Approved, ""));
    assert!(!s.review(105, ADMIN, Status::Rejected, " "));
    assert!(s.review(105, ADMIN, Status::Approved, ""));
    assert!(!s.review(105, ADMIN, Status::Rejected, "stale"));
}
#[test]
fn retry_preserves_log_and_id() {
    let mut s = draft();
    s.submit();
    assert!(s.review(105, ADMIN, Status::Rejected, "ulang"));
    assert_eq!(s.reward, Reward::Locked);
    s.reopen();
    s.draft.files[1] = Some(sample(1));
    assert!(s.submit());
    let c = s.mine().unwrap();
    assert_eq!(c.id, 105);
    assert_eq!(c.history.len(), 3);
    assert_eq!(c.history[1].1, "ulang");
    assert_eq!(c.status, Status::Pending);
}
#[test]
fn unrelated_approval_does_not_grant_quota() {
    let mut s = draft();
    s.submit();
    assert!(s.review(101, ADMIN, Status::Approved, ""));
    assert_eq!(s.reward.next(), Reward::Locked);
    assert!(s.review(105, ADMIN, Status::Approved, ""));
    assert_eq!(s.reward, Reward::Active);
    for expected in [Reward::Empty, Reward::Active] {
        s.reward = s.reward.next();
        assert_eq!(s.reward, expected)
    }
}
#[test]
fn approved_user_gets_bansos_turnitin_access() {
    let mut a = App::default();
    a.dispatch("route", 0, "bansosturnitin");
    assert!(!a.html().contains("bsShell"));
    a.dispatch("login", 0, "");
    a.dispatch("enter", 0, "");
    for i in 0..3 {
        a.dispatch("group", i, "1");
        a.dispatch("sample", i, "");
    }
    a.dispatch("confirm", 0, "");
    a.dispatch("submit", 0, "");
    assert!(!a.html().contains("data-cmd='bansos'"));
    a.dispatch("route", 0, "admin");
    a.dispatch("inspect", 105, "");
    a.dispatch("approve", 0, "");
    a.dispatch("decide", 0, "");
    a.dispatch("route", 0, "dasbor");
    let dash = a.html();
    assert!(dash.contains("data-cmd='bansos'"));
    assert!(dash.contains("Masuk ke Bansos Turnitin"));
    assert!(!dash.contains("id='docInput'"));
    a.dispatch("bansos", 0, "");
    let bs = a.html();
    assert!(bs.contains("bsShell"));
    assert!(bs.contains("Halo, <em>Nara Putri</em>"));
    assert!(bs.contains("id='docInput'"));
    a.dispatch("doc_file", 0, "catatan.txt\n12 KB");
    assert!(a.html().contains("PDF, DOC, atau DOCX"));
    a.dispatch("doc_file", 0, "Bab1_Skripsi.docx\n420 KB");
    assert!(a.html().contains("Bab1_Skripsi.docx"));
    a.dispatch("doc_done", 0, "");
    assert!(a.html().contains("bsDonut"));
    assert!(a.html().contains("bsHistory"));
}
#[test]
fn reject_disguised_and_oversize() {
    assert!(check("x.png", "image/png", 10, b"plain").is_err());
    assert!(check("x.png", "image/png", 50, &[255, 216, 255]).is_err());
    assert!(check("x.jpg", "image/jpeg", LIMIT + 1, &[255, 216, 255]).is_err());
    assert!(check("x.JPEG", "image/jpeg", 90, &[255, 216, 255]).is_ok());
    let mut head = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    head.extend([255; 8]);
    assert!(check("x.png", "image/png", 120, &head).is_err());
}
#[test]
fn filter_and_escape_untrusted_text() {
    let mut a = App::default();
    a.dispatch("route", 0, "admin");
    a.dispatch("query", 0, "<script>");
    let html = a.html();
    assert!(!html.contains("<script>"));
    assert!(html.contains("Tidak ada hasil"));
    a.dispatch("query", 0, "Raka");
    assert!(a.html().contains("1 klaim ditampilkan"));
    a.dispatch("filter", 0, "approved");
    assert!(a.html().contains("0 klaim ditampilkan"));
}
#[test]
fn reset_discards_state() {
    let mut a = App::default();
    a.dispatch("login", 0, "");
    a.dispatch("enter", 0, "");
    a.dispatch("sample", 0, "");
    assert!(a.html().contains("contoh-1.svg"));
    a.dispatch("logout", 0, "");
    a.dispatch("reset", 0, "");
    assert_eq!(a.html(), App::default().html())
}
