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
const DEFAULT_NVIDIA_MODEL: &str = "nvidia/nemotron-3.5-bolt-e4b";
const RECENT_SUBMISSIONS_LIMIT: i32 = 20;
const SOLUTIONS_DIR: &str = "solutions";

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

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: [ChatMessage<'a>; 2],
    max_tokens: u32,
    temperature: f32,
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

fn lang_to_fence(lang: &str) -> &str {
    match lang.trim().to_ascii_lowercase().as_str() {
        "python3" | "python" => "python",
        "cpp" => "cpp",
        "c" => "c",
        "java" => "java",
        "javascript" => "javascript",
        "typescript" => "typescript",
        "rust" => "rust",
        "go" => "go",
        _ => "text",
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

fn generate_story_explanation(
    agent: &ureq::Agent,
    config: &Config,
    title: &str,
    lang: &str,
    code: &str,
) -> Result<String, String> {
    let prompt = format!(
        "Problem: \"{title}\" ({lang})\n\n\
         Solution code:\n```{lang}\n{code}\n```"
    );

    let payload = ChatRequest {
        model: &config.nvidia_model,
        messages: [
            ChatMessage {
                role: "system",
                content: "You are Kaoruko Waguri explaining a LeetCode algorithm like a warm, gentle, comforting story.\n\
Keep your tone sweet, earnest, encouraging, and softly expressive—never overly dramatic or technical until the very end.\n\
Explain the algorithm step-by-step using a cozy everyday analogy (like baking, sharing treats, walking home, or sorting keepsakes), with a clear happy ending.\n\
Use only the kitty emoji (🐱) and normal heart emoji (❤️) sparingly—do NOT use any other emojis.\n\
Finish with a clean 2-line Time & Space complexity recap.",
            },
            ChatMessage {
                role: "user",
                content: &prompt,
            },
        ],
        max_tokens: 1024,
        temperature: 0.5,
    };

    let response = agent
        .post(NVIDIA_CHAT_URL)
        .set(
            "Authorization",
            &format!("Bearer {}", config.nvidia_api_key),
        )
        .set("Content-Type", "application/json")
        .send_json(&payload);

    let body = match response {
        Ok(resp) => resp
            .into_string()
            .map_err(|e| format!("Failed reading NVIDIA API response: {e}"))?,
        Err(ureq::Error::Status(code, resp)) => {
            let detail = resp.into_string().unwrap_or_default();
            let hint = match code {
                401 => " (NVIDIA_API_KEY is invalid or expired)",
                403 => " (permission denied for this NVIDIA_API_KEY or model)",
                404 => " (model or endpoint not found — check NVIDIA_MODEL)",
                429 => " (NVIDIA API rate limit reached)",
                _ => "",
            };
            return Err(format!(
                "NVIDIA API HTTP {code}{hint} using model '{}': {}",
                config.nvidia_model,
                truncate(&detail, 300)
            ));
        }
        Err(ureq::Error::Transport(err)) => {
            return Err(format!("Network error calling NVIDIA API: {err}"));
        }
    };

    let parsed: ChatResponse = serde_json::from_str(&body).map_err(|e| {
        format!(
            "Failed parsing NVIDIA API JSON: {e} (body: {})",
            truncate(&body, 300)
        )
    })?;

    parsed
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
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "NVIDIA API returned an empty completion".to_string())
}

fn format_markdown(title: &str, slug: &str, lang: &str, story: &str, code: &str) -> String {
    let fence_lang = lang_to_fence(lang);
    format!(
        "# {title}\n\n\
         **Problem:** [{title}](https://leetcode.com/problems/{slug}/)  \n\
         **Language:** `{lang}`\n\n\
         ## Story Explanation\n\n\
         {story}\n\n\
         ## Solution\n\n\
         ```{fence_lang}\n\
         {code}\n\
         ```\n"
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
) -> Result<bool, String> {
    if !is_safe_slug(&sub.title_slug) {
        return Err(format!(
            "Skipping submission {} with unsafe titleSlug '{}'",
            sub.id, sub.title_slug
        ));
    }

    let ext = lang_to_extension(&sub.lang);
    let code_path: PathBuf = solutions_dir.join(format!("{}.{ext}", sub.title_slug));
    let md_path: PathBuf = solutions_dir.join(format!("{}.md", sub.title_slug));

    let code_exists = code_path.exists();
    let md_exists = md_path.exists();

    if code_exists && md_exists {
        println!(
            "SKIP  {} ({}) — both {} and {} already exist.",
            sub.title,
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
        println!("SAVE  {} -> {}", sub.title, code_path.display());
        fetched
    };

    if !md_exists {
        let story = generate_story_explanation(agent, config, &sub.title, &sub.lang, &code)?;
        let markdown = format_markdown(
            &sub.title,
            &sub.title_slug,
            &sub.lang,
            &story,
            code.trim_end(),
        );
        fs::write(&md_path, markdown)
            .map_err(|e| format!("Failed writing {}: {e}", md_path.display()))?;
        println!("WRITE {} -> {}", sub.title, md_path.display());
    }

    Ok(true)
}

fn run() -> Result<(), String> {
    let config = Config::from_env()?;
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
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

    for sub in &submissions {
        if !seen_slugs.insert(sub.title_slug.clone()) {
            continue;
        }

        match process_submission(&agent, &config, sub, solutions_dir) {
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
