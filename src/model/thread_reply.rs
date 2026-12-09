use serde::{Deserialize, Serialize};

use super::comment::{Comment, CommentType};

/// A drafted reply to an existing GitHub review thread, posted on `:submit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadReply {
    pub thread_id: String,
    pub resolve_on_post: bool,
    pub comment: Comment,
}

impl ThreadReply {
    pub fn new(
        thread_id: impl Into<String>,
        content: impl Into<String>,
        author: impl Into<String>,
        resolve_on_post: bool,
    ) -> Self {
        Self {
            thread_id: thread_id.into(),
            resolve_on_post,
            comment: Comment::new(content.into(), CommentType::None, None).with_author(author),
        }
    }
}
