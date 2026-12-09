//! GraphQL mutations and response parsers for posting thread replies inside
//! a pending GitHub review.

use crate::error::{Result, TuicrError};

pub fn add_reply_mutation() -> &'static str {
    "mutation($reviewId: ID!, $threadId: ID!, $body: String!) { \
addPullRequestReviewThreadReply(input: {pullRequestReviewId: $reviewId, \
pullRequestReviewThreadId: $threadId, body: $body}) { comment { id } } }"
}

pub fn resolve_thread_mutation() -> &'static str {
    "mutation($threadId: ID!) { resolveReviewThread(input: {threadId: $threadId}) \
{ thread { id } } }"
}

/// The new reply's comment node id from an `addPullRequestReviewThreadReply` response.
pub fn parse_reply_comment_id(output: &str) -> Result<String> {
    let value = parse_graphql(output)?;
    value["data"]["addPullRequestReviewThreadReply"]["comment"]["id"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| TuicrError::Forge("Reply response missing comment id".to_string()))
}

/// The GraphQL node id from a REST create-review response.
pub fn parse_review_node_id(output: &str) -> Result<String> {
    let value: serde_json::Value = serde_json::from_str(output)?;
    value["node_id"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| TuicrError::Forge("Create-review response missing `node_id`".to_string()))
}

/// Reject a GraphQL body whose `errors` array is non-empty (`gh` can exit 0 on these).
pub fn ensure_no_graphql_errors(output: &str) -> Result<()> {
    parse_graphql(output).map(|_| ())
}

fn parse_graphql(output: &str) -> Result<serde_json::Value> {
    let value: serde_json::Value = serde_json::from_str(output)?;
    if let Some(errors) = value["errors"].as_array()
        && !errors.is_empty()
    {
        let message = errors[0]["message"].as_str().unwrap_or("unknown error");
        return Err(TuicrError::Forge(format!(
            "GitHub GraphQL error: {message}"
        )));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_parse_reply_comment_id() {
        let body = r#"{"data":{"addPullRequestReviewThreadReply":{"comment":{"id":"PRRC_r1"}}}}"#;
        assert_eq!(parse_reply_comment_id(body).unwrap(), "PRRC_r1");
    }

    #[test]
    fn should_reject_graphql_errors_body() {
        let body = r#"{"data":null,"errors":[{"message":"Thread not found"}]}"#;
        let err = parse_reply_comment_id(body).unwrap_err().to_string();
        assert!(err.contains("Thread not found"), "{err}");
        assert!(ensure_no_graphql_errors(body).is_err());
    }

    #[test]
    fn should_reject_reply_response_without_comment() {
        assert!(parse_reply_comment_id(r#"{"data":{}}"#).is_err());
    }

    #[test]
    fn should_parse_review_node_id() {
        let body = r#"{"id":1001,"node_id":"PRR_1001","state":"PENDING"}"#;
        assert_eq!(parse_review_node_id(body).unwrap(), "PRR_1001");
        assert!(parse_review_node_id(r#"{"id":1001}"#).is_err());
    }

    #[test]
    fn should_name_the_expected_mutations() {
        assert!(add_reply_mutation().contains("addPullRequestReviewThreadReply"));
        assert!(resolve_thread_mutation().contains("resolveReviewThread"));
    }
}
