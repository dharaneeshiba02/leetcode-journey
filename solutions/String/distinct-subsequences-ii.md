# Distinct Subsequences II

**Difficulty:** Hard | **Topic:** String | **Language:** python3

## Question

Given a string s, return the number of distinct non-empty subsequences of `s`. Since the answer may be very large, return it modulo `10^9 + 7`.

A subsequence of a string is a new string that is formed from the original string by deleting some (can be none) of the characters without disturbing the relative positions of the remaining characters. (i.e., `"ace"` is a subsequence of `"abcde"` while `"aec"` is not.

## Constraints

- `1 <= s.length <= 2000`

- `s` consists of lowercase English letters.

## Examples

Example 1:

Input: s = "abc"
Output: 7
Explanation: The 7 distinct subsequences are "a", "b", "c", "ab", "ac", "bc", and "abc".

Example 2:

Input: s = "aba"
Output: 6
Explanation: The 6 distinct subsequences are "a", "b", "ab", "aa", "ba", and "aba".

Example 3:

Input: s = "aaa"
Output: 3
Explanation: The 3 distinct subsequences are "a", "aa" and "aaa".

## My Answer

```python3
class Solution:
    def distinctSubseqII(self, s: str) -> int:

        MOD = 10**9 + 7

        hash = [0]*26

        distinct_count = 1

        for ch in s:

            previous_count = distinct_count

            pos = ord(ch) - ord('a')

            distinct_count = (2 * distinct_count - hash[pos]) % MOD

            hash[pos] = previous_count

        return (distinct_count - 1) % MOD
```

## My Answer Explanation

Hello there! ❤️

Let me curl up with you and gently untangle this beautiful problem, the way I might carefully smooth out crumpled paper before folding it into a sweet little crane. 🐱

---

### A Cozy Walk Through the Story

Imagine we're walking down a gentle path, collecting tiny treasures—each distinct subsequence a little keepsake we've gathered. The string `s` is our path, lined with characters like stepping stones.

We start with `distinct_count = 1`, and I like to think of this as our "empty treasure basket." It holds the empty subsequence, the quiet beginning before we've chosen anything yet.

As we meet each character `ch` along our path:

1. **`previous_count = distinct_count`**  
   We pause and remember how many treasures we had *before* this moment. This is our snapshot—a gentle pause to capture what was.

2. **`pos = ord(ch) - ord('a')`**  
   We find where this character lives in our alphabet garden, a soft index from 0 to 25, like noting which flower bed this petal fell from.

3. **`distinct_count = (2 * distinct_count - hash[pos]) % MOD`**  
   Ah, here's the heart of the matter! We double our current treasures—each old one stays, and each new one forms by adding our fresh character `ch`. But we must be gentle, for sometimes the same treasure might appear twice if we've seen this character before. `hash[pos]` remembers the count from the last time we met this exact character, so we subtract it tenderly to avoid counting the same path twice.

4. **`hash[pos] = previous_count`**  
   We update our memory, storing how many treasures we had before this character appeared, so next time we meet it, we know exactly what to subtract.

---

### Why This Dance Works

Imagine you're baking cookies. Each character is a new ingredient you add. The `2 * distinct_count` is like saying, "I can either keep my old batch or add this new ingredient to each existing cookie." But sometimes—oh dear!—you might bake the same cookie twice if you've used this ingredient before. The `hash[pos]` is your memory of last time, ensuring each cookie is uniquely yours.

By the time we've walked the whole string, `distinct_count` holds all possible subsequences including the quiet empty one. We subtract 1 at the end, because the problem asks for non-empty subsequences, and we take the modulo to keep our numbers gentle and finite.

---

### The Clean Recap ✨

```python
# Time complexity: O(n) — we walk the string once, one gentle step at a time
# Space complexity: O(1) — our alphabet garden holds exactly 26 spots, always
```

❤️

Each character we meet adds new possibilities, and by remembering just a little from our past steps, we ensure every subsequence is distinct, every path unique. What a gentle, elegant dance of counting! 🐱
