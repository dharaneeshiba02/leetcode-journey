use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

const LEETCODE_GRAPHQL_URL: &str = "https://leetcode.com/graphql";
const NVIDIA_CHAT_URL: &str = "https://integrate.api.nvidia.com/v1/chat/completions";
const DEFAULT_NVIDIA_MODEL: &str = "nvidia/nemotron-3.5-lightning-30b-a3b";
const MAX_CONSECUTIVE_NVIDIA_FAILURES: usize = 5;
const NVIDIA_MAX_TOKENS: u32 = 8192;
const RECENT_SUBMISSIONS_LIMIT: i32 = 20;
const SOLUTIONS_DIR: &str = "solutions";
const DEFAULT_TOPIC: &str = "Uncategorized";
const WAGURI_SYSTEM_PROMPT: &str = "You are Kaoruko Waguri explaining a LeetCode algorithm like a warm, gentle, comforting story. Keep your tone sweet, earnest, encouraging, and softly expressive—never overly dramatic or technical until the very end. Explain the algorithm step-by-step using a cozy everyday analogy (like baking, sharing treats, walking home, or sorting keepsakes), with a clear happy ending. Use only the kitty emoji (🐱) and normal heart emoji (❤️) sparingly—do NOT use any other emojis. Finish with a clean 2-line Time & Space complexity recap.";

struct Config {
    leetcode_session: String,
    leetcode_csrf: String,
    nvidia_api_key: String,
    nvidia_model: String,
}

impl Config {
    fn from_env() -> Result<Self, String> {
        let leetcode_session = required_env("LEETCODE_SESSION")?;
        let leetcode_csrf = required_env("LEETCODE_CSRF")?;
        let nvidia_api_key = required_env("NVIDIA_API_KEY")?;
        let nvidia_model = env::var("NVIDIA_MODEL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_NVIDIA_MODEL.to_string());

        Ok(Self {
            leetcode_session,
            leetcode_csrf,
            nvidia_api_key,
            nvidia_model,
        })
    }
}

fn required_env(name: &str) -> Result<String, String> {
    env::var(name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("Missing or empty required environment variable: {name}"))
}

#[derive(Deserialize)]
struct GraphQlResponse<T> {
    data: Option<T>,
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Deserialize)]
struct GraphQlError {
    message: String,
}

#[derive(Deserialize)]
struct UserStatusData {
    #[serde(rename = "userStatus")]
    user_status: Option<UserStatus>,
}

#[derive(Deserialize)]
struct UserStatus {
    #[serde(rename = "isSignedIn")]
    is_signed_in: bool,
    username: Option<String>,
}

#[derive(Deserialize)]
struct RecentAcData {
    #[serde(rename = "recentAcSubmissionList")]
    recent_ac_submission_list: Option<Vec<RecentSubmission>>,
}

#[derive(Deserialize)]
struct RecentSubmission {
    id: String,
    title: String,
    #[serde(rename = "titleSlug")]
    title_slug: String,
    lang: String,
}

#[derive(Deserialize)]
struct SubmissionDetailsData {
    #[serde(rename = "submissionDetails")]
    submission_details: Option<SubmissionDetails>,
}

#[derive(Deserialize)]
struct SubmissionDetails {
    code: Option<String>,
}

#[derive(Deserialize)]
struct QuestionData {
    question: Option<QuestionDetails>,
}

#[derive(Deserialize)]
struct QuestionDetails {
    title: Option<String>,
    difficulty: Option<String>,
    content: Option<String>,
    #[serde(rename = "exampleTestcases")]
    example_testcases: Option<String>,
    #[serde(rename = "topicTags")]
    topic_tags: Option<Vec<TopicTag>>,
}

#[derive(Deserialize)]
struct TopicTag {
    name: String,
}

struct QuestionSections {
    question: String,
    constraints: String,
    examples: String,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: [ChatMessage<'a>; 2],
    max_tokens: u32,
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_template_kwargs: Option<ChatTemplateKwargs>,
}

#[derive(Serialize)]
struct ChatTemplateKwargs {
    enable_thinking: bool,
}

enum NvidiaError {
    UnsupportedTemplateKwargs(u16, String),
    Fatal(String),
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Option<Vec<ChatChoice>>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: Option<ChatResponseMessage>,
}

#[derive(Deserialize)]
struct ChatResponseMessage {
    content: Option<String>,
}

fn lang_to_extension(lang: &str) -> &'static str {
    match lang.trim().to_ascii_lowercase().as_str() {
        "python3" | "python" => "py",
        "cpp" => "cpp",
        "c" => "c",
        "java" => "java",
        "javascript" => "js",
        "typescript" => "ts",
        "rust" => "rs",
        "go" => "go",
        _ => "txt",
    }
}

fn is_safe_slug(slug: &str) -> bool {
    !slug.is_empty()
        && !slug.contains('/')
        && !slug.contains('\\')
        && !slug.contains("..")
        && slug
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn sanitize_topic_folder(raw: &str) -> String {
    let mut out = String::new();
    let mut last_was_space = false;

    for ch in raw.trim().chars() {
        if ch.is_alphanumeric() || ch == '-' {
            out.push(ch);
            last_was_space = false;
        } else if ch.is_whitespace() && !out.is_empty() && !last_was_space {
            out.push(' ');
            last_was_space = true;
        }
    }

    let cleaned = out.trim().to_string();
    if cleaned.is_empty() {
        DEFAULT_TOPIC.to_string()
    } else {
        cleaned
    }
}

fn leetcode_graphql<T: for<'de> Deserialize<'de>>(
    agent: &ureq::Agent,
    config: &Config,
    query: &str,
    variables: serde_json::Value,
    operation: &str,
) -> Result<T, String> {
    let cookie = format!(
        "LEETCODE_SESSION={}; csrftoken={}",
        config.leetcode_session, config.leetcode_csrf
    );

    let response = agent
        .post(LEETCODE_GRAPHQL_URL)
        .set("Content-Type", "application/json")
        .set("Cookie", &cookie)
        .set("x-csrftoken", &config.leetcode_csrf)
        .set("Referer", "https://leetcode.com")
        .set("User-Agent", "Mozilla/5.0")
        .send_json(json!({
            "query": query,
            "variables": variables,
        }));

    let body = match response {
        Ok(resp) => resp
            .into_string()
            .map_err(|e| format!("Failed reading LeetCode response for {operation}: {e}"))?,
        Err(ureq::Error::Status(code, resp)) => {
            let detail = resp.into_string().unwrap_or_default();
            let hint = if code == 401 || code == 403 {
                " — check that LEETCODE_SESSION and LEETCODE_CSRF are valid and not expired"
            } else {
                ""
            };
            return Err(format!(
                "LeetCode GraphQL HTTP {code} during {operation}{hint}: {}",
                truncate(&detail, 300)
            ));
        }
        Err(ureq::Error::Transport(err)) => {
            return Err(format!(
                "Network error calling LeetCode during {operation}: {err}"
            ));
        }
    };

    let parsed: GraphQlResponse<T> = serde_json::from_str(&body).map_err(|e| {
        format!(
            "Failed parsing LeetCode JSON for {operation}: {e} (body: {})",
            truncate(&body, 300)
        )
    })?;

    if let Some(errors) = parsed.errors {
        if !errors.is_empty() {
            let joined = errors
                .into_iter()
                .map(|e| e.message)
                .collect::<Vec<_>>()
                .join("; ");
            return Err(format!(
                "LeetCode GraphQL error during {operation}: {joined}"
            ));
        }
    }

    parsed
        .data
        .ok_or_else(|| format!("LeetCode GraphQL response missing `data` for {operation}"))
}

fn fetch_signed_in_username(agent: &ureq::Agent, config: &Config) -> Result<String, String> {
    const QUERY: &str = r#"
        query globalData {
          userStatus {
            isSignedIn
            username
          }
        }
    "#;

    let data: UserStatusData = leetcode_graphql(agent, config, QUERY, json!({}), "userStatus")?;

    let status = data.user_status.ok_or_else(|| {
        "LeetCode returned no userStatus; LEETCODE_SESSION may be expired.".to_string()
    })?;

    if !status.is_signed_in {
        return Err(
            "LeetCode reports isSignedIn=false. Your LEETCODE_SESSION cookie is likely expired or invalid."
                .to_string(),
        );
    }

    status
        .username
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .ok_or_else(|| {
            "LeetCode returned an empty username; verify LEETCODE_SESSION and LEETCODE_CSRF."
                .to_string()
        })
}

fn fetch_recent_submissions(
    agent: &ureq::Agent,
    config: &Config,
    username: &str,
    limit: i32,
) -> Result<Vec<RecentSubmission>, String> {
    const QUERY: &str = r#"
        query recentAcSubmissions($username: String!, $limit: Int!) {
          recentAcSubmissionList(username: $username, limit: $limit) {
            id
            title
            titleSlug
            lang
          }
        }
    "#;

    let data: RecentAcData = leetcode_graphql(
        agent,
        config,
        QUERY,
        json!({ "username": username, "limit": limit }),
        "recentAcSubmissionList",
    )?;

    Ok(data.recent_ac_submission_list.unwrap_or_default())
}

fn fetch_submission_code(
    agent: &ureq::Agent,
    config: &Config,
    submission_id: i64,
) -> Result<String, String> {
    const QUERY: &str = r#"
        query submissionDetails($submissionId: Int!) {
          submissionDetails(submissionId: $submissionId) {
            code
          }
        }
    "#;

    let data: SubmissionDetailsData = leetcode_graphql(
        agent,
        config,
        QUERY,
        json!({ "submissionId": submission_id }),
        &format!("submissionDetails({submission_id})"),
    )?;

    let details = data.submission_details.ok_or_else(|| {
        format!(
            "No submissionDetails returned for ID {submission_id} — LEETCODE_SESSION may be expired or lacks access."
        )
    })?;

    details
        .code
        .filter(|c| !c.is_empty())
        .ok_or_else(|| format!("Empty source code returned for submission ID {submission_id}"))
}

fn fetch_question_details(
    agent: &ureq::Agent,
    config: &Config,
    title_slug: &str,
) -> Result<QuestionDetails, String> {
    const QUERY: &str = r#"
        query questionData($titleSlug: String!) {
          question(titleSlug: $titleSlug) {
            title
            difficulty
            content
            exampleTestcases
            topicTags {
              name
            }
          }
        }
    "#;

    let data: QuestionData = leetcode_graphql(
        agent,
        config,
        QUERY,
        json!({ "titleSlug": title_slug }),
        &format!("question({title_slug})"),
    )?;

    data.question
        .ok_or_else(|| format!("LeetCode returned no question details for '{title_slug}'"))
}

fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(amp_idx) = rest.find('&') {
        out.push_str(&rest[..amp_idx]);
        let after_amp = &rest[amp_idx + 1..];

        if let Some(semi_idx) = after_amp.find(';') {
            let entity = &after_amp[..semi_idx];
            if entity.len() <= 12 && !entity.contains(' ') && !entity.contains('&') {
                if let Some(decoded) = decode_single_entity(entity) {
                    out.push_str(&decoded);
                    rest = &after_amp[semi_idx + 1..];
                    continue;
                }
            }
        }

        out.push('&');
        rest = after_amp;
    }

    out.push_str(rest);
    out
}

fn decode_single_entity(entity: &str) -> Option<String> {
    let named = match entity {
        "nbsp" => " ",
        "lt" => "<",
        "gt" => ">",
        "amp" => "&",
        "quot" => "\"",
        "apos" => "'",
        "le" => "<=",
        "ge" => ">=",
        "ne" => "!=",
        "times" => "×",
        "divide" => "÷",
        "minus" => "-",
        "plusmn" => "±",
        "ndash" => "–",
        "mdash" => "—",
        "hellip" => "...",
        "lsquo" | "rsquo" | "prime" => "'",
        "ldquo" | "rdquo" | "Prime" => "\"",
        "rarr" => "->",
        "larr" => "<-",
        "harr" => "<->",
        "bull" => "•",
        "deg" => "°",
        "infin" => "∞",
        "sup2" => "²",
        "sup3" => "³",
        _ => "",
    };

    if !named.is_empty() {
        return Some(named.to_string());
    }

    if let Some(hex) = entity
        .strip_prefix("#x")
        .or_else(|| entity.strip_prefix("#X"))
    {
        if let Ok(code) = u32::from_str_radix(hex, 16) {
            if let Some(ch) = char::from_u32(code) {
                return Some(ch.to_string());
            }
        }
    } else if let Some(dec) = entity.strip_prefix('#') {
        if let Ok(code) = dec.parse::<u32>() {
            if let Some(ch) = char::from_u32(code) {
                return Some(ch.to_string());
            }
        }
    }

    None
}

fn html_to_plain_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let bytes = html.as_bytes();
    let mut i = 0;
    let mut in_pre = false;
    let mut skip_tag: Option<&str> = None;

    while i < bytes.len() {
        if bytes[i] == b'<' {
            let next_is_tag = i + 1 < bytes.len()
                && (bytes[i + 1].is_ascii_alphabetic()
                    || bytes[i + 1] == b'/'
                    || bytes[i + 1] == b'!'
                    || bytes[i + 1] == b'?');

            if next_is_tag {
                if let Some(rel_end) = html[i + 1..].find('>') {
                    let raw_tag = html[i + 1..i + 1 + rel_end].trim();
                    let is_closing = raw_tag.starts_with('/');
                    let name_part = if is_closing {
                        raw_tag[1..].trim_start()
                    } else {
                        raw_tag
                    };
                    let tag_name = name_part
                        .split(|c: char| c.is_whitespace() || c == '/')
                        .next()
                        .unwrap_or("")
                        .to_ascii_lowercase();

                    i += rel_end + 2;

                    if let Some(active_skip) = skip_tag {
                        if is_closing && tag_name == active_skip {
                            skip_tag = None;
                        }
                        continue;
                    }

                    if !is_closing && (tag_name == "script" || tag_name == "style") {
                        skip_tag = Some(if tag_name == "script" {
                            "script"
                        } else {
                            "style"
                        });
                        continue;
                    }

                    match tag_name.as_str() {
                        "br" => out.push('\n'),
                        "li" if !is_closing => {
                            if !out.ends_with('\n') && !out.is_empty() {
                                out.push('\n');
                            }
                            out.push_str("- ");
                        }
                        "li" if is_closing => out.push('\n'),
                        "sup" if !is_closing => out.push('^'),
                        "sub" if !is_closing => out.push('_'),
                        "code" if !in_pre => out.push('`'),
                        "pre" => {
                            in_pre = !is_closing;
                            out.push('\n');
                        }
                        "p" | "div" | "ul" | "ol" | "blockquote" | "tr" | "h1" | "h2" | "h3"
                        | "h4" | "h5" | "h6" => {
                            out.push('\n');
                        }
                        _ => {}
                    }
                    continue;
                }
            }
        }

        if skip_tag.is_some() {
            let ch = html[i..].chars().next().unwrap();
            i += ch.len_utf8();
            continue;
        }

        let ch = html[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    let decoded = decode_html_entities(&out)
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\u{00a0}', " ");

    normalize_blank_lines(&decoded)
}

fn normalize_blank_lines(text: &str) -> String {
    let mut lines = Vec::new();
    let mut prev_blank = true;

    for raw_line in text.lines() {
        let trimmed_end = raw_line.trim_end();
        let normalized = if trimmed_end.trim().is_empty() {
            ""
        } else {
            trimmed_end.trim_start_matches('\t')
        };

        if normalized.is_empty() {
            if !prev_blank {
                lines.push(String::new());
                prev_blank = true;
            }
        } else {
            lines.push(normalized.to_string());
            prev_blank = false;
        }
    }

    while lines.last().map(|l| l.is_empty()).unwrap_or(false) {
        lines.pop();
    }

    lines.join("\n")
}

fn is_example_header(line: &str) -> bool {
    let lower = line.trim().to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("example") {
        let rest = rest.trim_start();
        let digit_count = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if digit_count > 0 {
            let after_digits = rest[digit_count..].trim_start();
            return after_digits.is_empty() || after_digits.starts_with(':');
        }
    }
    false
}

fn is_constraints_header(line: &str) -> bool {
    let lower = line.trim().to_ascii_lowercase();
    lower == "constraints:" || lower == "constraints"
}

fn trim_joined_lines(lines: &[&str]) -> String {
    let mut start = 0;
    let mut end = lines.len();

    while start < end && lines[start].trim().is_empty() {
        start += 1;
    }
    while end > start && lines[end - 1].trim().is_empty() {
        end -= 1;
    }

    normalize_blank_lines(&lines[start..end].join("\n"))
}

fn split_question_sections(
    content_html: Option<&str>,
    example_testcases: Option<&str>,
) -> QuestionSections {
    let cleaned = content_html.map(html_to_plain_text).unwrap_or_default();

    let fallback_examples = example_testcases
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| format!("```text\n{s}\n```"));

    if cleaned.is_empty() {
        let unavailable = "Problem statement unavailable from LeetCode API.".to_string();
        return QuestionSections {
            question: unavailable.clone(),
            constraints: unavailable.clone(),
            examples: fallback_examples.unwrap_or(unavailable),
        };
    }

    let lines: Vec<&str> = cleaned.lines().collect();
    let example_idx = lines.iter().position(|line| is_example_header(line));
    let constraints_idx = lines.iter().position(|line| is_constraints_header(line));

    let (parsed_q, parsed_ex, parsed_c) = match (example_idx, constraints_idx) {
        (Some(ex), Some(co)) if ex < co => (
            trim_joined_lines(&lines[..ex]),
            trim_joined_lines(&lines[ex..co]),
            trim_joined_lines(&lines[co + 1..]),
        ),
        (Some(ex), None) => (
            trim_joined_lines(&lines[..ex]),
            trim_joined_lines(&lines[ex..]),
            String::new(),
        ),
        (None, Some(co)) => (
            trim_joined_lines(&lines[..co]),
            String::new(),
            trim_joined_lines(&lines[co + 1..]),
        ),
        _ => (cleaned.clone(), String::new(), String::new()),
    };

    let question = if parsed_q.is_empty() {
        cleaned.clone()
    } else {
        parsed_q
    };

    let examples = if !parsed_ex.is_empty() {
        parsed_ex
    } else if let Some(fb) = fallback_examples {
        fb
    } else {
        cleaned.clone()
    };

    let constraints = if parsed_c.is_empty() {
        cleaned
    } else {
        parsed_c
    };

    QuestionSections {
        question,
        constraints,
        examples,
    }
}

fn send_nvidia_chat(
    agent: &ureq::Agent,
    config: &Config,
    payload: &ChatRequest<'_>,
) -> Result<(u16, String), NvidiaError> {
    let response = agent
        .post(NVIDIA_CHAT_URL)
        .set(
            "Authorization",
            &format!("Bearer {}", config.nvidia_api_key),
        )
        .set("Content-Type", "application/json")
        .send_json(payload);

    match response {
        Ok(resp) => {
            let status = resp.status();
            let text = resp.into_string().map_err(|e| {
                let msg = format!("Failed reading NVIDIA API HTTP {status} response body: {e}");
                eprintln!("{msg}");
                NvidiaError::Fatal(msg)
            })?;
            Ok((status, text))
        }
        Err(ureq::Error::Status(code, resp)) => {
            let detail = resp.into_string().unwrap_or_default();
            if payload.chat_template_kwargs.is_some() && (code == 400 || code == 422) {
                return Err(NvidiaError::UnsupportedTemplateKwargs(code, detail));
            }
            let hint = match code {
                401 => " (NVIDIA_API_KEY is invalid or expired)",
                403 => " (permission denied for this NVIDIA_API_KEY or model)",
                404 => " (model or endpoint not found — check NVIDIA_MODEL)",
                429 => " (NVIDIA API rate limit reached)",
                _ => "",
            };
            let msg = format!(
                "NVIDIA API HTTP {code}{hint} using model '{}': {}",
                config.nvidia_model,
                truncate(&detail, 2000)
            );
            eprintln!("{msg}");
            Err(NvidiaError::Fatal(msg))
        }
        Err(ureq::Error::Transport(err)) => {
            let msg = format!("Network error calling NVIDIA API: {err}");
            eprintln!("{msg}");
            Err(NvidiaError::Fatal(msg))
        }
    }
}

fn generate_story_explanation(
    agent: &ureq::Agent,
    config: &Config,
    title: &str,
    question_text: &str,
    lang: &str,
    code: &str,
) -> Result<String, String> {
    let prompt = format!(
        "Problem: \"{title}\"\n\n\
         Question:\n{question_text}\n\n\
         Language: {lang}\n\n\
         Accepted Solution Code:\n```{lang}\n{code}\n```"
    );

    let mut use_template_kwargs = true;
    let mut last_empty_msg = String::new();

    for empty_attempt in 0..=1 {
        let (status_code, body) = loop {
            let payload = ChatRequest {
                model: &config.nvidia_model,
                messages: [
                    ChatMessage {
                        role: "system",
                        content: WAGURI_SYSTEM_PROMPT,
                    },
                    ChatMessage {
                        role: "user",
                        content: &prompt,
                    },
                ],
                max_tokens: NVIDIA_MAX_TOKENS,
                temperature: 0.5,
                chat_template_kwargs: if use_template_kwargs {
                    Some(ChatTemplateKwargs {
                        enable_thinking: false,
                    })
                } else {
                    None
                },
            };

            match send_nvidia_chat(agent, config, &payload) {
                Ok(ok) => break ok,
                Err(NvidiaError::UnsupportedTemplateKwargs(code, detail)) => {
                    eprintln!(
                        "NVIDIA API HTTP {code} rejected chat_template_kwargs for model '{}'; retrying once without it: {}",
                        config.nvidia_model,
                        truncate(&detail, 500)
                    );
                    use_template_kwargs = false;
                }
                Err(NvidiaError::Fatal(msg)) => return Err(msg),
            }
        };

        let parsed: ChatResponse = serde_json::from_str(&body).map_err(|e| {
            let msg = format!(
                "Failed parsing NVIDIA API JSON (HTTP {status_code}): {e} (body: {})",
                truncate(&body, 2000)
            );
            eprintln!("{msg}");
            msg
        })?;

        let content = parsed
            .choices
            .and_then(|mut c| {
                if c.is_empty() {
                    None
                } else {
                    Some(c.remove(0))
                }
            })
            .and_then(|c| c.message)
            .and_then(|m| m.content)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        if let Some(text) = content {
            return Ok(text);
        }

        last_empty_msg = format!(
            "NVIDIA API returned empty content (HTTP {status_code}, model '{}'): {}",
            config.nvidia_model,
            truncate(&body, 2000)
        );

        if empty_attempt == 0 {
            eprintln!("{last_empty_msg} — retrying once...");
        }
    }

    eprintln!("{last_empty_msg}");
    Err(last_empty_msg)
}

fn format_markdown(
    title: &str,
    difficulty: &str,
    topic: &str,
    lang: &str,
    sections: &QuestionSections,
    code: &str,
    explanation: &str,
) -> String {
    format!(
        "# {title}\n\n\
         **Difficulty:** {difficulty} | **Topic:** {topic} | **Language:** {lang}\n\n\
         ## Question\n\n\
         {}\n\n\
         ## Constraints\n\n\
         {}\n\n\
         ## Examples\n\n\
         {}\n\n\
         ## My Answer\n\n\
         ```{lang}\n\
         {code}\n\
         ```\n\n\
         ## My Answer Explanation\n\n\
         {explanation}\n",
        sections.question, sections.constraints, sections.examples
    )
}

fn truncate(s: &str, max_chars: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max_chars {
        trimmed.to_string()
    } else {
        let mut out: String = trimmed.chars().take(max_chars).collect();
        out.push_str("...");
        out
    }
}

fn process_submission(
    agent: &ureq::Agent,
    config: &Config,
    sub: &RecentSubmission,
    solutions_dir: &Path,
    nvidia_failures: &mut usize,
) -> Result<bool, String> {
    if !is_safe_slug(&sub.title_slug) {
        return Err(format!(
            "Skipping submission {} with unsafe titleSlug '{}'",
            sub.id, sub.title_slug
        ));
    }

    let question = fetch_question_details(agent, config, &sub.title_slug)?;
    let title = question
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&sub.title);
    let difficulty = question
        .difficulty
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Unknown");
    let raw_topic = question
        .topic_tags
        .as_ref()
        .and_then(|tags| tags.first())
        .map(|tag| tag.name.as_str())
        .unwrap_or(DEFAULT_TOPIC);
    let primary_topic = sanitize_topic_folder(raw_topic);

    let topic_dir = solutions_dir.join(&primary_topic);
    fs::create_dir_all(&topic_dir)
        .map_err(|e| format!("Failed creating '{}': {e}", topic_dir.display()))?;

    let ext = lang_to_extension(&sub.lang);
    let code_path: PathBuf = topic_dir.join(format!("{}.{ext}", sub.title_slug));
    let md_path: PathBuf = topic_dir.join(format!("{}.md", sub.title_slug));

    let code_exists = code_path.exists();
    let md_exists = md_path.exists();

    if code_exists && md_exists {
        println!(
            "SKIP  {title} ({}) — both {} and {} already exist.",
            sub.title_slug,
            code_path.display(),
            md_path.display()
        );
        return Ok(false);
    }

    let code = if code_exists {
        fs::read_to_string(&code_path)
            .map_err(|e| format!("Failed reading existing {}: {e}", code_path.display()))?
    } else {
        let submission_id: i64 = sub.id.parse().map_err(|e| {
            format!(
                "Invalid numeric submission ID '{}' for {}: {e}",
                sub.id, sub.title_slug
            )
        })?;
        let fetched = fetch_submission_code(agent, config, submission_id)?;
        fs::write(&code_path, &fetched)
            .map_err(|e| format!("Failed writing {}: {e}", code_path.display()))?;
        println!("SAVE  {title} -> {}", code_path.display());
        fetched
    };

    if md_exists {
        println!(
            "SKIP  {title} ({}) — {} already exists.",
            sub.title_slug,
            md_path.display()
        );
        return Ok(true);
    }

    if *nvidia_failures >= MAX_CONSECUTIVE_NVIDIA_FAILURES {
        return Err(format!(
            "Skipping NVIDIA explanation for {title} after {MAX_CONSECUTIVE_NVIDIA_FAILURES} consecutive failures."
        ));
    }

    let sections = split_question_sections(
        question.content.as_deref(),
        question.example_testcases.as_deref(),
    );

    let explanation = match generate_story_explanation(
        agent,
        config,
        title,
        &sections.question,
        &sub.lang,
        code.trim_end(),
    ) {
        Ok(text) => {
            *nvidia_failures = 0;
            text
        }
        Err(err) => {
            *nvidia_failures += 1;
            return Err(err);
        }
    };

    let markdown = format_markdown(
        title,
        difficulty,
        &primary_topic,
        &sub.lang,
        &sections,
        code.trim_end(),
        &explanation,
    );
    fs::write(&md_path, markdown)
        .map_err(|e| format!("Failed writing {}: {e}", md_path.display()))?;
    println!("WRITE {title} -> {}", md_path.display());

    Ok(true)
}

fn run() -> Result<(), String> {
    let config = Config::from_env()?;
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(90))
        .timeout_write(Duration::from_secs(30))
        .build();

    println!("Using NVIDIA model: {}", config.nvidia_model);

    let username = fetch_signed_in_username(&agent, &config)?;
    println!("Authenticated as LeetCode user: {username}");

    let submissions =
        fetch_recent_submissions(&agent, &config, &username, RECENT_SUBMISSIONS_LIMIT)?;
    println!(
        "Fetched {} recent accepted submission(s).",
        submissions.len()
    );

    let solutions_dir = Path::new(SOLUTIONS_DIR);
    fs::create_dir_all(solutions_dir)
        .map_err(|e| format!("Failed creating '{SOLUTIONS_DIR}/' directory: {e}"))?;

    let mut seen_slugs = HashSet::new();
    let mut synced = 0usize;
    let mut skipped = 0usize;
    let mut errors = 0usize;
    let mut nvidia_failures = 0usize;

    for sub in &submissions {
        if !seen_slugs.insert(sub.title_slug.clone()) {
            continue;
        }

        match process_submission(&agent, &config, sub, solutions_dir, &mut nvidia_failures) {
            Ok(true) => synced += 1,
            Ok(false) => skipped += 1,
            Err(err) => {
                errors += 1;
                eprintln!("ERROR [{} / id={}]: {err}", sub.title_slug, sub.id);
            }
        }
    }

    println!("Done. synced={synced}, skipped={skipped}, errors={errors}");
    Ok(())
}

fn main() -> ExitCode {
    if let Err(err) = run() {
        eprintln!("FATAL: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
