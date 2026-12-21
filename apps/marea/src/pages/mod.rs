pub mod explore;
pub mod feed;
pub mod library;
pub mod settings;
pub mod steam;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Library,
    Explore,
    Steam,
    Settings,
}

impl Page {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "library" => Some(Self::Library),
            "explore" => Some(Self::Explore),
            "steam" => Some(Self::Steam),
            "settings" => Some(Self::Settings),
            _ => None,
        }
    }
}
