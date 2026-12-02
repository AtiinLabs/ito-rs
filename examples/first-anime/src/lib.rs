use ito_rs::models::anime::{Anime, ContentRating, Episode, PageResult, Status, Video};
use ito_rs::models::{FilterItem, HomeComponent, HomeComponentValue, HomeLayout, Listing};
use ito_rs::provider::AnimeProvider;
use ito_rs::{Error, Result, export_anime_plugin};

const ANIME_KEY: &str = "signal-test";
const EPISODE_KEY: &str = "signal-test-episode-1";
const TITLE: &str = "Signal Test";
const EPISODE_TITLE: &str = "First Transmission";
const VIDEO_URL: &str = "https://atiinlabs.github.io/ito-rs/assets/first-anime.mp4";

struct FirstAnime;

impl AnimeProvider for FirstAnime {
    fn get_home() -> Result<HomeLayout> {
        Ok(HomeLayout {
            components: vec![HomeComponent {
                title: Some("Featured anime".into()),
                subtitle: None,
                value: HomeComponentValue::AnimeScroller(
                    vec![sample_anime()],
                    Some(Listing {
                        id: "first-anime".into(),
                        name: "First Anime".into(),
                        kind: 0,
                    }),
                ),
            }],
        })
    }

    fn get_anime_list(_: Listing, page: i32) -> Result<PageResult> {
        Self::get_search_anime_list("", page, Vec::new())
    }

    fn get_search_anime_list(query: &str, page: i32, _: Vec<FilterItem>) -> Result<PageResult> {
        let entries = if page == 1
            && TITLE
                .to_ascii_lowercase()
                .contains(&query.trim().to_ascii_lowercase())
        {
            vec![sample_anime()]
        } else {
            Vec::new()
        };
        Ok(PageResult {
            entries,
            has_next_page: false,
        })
    }

    fn get_anime_update(anime: Anime, needs_details: bool, needs_episodes: bool) -> Result<Anime> {
        if anime.key != ANIME_KEY {
            return Err(Error::NotFound("Unknown anime".into()));
        }
        let mut anime = if needs_details { sample_anime() } else { anime };
        if needs_episodes {
            anime.episodes = Some(vec![sample_episode()]);
        }
        Ok(anime)
    }

    fn get_video_list(anime: Anime, episode: Episode) -> Result<Vec<Video>> {
        if anime.key != ANIME_KEY || episode.key != EPISODE_KEY {
            return Err(Error::NotFound("Unknown episode".into()));
        }
        Ok(vec![Video {
            url: VIDEO_URL.into(),
            quality: "180p".into(),
            headers: None,
            audio_tracks: None,
            subtitles: None,
        }])
    }
}

fn sample_anime() -> Anime {
    Anime {
        key: ANIME_KEY.into(),
        title: TITLE.into(),
        studios: None,
        description: Some("A first transmission arrives over an unexpected signal.".into()),
        tags: None,
        cover: None,
        url: None,
        status: Status::Completed,
        content_rating: ContentRating::Safe,
        nsfw: 0,
        episodes: None,
        seasons: None,
    }
}

fn sample_episode() -> Episode {
    Episode {
        key: EPISODE_KEY.into(),
        title: Some(EPISODE_TITLE.into()),
        episode: Some(1.0),
        date_updated: None,
        url: None,
        lang: Some("en".into()),
        paywalled: Some(false),
    }
}

export_anime_plugin!(FirstAnime);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_opens_episode_and_video() -> Result<()> {
        let result = FirstAnime::get_search_anime_list(" SIGNAL ", 1, Vec::new())?;
        let [anime] = result.entries.as_slice() else {
            panic!("Expected one result for SIGNAL");
        };
        assert_eq!(anime.key, ANIME_KEY);
        let details = FirstAnime::get_anime_update(anime.clone(), true, true)?;
        let Some([episode]) = details.episodes.as_deref() else {
            panic!("Expected one episode for {}", details.title);
        };
        assert_eq!(episode.key, EPISODE_KEY);
        assert_eq!(episode.title.as_deref(), Some(EPISODE_TITLE));
        let mut episode = episode.clone();
        episode.title = None;
        let videos = FirstAnime::get_video_list(details, episode)?;
        let [video] = videos.as_slice() else {
            panic!("Expected one playable video");
        };
        assert_eq!(video.url, VIDEO_URL);
        Ok(())
    }

    #[test]
    fn rejects_unknown_anime_and_episode() {
        let mut anime = sample_anime();
        anime.key = "not-signal-test".into();
        assert!(matches!(
            FirstAnime::get_anime_update(anime.clone(), true, true),
            Err(Error::NotFound(_))
        ));
        assert!(matches!(
            FirstAnime::get_video_list(anime, sample_episode()),
            Err(Error::NotFound(_))
        ));

        let mut episode = sample_episode();
        episode.key = "not-episode-one".into();
        assert!(matches!(
            FirstAnime::get_video_list(sample_anime(), episode),
            Err(Error::NotFound(_))
        ));
    }
}
