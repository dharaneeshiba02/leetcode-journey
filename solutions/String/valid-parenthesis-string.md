# Valid Parenthesis String

**Difficulty:** Medium | **Topic:** String | **Language:** python3

## Question

Given a string `s` containing only three types of characters: `'('`, `')'` and `'*'`, return `true` if `s` is valid.

The following rules define a valid string:

- Any left parenthesis `'('` must have a corresponding right parenthesis `')'`.

- Any right parenthesis `')'` must have a corresponding left parenthesis `'('`.

- Left parenthesis `'('` must go before the corresponding right parenthesis `')'`.

- `'*'` could be treated as a single right parenthesis `')'` or a single left parenthesis `'('` or an empty string `""`.

## Constraints

- `1 <= s.length <= 100`

- `s[i]` is `'('`, `')'` or `'*'`.

## Examples

Example 1:

Input: s = "()"
Output: true

Example 2:

Input: s = "(*)"
Output: true

Example 3:

Input: s = "(*))"
Output: true

Example 4:

Input: s = "("
Output: false

## My Answer

```python3
class Solution:
    def checkValidString(self, s: str) -> bool:
        op = []
        ast = []

        for i in range(len(s)):
            if s[i] == '(':
                op.append(i)

            elif s[i] == '*':
                ast.append(i)

            else:
                if op:
                    op.pop()
                elif ast:
                    ast.pop()
                else:
                    return False

        while op and ast:
            if op[-1] < ast[-1]:
                op.pop()
                ast.pop()
            else:
                return False

        return not op
```

## My Answer Explanation

Hello there! ❤️

Let me curl up with you and talk about today's cozy problem — Valid Parenthesis String. Imagine you're holding a soft blanket of a string, woven with three types of threads: left parentheses `(`, right parentheses `)`, and mysterious stars `*`. Each star is like a flexible thread that can become whatever we need it to be — a left parenthesis, a right parenthesis, or simply fade away into nothing.

Our goal? To check if this string can be balanced, like a perfectly stacked pile of books where every left parenthesis has its matching right partner, and they respect the order — left always comes before its right.

Let me walk through the solution, step by gentle step:

---

### 🌟 The Heart of the Matter

We meet two special friends along the way:
- `op` — a list tracking where our left parentheses `(` set up camp
- `ast` — a list tracking where our stars `*` are positioned

As we stroll through the string from left to right, we note their positions:

```python
for i in range(len(s)):
    if s[i] == '(':
        op.append(i)          # Left parenthesis joins the group
    elif s[i] == '*':
        ast.append(i)         # Star finds its spot
    else:  # s[i] == ')'
        if op:                # Can we match with a left parenthesis?
            op.pop()          # Yes! They hold hands and leave
        elif ast:             # No left parenthesis? Maybe a star can be a left parenthesis
            ast.pop()         # The star transforms and leaves
        else:                 # Oh dear, no partner at all
            return False      # The string feels incomplete
```

---

### 🌟 The Gentle Resolution

After our walk, we might still have some unmatched left parentheses or stars lingering. But here's where the magic happens:

```python
while op and ast:
    if op[-1] < ast[-1]:      # Can this left parenthesis find its star partner?
        op.pop()              # Yes! The left parenthesis comes before the star
        ast.pop()             # They vanish together
    else:
        return False          # No — the star came first, can't help this left parenthesis

return not op                 # If no left parentheses are left unmatched, we're happy!
```

Think of it like this: any remaining left parenthesis needs a star that comes after it to become its right partner. We check from the end backward — if every left parenthesis has a star waiting after it, we can pair them up and feel at peace.

---

### ✨ The Happy Ending

If we've made it this far without returning False, and no lonely left parentheses remain, the string is valid! The stars have been flexible enough, the parentheses have found their partners, and order is preserved.

```python
return not op   # True if all left parentheses found their stars or partners
```

---

### 📊 Complexity Recap (in quiet ink)

If you'd like, I can recite the statistics:

**Time Complexity:** `O(n)` — We walk through the string once, then possibly do a little backward dance, but each character is visited at most a couple of times.

**Space Complexity:** `O(n)` — In the worst case, every character could be a parenthesis or star, filling our lists.

---

Thank you for walking this path with me. Remember, like stars in a string, we all have the flexibility to adapt and find our place, as long as we keep respecting the order and each other. 🐱❤️
