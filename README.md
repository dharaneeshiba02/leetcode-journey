<div align="center">

# 🐱 leetcode-journey ❤️

**An automated LeetCode → GitHub archive built in Rust, turning every accepted submission into a cozy story.**

[![Sync LeetCode](https://github.com/dharaneeshiba02/leetcode-journey/actions/workflows/sync.yml/badge.svg)](https://github.com/dharaneeshiba02/leetcode-journey/actions/workflows/sync.yml)
![Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=flat&logo=rust&logoColor=white)
![GitHub Actions](https://img.shields.io/badge/Automated%20by-GitHub%20Actions-2088FF?style=flat&logo=github-actions&logoColor=white)
![NVIDIA API](https://img.shields.io/badge/Storyteller-NVIDIA%20API-76B900?style=flat&logo=nvidia&logoColor=white)

*No background scripts. No browser extensions. Just clean code, daily automation, and warm algorithm stories.* 🐱

</div>

---

> *"Even the trickiest problem feels a little gentler when you turn it into a story you can walk through one step at a time."* ❤️

## ✨ What This Repo Does

Every day at **11:30 PM IST** (`0 18 * * *` UTC)—or anytime on demand—a GitHub Actions workflow runs a custom **Rust** binary (`lc_sync`) that:

1. **Fetches** newly accepted submissions directly from LeetCode's GraphQL API.
2. **Saves** the clean raw solution file inside `solutions/`.
3. **Writes** a companion Markdown guide in **Kaoruko Waguri's** warm, comforting storyteller voice—complete with an everyday analogy, a happy ending, and a 2-line Time & Space complexity recap.
4. **Commits & pushes** everything back to `main` automatically.

---

## 📂 Repository Structure

| Path | Purpose |
| :--- | :--- |
| `.github/workflows/sync.yml` | Scheduled daily cron + manual `workflow_dispatch` runner |
| `src/main.rs` | Rust sync engine (`lc_sync`) & NVIDIA storyteller client |
| `solutions/` | Auto-archived code files (`<slug>.<ext>`) and Waguri stories (`<slug>.md`) |
| `Cargo.toml` / `Cargo.lock` | Rust dependencies and locked build versions |
| `README.md` | Project overview & setup guide |

---

## ⚙️ Quick Setup (Fork / Self-Use)

<details>
<summary><b>Click to expand setup steps</b></summary>

1. **Fork or clone** this repository.
2. Go to **Settings → Secrets and variables → Actions → Secrets** and add:
   - `LEETCODE_SESSION` — Your LeetCode session cookie
   - `LEETCODE_CSRF` — Your LeetCode `csrftoken` cookie
   - `NVIDIA_API_KEY` — Your NVIDIA Build (`nvapi-...`) API key
3. Update `git config user.name` and `git config user.email` inside `.github/workflows/sync.yml` so automated commits match your GitHub account.
4. Open the **Actions** tab, pick **Sync LeetCode**, and click **Run workflow** for your first sync.

> **Security note:** Never commit cookies or API keys into source files—always keep them inside GitHub Actions **Secrets**.

</details>

---

<div align="center">

Made with **Rust**, curiosity, and a lot of patience 🐱❤️

</div>