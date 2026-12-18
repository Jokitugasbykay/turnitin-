//! Rust/Wasm frontend. Browser effects live in the DOM bridge.
mod content;
pub mod evidence;
pub mod model;
mod view;
use model::*;
#[derive(Default, Clone, Copy, Debug)]
enum Modal {
    #[default]
    None,
    Demo,
    Login,
    Logout,
    Submit,
    Inspect(usize),
    Decide(usize, Status),
}
pub struct App {
    s: Session,
    page: String,
    modal: Modal,
    filter: String,
    query: String,
    note: String,
    failed: bool,
}
impl Default for App {
    fn default() -> Self {
        Self {
            s: Session::default(),
            page: "beranda".into(),
            filter: "all".into(),
            query: String::new(),
            note: String::new(),
            failed: false,
            modal: Modal::None,
        }
    }
}
impl App {
    fn navigate(&mut self, to: &str) {
        self.page = if matches!(to, "admin" | "dasbor" | "cara" | "faq" | "syarat") {
            to
        } else {
            "beranda"
        }
        .into();
        self.modal = Modal::None;
        self.query.clear();
        self.filter = "all".into();
        self.note.clear();
        self.failed = false
    }
    pub fn html(&self) -> String {
        view::render(self)
    }
    pub fn dispatch(&mut self, cmd: &str, i: usize, value: &str) {
        let s = &mut self.s;
        match cmd {
            "route" => self.navigate(value),
            "login" => {
                if s.signed_in {
                    self.navigate("dasbor")
                } else {
                    self.failed = false;
                    self.modal = Modal::Login
                }
            }
            "enter" if matches!(self.modal, Modal::Login) => {
                if i == 1 {
                    self.failed = true
                } else {
                    s.signed_in = true;
                    self.navigate("dasbor")
                }
            }
            "demo" => self.modal = Modal::Demo,
            "admin" => self.navigate("admin"),
            "logout" => self.modal = Modal::Logout,
            "reset" if matches!(self.modal, Modal::Logout) => *self = Self::default(),
            "close" => {
                self.modal = match self.modal {
                    Modal::Decide(id, _) => Modal::Inspect(id),
                    _ => Modal::None,
                }
            }
            "group" if i < 3 && s.editable() => s.draft.groups[i] = value == "1",
            "remove" | "sample" | "progress" | "file" | "error" if i < 3 && s.editable() => {
                let d = &mut s.draft;
                d.errors[i].clear();
                d.progress[i] = 0;
                match cmd {
                    "remove" => d.files[i] = None,
                    "sample" => d.files[i] = Some(sample(i + 1)),
                    "progress" => d.progress[i] = value.parse::<u8>().unwrap_or(0).min(100),
                    "file" => {
                        if let Some((url, name)) = value.split_once('\n') {
                            if url.starts_with("blob:") {
                                d.files[i] = Some(Proof {
                                    name: name.into(),
                                    url: url.into(),
                                })
                            }
                        }
                    }
                    _ => d.errors[i] = value.into(),
                }
            }
            "confirm" if s.editable() && s.draft.ready() => self.modal = Modal::Submit,
            "submit" if matches!(self.modal, Modal::Submit) => {
                if s.submit() {
                    self.modal = Modal::None
                }
            }
            "ack" => s.receipt = false,
            "reopen" => s.reopen(),
            "reward" if s.signed_in && s.mine().is_some_and(|c| c.status == Status::Approved) => {
                s.reward = s.reward.next()
            }
            "query" => self.query = value.into(),
            "filter" | "stat" => {
                self.filter = if cmd == "stat" && self.filter == value {
                    "all"
                } else {
                    value
                }
                .into()
            }
            "clear" => {
                self.query.clear();
                self.filter = "all".into()
            }
            "inspect" if self.page == "admin" && s.claims.iter().any(|c| c.id == i) => {
                self.modal = Modal::Inspect(i);
                self.note.clear()
            }
            "approve" | "reject" => {
                if let Modal::Inspect(id) = self.modal {
                    self.note = value.trim().chars().take(500).collect();
                    if cmd == "approve" || !self.note.is_empty() {
                        self.modal = Modal::Decide(
                            id,
                            if cmd == "approve" {
                                Status::Approved
                            } else {
                                Status::Rejected
                            },
                        )
                    }
                }
            }
            "decide" if self.page == "admin" => {
                if let Modal::Decide(id, decision) = self.modal {
                    if s.review(id, ADMIN, decision, &self.note) {
                        self.modal = Modal::None;
                        self.note.clear()
                    }
                }
            }
            _ => {}
        }
    }
}
#[cfg(target_arch = "wasm32")]
mod browser;
