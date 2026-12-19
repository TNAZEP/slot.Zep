/// Stable configuration keys and native names in picker order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Japanese,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Japanese];

    pub fn key(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Japanese => "ja",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Japanese => "日本語",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|lang| lang.key() == code)
    }

    pub fn step(self, right: bool) -> Self {
        let n = Self::ALL.len();
        let i = Self::ALL.iter().position(|&lang| lang == self).unwrap();
        Self::ALL[(i + if right { 1 } else { n - 1 }) % n]
    }
}
