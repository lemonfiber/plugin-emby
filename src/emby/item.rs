use super::item_type;
use lemonfiber_ports::media::Kind;
use lemonfiber_ports::service::{EpisodeNumbers, Holds, Item, Medium};

pub(super) const LISTED: &str = "ProductionYear,ProviderIds";

#[derive(serde::Deserialize)]
pub(super) struct ItemResource {
    #[serde(rename = "Id", default)]
    pub(super) id: String,
    #[serde(rename = "Name", default)]
    name: String,
    #[serde(rename = "ProductionYear", default)]
    year: Option<u16>,
    #[serde(rename = "Type", default)]
    medium: String,
    #[serde(rename = "ImageTags", default)]
    images: Images,
    #[serde(rename = "BackdropImageTags", default)]
    backdrops: Vec<String>,
    #[serde(rename = "IsFolder", default)]
    folder: bool,
    #[serde(rename = "ProviderIds", default)]
    providers: Providers,
    #[serde(rename = "SeriesId", default)]
    pub(super) series: Option<String>,
    #[serde(rename = "ParentIndexNumber", default)]
    season: Option<u32>,
    #[serde(rename = "IndexNumber", default)]
    pub(super) number: Option<u32>,
}

#[derive(serde::Deserialize, Default)]
struct Providers {
    #[serde(rename = "Tmdb", default)]
    tmdb: Option<String>,
    #[serde(rename = "Tvdb", default)]
    tvdb: Option<String>,
}

#[derive(serde::Deserialize, Default)]
struct Images {
    #[serde(rename = "Primary", default)]
    primary: Option<String>,
}

#[derive(serde::Deserialize)]
pub(super) struct ItemsResource {
    #[serde(rename = "Items", default)]
    pub(super) items: Vec<ItemResource>,
}

impl ItemResource {
    pub(super) fn item(self) -> Item {
        let medium = medium(&self.medium);
        Item {
            holds: self.holds(),
            reference: self.reference(medium),
            episode: self.numbers(medium),
            id: self.id,
            title: self.name,
            year: self.year,
            medium,
        }
    }

    fn reference(&self, medium: Medium) -> Option<i64> {
        let named = match medium {
            Medium::Film => self.providers.tmdb.as_deref(),
            Medium::Series => self.providers.tvdb.as_deref(),
            Medium::Episode | Medium::Other => None,
        };
        reference(named)
    }

    pub(super) fn series_reference(&self) -> Option<i64> {
        self.is_a_series()
            .then(|| reference(self.providers.tvdb.as_deref()))
            .flatten()
    }

    fn numbers(&self, medium: Medium) -> Option<EpisodeNumbers> {
        match (medium, self.season, self.number) {
            (Medium::Episode, Some(season), Some(number)) => {
                Some(EpisodeNumbers { season, number })
            }
            _ => None,
        }
    }

    pub(super) fn holds(&self) -> Holds {
        Holds {
            poster: self.images.primary.is_some(),
            backdrop: !self.backdrops.is_empty(),
            plays: !self.folder,
        }
    }

    pub(super) fn is_a_series(&self) -> bool {
        self.medium == item_type(Kind::Tv)
    }

    pub(super) fn is_an_episode(&self) -> bool {
        self.medium == EPISODE
    }
}

pub(super) const EPISODE: &str = "Episode";

fn reference(named: Option<&str>) -> Option<i64> {
    named
        .and_then(|named| named.parse::<i64>().ok())
        .filter(|reference| *reference > 0)
}

fn medium(word: &str) -> Medium {
    if word == item_type(Kind::Movies) {
        Medium::Film
    } else if word == item_type(Kind::Tv) {
        Medium::Series
    } else if word == EPISODE {
        Medium::Episode
    } else {
        Medium::Other
    }
}

#[cfg(test)]
mod tests;
