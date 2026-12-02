use ito_rs::models::novel::{ContentRating, Novel, PageResult, Status};
use ito_rs::models::{
    CatalogCompleteness, CatalogScope, Chapter, ChapterCatalog, ContentKind, FilterItem,
    HomeComponent, HomeComponentValue, HomeLayout, Listing, Page, PageContent,
};
use ito_rs::provider::NovelProvider;
use ito_rs::{Error, Result, export_novel_plugin};

const NOVEL_KEY: &str = "the-lantern-letter";
const CHAPTER_KEY: &str = "a-letter-at-dusk";
const TITLE: &str = "The Lantern Letter";

struct FirstNovel;

impl NovelProvider for FirstNovel {
    fn get_home() -> Result<HomeLayout> {
        Ok(HomeLayout {
            components: vec![HomeComponent {
                title: Some("Featured novel".into()),
                subtitle: None,
                value: HomeComponentValue::NovelScroller(
                    vec![sample_novel()],
                    Some(Listing {
                        id: "first-novel-library".into(),
                        name: "First Novel Library".into(),
                        kind: 0,
                    }),
                ),
            }],
        })
    }

    fn get_novel_list(_: Listing, page: i32) -> Result<PageResult> {
        Self::get_search_novel_list("", page, Vec::new())
    }

    fn get_search_novel_list(query: &str, page: i32, _: Vec<FilterItem>) -> Result<PageResult> {
        let entries = if page == 1
            && TITLE
                .to_ascii_lowercase()
                .contains(&query.trim().to_ascii_lowercase())
        {
            vec![sample_novel()]
        } else {
            Vec::new()
        };
        Ok(PageResult {
            entries,
            has_next_page: false,
        })
    }

    fn get_novel_update(novel: Novel, needs_details: bool, needs_chapters: bool) -> Result<Novel> {
        if novel.key != NOVEL_KEY {
            return Err(Error::NotFound("Unknown novel".into()));
        }
        let mut novel = if needs_details { sample_novel() } else { novel };
        if needs_chapters {
            novel.chapters = Some(vec![Chapter {
                title: Some("A Letter at Dusk".into()),
                chapter: Some(1.0),
                lang: Some("en".into()),
                ..Chapter::new(CHAPTER_KEY, ContentKind::Text)
            }]);
            novel.catalog = Some(ChapterCatalog {
                scope: CatalogScope::Visible,
                completeness: CatalogCompleteness::Complete,
            });
        }
        Ok(novel)
    }

    fn get_chapter_content(novel: Novel, chapter: Chapter) -> Result<Vec<Page>> {
        if novel.key != NOVEL_KEY || chapter.key != CHAPTER_KEY {
            return Err(Error::NotFound("Unknown chapter".into()));
        }
        Ok(vec![Page {
            index: 0,
            content: PageContent::Text(
                "The lantern was still lit. Mara found the letter beneath its brass base, its paper warm from the evening glow. Beyond the window, the harbor bells answered the dark.".into(),
            ),
            has_description: false,
            description: None,
            headers: None,
        }])
    }
}

fn sample_novel() -> Novel {
    Novel {
        key: NOVEL_KEY.into(),
        title: TITLE.into(),
        authors: Some(vec!["Ito Docs".into()]),
        artist: None,
        description: Some("At dusk, a lantern reveals a letter meant for someone at sea.".into()),
        tags: None,
        cover: None,
        url: None,
        status: Status::Completed,
        content_rating: ContentRating::Safe,
        nsfw: 0,
        chapters: None,
        catalog: None,
    }
}

export_novel_plugin!(FirstNovel);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_result_opens_its_text_chapter() -> Result<()> {
        let result = FirstNovel::get_search_novel_list(" LANTERN ", 1, Vec::new())?;
        let [novel] = result.entries.as_slice() else {
            panic!("Expected one result for LANTERN");
        };
        let detailed = FirstNovel::get_novel_update(novel.clone(), true, true)?;
        let Some([chapter]) = detailed.chapters.as_deref() else {
            panic!("Expected one chapter for {}", detailed.title);
        };
        assert_eq!(chapter.kind, ContentKind::Text);
        let chapter = chapter.clone();
        let pages = FirstNovel::get_chapter_content(detailed, chapter)?;
        let [
            Page {
                content: PageContent::Text(text),
                ..
            },
        ] = pages.as_slice()
        else {
            panic!("Expected one inline text page");
        };
        assert!(text.starts_with("The lantern was still lit."));
        Ok(())
    }

    #[test]
    fn rejects_unknown_novel_and_chapter() {
        let mut novel = sample_novel();
        novel.key = "unknown".into();
        assert!(matches!(
            FirstNovel::get_novel_update(novel.clone(), true, true),
            Err(Error::NotFound(_))
        ));
        let chapter = Chapter::new(CHAPTER_KEY, ContentKind::Text);
        assert!(matches!(
            FirstNovel::get_chapter_content(novel, chapter),
            Err(Error::NotFound(_))
        ));
        let wrong_chapter = Chapter::new("unknown", ContentKind::Text);
        assert!(matches!(
            FirstNovel::get_chapter_content(sample_novel(), wrong_chapter),
            Err(Error::NotFound(_))
        ));
    }
}
