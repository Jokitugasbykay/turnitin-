//! Local demo only. Decisions and quota here are examples, never authoritative.
pub const LINK: &str = "https://joki.invalid/natal-2026";
pub const STUDENT: &str = "Nara Putri";
pub const ADMIN: &str = "Peninjau Demo";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Pending,
    Approved,
    Rejected,
}
impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Menunggu tinjauan",
            Self::Approved => "Disetujui",
            Self::Rejected => "Ditolak",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Reward {
    #[default]
    Locked,
    Pending,
    Recorded,
    Available,
    Active,
    Empty,
}
impl Reward {
    pub fn labels(self) -> (&'static str, &'static str) {
        match self {
            Self::Locked => ("Belum tersedia", ""),
            Self::Pending => ("Menunggu pencatatan", "Simulasikan pencatatan"),
            Self::Recorded => ("Tercatat", "Simulasikan ketersediaan"),
            Self::Available => ("Tersedia", "Aktifkan hadiah demo"),
            Self::Active => ("Aktif", "Simulasikan kuota habis"),
            Self::Empty => ("Kuota habis", "Simulasi reset"),
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Locked => Self::Locked,
            Self::Pending => Self::Recorded,
            Self::Recorded => Self::Available,
            Self::Available | Self::Empty => Self::Active,
            Self::Active => Self::Empty,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Proof {
    pub name: String,
    pub url: String,
}
pub type Files = [Option<Proof>; 3];
pub fn sample(index: usize) -> Proof {
    Proof {
        name: format!("contoh-{index}.svg"),
        url: format!("./assets/sample-{index}.svg"),
    }
}
pub struct Claim {
    pub id: usize,
    pub name: &'static str,
    pub files: Files,
    pub status: Status,
    pub history: Vec<(&'static str, String)>,
}
impl Claim {
    pub fn email(&self) -> String {
        format!(
            "{}@example.invalid",
            self.name
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_lowercase()
        )
    }
    pub fn matches(&self, query: &str, filter: &str) -> bool {
        (filter == "all" || filter == self.status.key())
            && format!("{} {} XMS-{}", self.name, self.email(), self.id)
                .to_lowercase()
                .contains(&query.trim().to_lowercase())
    }
}
#[derive(Default)]
pub struct Draft {
    pub groups: [bool; 3],
    pub files: Files,
    pub errors: [String; 3],
    pub progress: [u8; 3],
}
impl Draft {
    pub fn ready(&self) -> bool {
        self.groups.iter().all(|x| *x)
            && self.files.iter().all(Option::is_some)
            && self.progress == [0; 3]
            && self.errors.iter().all(String::is_empty)
    }
    pub fn started(&self) -> bool {
        self.groups.iter().any(|x| *x)
            || self.files.iter().any(Option::is_some)
            || self.progress != [0; 3]
    }
}
pub struct Session {
    pub signed_in: bool,
    pub claims: Vec<Claim>,
    pub draft: Draft,
    pub reward: Reward,
    pub receipt: bool,
    pub revising: bool,
}
impl Default for Session {
    fn default() -> Self {
        use Status::*;
        let claims = [
            ("Raka Pradana", Pending),
            ("Alya Sari", Pending),
            ("Dimas Putra", Approved),
            ("Luna Dewi", Rejected),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (name, status))| {
            let mut history = vec![("Klaim diajukan", String::new())];
            if status != Pending {
                history.push((
                    status.label(),
                    if status == Rejected {
                        "Tautan pada grup ketiga terpotong.".into()
                    } else {
                        String::new()
                    },
                ));
            }
            Claim {
                id: 101 + i,
                name,
                status,
                history,
                files: std::array::from_fn(|j| Some(sample(j + 1))),
            }
        })
        .collect();
        Self {
            claims,
            signed_in: false,
            draft: Draft::default(),
            reward: Reward::Locked,
            receipt: false,
            revising: false,
        }
    }
}
impl Session {
    pub fn mine(&self) -> Option<&Claim> {
        self.claims.iter().find(|c| c.name == STUDENT)
    }
    pub fn editable(&self) -> bool {
        self.signed_in && (self.mine().is_none() || self.revising)
    }
    pub fn stage(&self) -> &'static str {
        if self.receipt {
            return "Terkirim";
        }
        if !self.revising {
            if let Some(c) = self.mine() {
                return c.status.label();
            }
        }
        if self.draft.ready() {
            "Siap diajukan"
        } else if self.revising || self.draft.started() {
            "Sedang dilengkapi"
        } else {
            "Belum dimulai"
        }
    }
    pub fn submit(&mut self) -> bool {
        if !self.editable() || !self.draft.ready() {
            return false;
        }
        if let Some(c) = self.claims.iter_mut().find(|c| c.name == STUDENT) {
            c.files = self.draft.files.clone();
            c.status = Status::Pending;
            c.history.push(("Diajukan ulang", String::new()))
        } else {
            self.claims.insert(
                0,
                Claim {
                    id: 105,
                    name: STUDENT,
                    status: Status::Pending,
                    files: self.draft.files.clone(),
                    history: vec![("Klaim diajukan", String::new())],
                },
            );
        }
        self.revising = false;
        self.receipt = true;
        true
    }
    pub fn review(&mut self, id: usize, actor: &str, decision: Status, note: &str) -> bool {
        let Some(c) = self.claims.iter_mut().find(|c| c.id == id) else {
            return false;
        };
        if c.name == actor
            || actor != ADMIN
            || c.status != Status::Pending
            || decision == Status::Pending
            || (decision == Status::Rejected && note.trim().is_empty())
        {
            return false;
        }
        c.status = decision;
        c.history
            .push((decision.label(), note.trim().chars().take(500).collect()));
        if c.name == STUDENT {
            self.receipt = false;
            if decision == Status::Approved {
                self.reward = Reward::Pending
            }
        }
        true
    }
    pub fn reopen(&mut self) {
        if self.signed_in && self.mine().is_some_and(|c| c.status == Status::Rejected) {
            self.revising = true
        }
    }
}
