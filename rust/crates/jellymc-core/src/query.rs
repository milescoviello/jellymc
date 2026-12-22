use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::client::{IMAGE_TYPES, LIST_FIELDS, Query};
use crate::models::ItemKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Sort {
    #[default]
    #[serde(rename = "SortName")]
    Name,
    #[serde(rename = "ProductionYear")]
    Year,
    #[serde(rename = "PremiereDate")]
    Premiere,
    #[serde(rename = "CommunityRating")]
    Rating,
    #[serde(rename = "CriticRating")]
    CriticRating,
    #[serde(rename = "OfficialRating")]
    OfficialRating,
    #[serde(rename = "DateCreated")]
    DateAdded,
    #[serde(rename = "DatePlayed")]
    LastPlayed,
    #[serde(rename = "Runtime")]
    Runtime,
    #[serde(rename = "PlayCount")]
    PlayCount,
    #[serde(rename = "Random")]
    Random,
}

impl Sort {
    pub const ALL: [Sort; 11] = [
        Self::Name,
        Self::Year,
        Self::Premiere,
        Self::Rating,
        Self::CriticRating,
        Self::OfficialRating,
        Self::DateAdded,
        Self::LastPlayed,
        Self::Runtime,
        Self::PlayCount,
        Self::Random,
    ];

    pub fn raw(self) -> &'static str {
        match self {
            Self::Name => "SortName",
            Self::Year => "ProductionYear",
            Self::Premiere => "PremiereDate",
            Self::Rating => "CommunityRating",
            Self::CriticRating => "CriticRating",
            Self::OfficialRating => "OfficialRating",
            Self::DateAdded => "DateCreated",
            Self::LastPlayed => "DatePlayed",
            Self::Runtime => "Runtime",
            Self::PlayCount => "PlayCount",
            Self::Random => "Random",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Name => "Title",
            Self::Year => "Year",
            Self::Premiere => "Release Date",
            Self::Rating => "Audience Rating",
            Self::CriticRating => "Critic Rating",
            Self::OfficialRating => "Content Rating",
            Self::DateAdded => "Date Added",
            Self::LastPlayed => "Date Viewed",
            Self::Runtime => "Duration",
            Self::PlayCount => "Plays",
            Self::Random => "Random",
        }
    }

    pub fn default_descending(self) -> bool {
        self != Self::Name
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Filter {
    #[serde(rename = "IsUnplayed")]
    Unplayed,
    #[serde(rename = "IsPlayed")]
    Played,
    #[serde(rename = "IsFavorite")]
    Favorite,
    #[serde(rename = "IsResumable")]
    Resumable,
}

impl Filter {
    pub const ALL: [Filter; 4] = [Self::Unplayed, Self::Played, Self::Favorite, Self::Resumable];

    pub fn raw(self) -> &'static str {
        match self {
            Self::Unplayed => "IsUnplayed",
            Self::Played => "IsPlayed",
            Self::Favorite => "IsFavorite",
            Self::Resumable => "IsResumable",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Unplayed => "Unplayed",
            Self::Played => "Played",
            Self::Favorite => "Favourites",
            Self::Resumable => "In Progress",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemQuery {
    pub parent_id: Option<String>,
    pub include_item_types: Vec<ItemKind>,
    pub recursive: bool,
    pub sort: Sort,
    pub descending: bool,
    pub filters: Vec<Filter>,
    pub genres: Vec<String>,
    pub person_ids: Vec<String>,
    pub years: Vec<i64>,
    pub official_ratings: Vec<String>,
    pub released_by: Option<DateTime<Utc>>,
    pub is_4k: Option<bool>,
    pub is_hd: Option<bool>,
    pub exclude_item_ids: Vec<String>,
    pub name_starts_with: Option<String>,
    pub name_less_than: Option<String>,
    pub search_term: Option<String>,
    pub start_index: i64,
    pub limit: i64,
    pub fields: String,
}

impl Default for ItemQuery {
    fn default() -> Self {
        Self {
            parent_id: None,
            include_item_types: Vec::new(),
            recursive: false,
            sort: Sort::Name,
            descending: false,
            filters: Vec::new(),
            genres: Vec::new(),
            person_ids: Vec::new(),
            years: Vec::new(),
            official_ratings: Vec::new(),
            released_by: None,
            is_4k: None,
            is_hd: None,
            exclude_item_ids: Vec::new(),
            name_starts_with: None,
            name_less_than: None,
            search_term: None,
            start_index: 0,
            limit: 100,
            fields: LIST_FIELDS.into(),
        }
    }
}

impl ItemQuery {
    pub fn parameters(&self) -> Query {
        let mut query = Query::new();
        let mut set = |name: &str, value: String| {
            query.insert(name.to_string(), value);
        };
        set("startIndex", self.start_index.to_string());
        set("limit", self.limit.to_string());
        set("fields", self.fields.clone());
        set("enableImageTypes", IMAGE_TYPES.into());
        set("imageTypeLimit", "1".into());
        set("enableTotalRecordCount", "true".into());
        if let Some(parent_id) = &self.parent_id {
            set("parentId", parent_id.clone());
        }
        if !self.include_item_types.is_empty() {
            let kinds: Vec<&str> = self.include_item_types.iter().map(|kind| kind.0.as_str()).collect();
            set("includeItemTypes", kinds.join(","));
        }
        if self.recursive {
            set("recursive", "true".into());
        }
        match self.search_term.as_ref().filter(|term| !term.is_empty()) {
            Some(term) => set("searchTerm", term.clone()),
            None => {
                let sort_by = if self.sort == Sort::Name {
                    "SortName".to_string()
                } else {
                    format!("{},SortName", self.sort.raw())
                };
                set("sortBy", sort_by);
                set(
                    "sortOrder",
                    if self.descending { "Descending" } else { "Ascending" }.into(),
                );
            }
        }
        if !self.filters.is_empty() {
            let filters: Vec<&str> = self.filters.iter().map(|filter| filter.raw()).collect();
            set("filters", filters.join(","));
        }
        if !self.genres.is_empty() {
            set("genres", self.genres.join("|"));
        }
        if !self.person_ids.is_empty() {
            set("personIds", self.person_ids.join(","));
        }
        if !self.years.is_empty() {
            let years: Vec<String> = self.years.iter().map(i64::to_string).collect();
            set("years", years.join(","));
        }
        if !self.official_ratings.is_empty() {
            set("officialRatings", self.official_ratings.join("|"));
        }
        if let Some(date) = &self.released_by {
            set("maxPremiereDate", date.format("%Y-%m-%dT%H:%M:%SZ").to_string());
        }
        if let Some(is_4k) = self.is_4k {
            set("is4K", is_4k.to_string());
        }
        if let Some(is_hd) = self.is_hd {
            set("isHd", is_hd.to_string());
        }
        if !self.exclude_item_ids.is_empty() {
            set("excludeItemIds", self.exclude_item_ids.join(","));
        }
        if let Some(prefix) = &self.name_starts_with {
            set("nameStartsWith", prefix.clone());
        }
        if let Some(bound) = &self.name_less_than {
            set("nameLessThan", bound.clone());
        }
        query
    }
}

pub fn encode_component(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => encoded.push(byte as char),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}
