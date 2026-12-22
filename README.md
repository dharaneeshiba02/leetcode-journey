# leetcode-journey

A self-contained, scheduled LeetCode-to-GitHub sync pipeline written in pure Rust (`lc_sync`). Every day at 5:30 PM IST (`0 12 * * *` UTC, Asia/Kolkata), GitHub Actions fetches your latest 20 accepted LeetCode submissions, saves the raw code to `solutions/<titleSlug>.<ext>`, generates a short storytelling explanation with a 2-line complexity recap via NVIDIA's API in `solutions/<titleSlug>.md`, and commits any new files.

## Setup

### 1. Add GitHub Repository Secrets

Go to **Settings → Secrets and variables → Actions → New repository secret** and add:

| Secret | Where to get it |
| --- | --- |
| `LEETCODE_SESSION` | Log in to `leetcode.com`, open browser DevTools → **Application → Cookies → `https://leetcode.com`**, and copy `LEETCODE_SESSION`. |
| `LEETCODE_CSRF` | From the same cookies list, copy `csrftoken`. |
| `NVIDIA_API_KEY` | Create an API key at [build.nvidia.com](https://build.nvidia.com/). |
| `USER_EMAIL` | Your verified GitHub email or noreply address (`<id>+<username>@users.noreply.github.com`) used as the git commit author email. |

Optionally, you can set the `NVIDIA_MODEL` environment variable locally (defaults to `nvidia/nemotron-3.5-bolt-e4b`).

### 2. Set Your Git Author Details

Open [`.github/workflows/sync.yml`](.github/workflows/sync.yml) and replace the placeholders so synced commits count toward your GitHub contribution graph:

- `REPLACE_WITH_GITHUB_USERNAME` → your GitHub username
- `REPLACE_WITH_GITHUB_EMAIL` → your verified GitHub email (or your `<id>+<username>@users.noreply.github.com` noreply address)

### 3. Run the Workflow Manually

1. Open the **Actions** tab in your GitHub repository.
2. Select **Sync LeetCode** in the left sidebar.
3. Click **Run workflow** → **Run workflow** to trigger an immediate sync.

After that, the workflow will run automatically every day at 5:30 PM IST (Asia/Kolkata).
