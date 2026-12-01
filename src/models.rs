use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub nickname: String,
    pub email: String,
    pub avatar: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Author {
    pub id: String,
    pub nickname: String,
    pub avatar: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Post {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub content: String,
    pub author: Author,
    pub tags: Vec<String>,
    pub status: String,
    pub views: i64,
    pub published_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub colors: Vec<String>,
}

impl Post {
    pub fn is_published(&self) -> bool {
        self.status == "published"
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PostInput {
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub author_name: String,
    pub email: String,
    pub website: String,
    pub content: String,
    pub likes: i64,
    pub created_at: String,
    pub replies: Vec<Comment>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tag {
    pub name: String,
    pub slug: String,
    pub count: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FriendLink {
    pub name: String,
    pub url: String,
    pub description: String,
    pub colors: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SiteConfig {
    pub site_name: String,
    pub about_content: String,
    pub author: Author,
    /// 联系方式（邮箱或任意文本），展示在关于页与作者卡片。
    pub contact: String,
    /// GitHub 主页地址，展示在关于页与作者卡片。
    pub github_url: String,
}
