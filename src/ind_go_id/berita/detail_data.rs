use crate::{news::NewNews, websites::WebsiteCategory};
use chrono::{DateTime, NaiveDateTime};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ContentMedia {
    content_media_file: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DetailData {
    post_title: String,
    post_resume: Option<String>,
    content_permalink: String,
    post_content: String,
    created_date: String,
    last_edit: Option<String>,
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
        let created_at = DateTime::parse_from_rfc3339(&self.created_date)
            .expect("Failed to parse date string")
            .naive_local();
        let format = "%Y-%m-%dT%H:%M:%S%z";
        let updated_at = match self.last_edit {
            Some(last_edit) => {
                NaiveDateTime::parse_from_str(&last_edit, format).expect("Fail to parse last_edit")
            }
            None => created_at,
        };
        let published_at = NaiveDateTime::parse_from_str(&self.published_date, format)
            .expect("Fail to parse published_date");

        let mut image_url = None;
        if self.content_media.len() > 0 {
            let media_file = &self.content_media[0].content_media_file;
            if let Some(path) = media_file {
                image_url = Some(format!("{}{}", url, &path));
            }
        }

        let seo_desc = match self.post_resume {
            Some(resume) => resume,
            None => self.post_title.clone(),
        };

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
            Some(seo_desc),
            is_headline,
        )
    }
}
