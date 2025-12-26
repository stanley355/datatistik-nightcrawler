use crate::{news::NewNews, websites::WebsiteCategory};
use chrono::NaiveDateTime;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ContentMedia {
    content_media_file: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DetailData {
    post_title: String,
    post_resume: String,
    content_permalink: String,
    post_content: String,
    created_date: String,
    last_edit: String,
    published_date: String,
    content_media: Vec<ContentMedia>,
}

impl DetailData {
    pub fn to_news(
        self,
        url: &str,
        code: &str,
        category: &WebsiteCategory,
        is_headline: bool,
    ) -> NewNews {
        let created_at = NaiveDateTime::parse_from_str(&self.created_date, "%Y-%m-%dT%H:%M:%SZ")
            .expect("Fail to parse created_date");
        let updated_at = NaiveDateTime::parse_from_str(&self.last_edit, "%Y-%m-%dT%H:%M:%SZ")
            .expect("Fail to parse last_edit");
        let published_at =
            NaiveDateTime::parse_from_str(&self.published_date, "%Y-%m-%dT%H:%M:%SZ")
                .expect("Fail to parse published_date");

        let mut image_url = None;
        if self.content_media.len() > 0 {
            let media_file = &self.content_media[0].content_media_file;
            if let Some(path) = media_file {
                image_url = Some(format!("{}{}", url, &path));
            }
        }

        NewNews::new(
            code,
            category,
            Some(created_at),
            Some(updated_at),
            Some(published_at),
            image_url,
            &self.post_title,
            &self.post_content,
            &self.content_permalink,
            Some(self.post_title.clone()),
            Some(self.post_resume.clone()),
            is_headline,
        )
    }
}
