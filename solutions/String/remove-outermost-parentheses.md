# Remove Outermost Parentheses

**Difficulty:** Easy | **Topic:** String | **Language:** python3

## Question

A valid parentheses string is either empty `""`, `"(" + A + ")"`, or `A + B`, where `A` and `B` are valid parentheses strings, and `+` represents string concatenation.

- For example, `""`, `"()"`, `"(())()"`, and `"(()(()))"` are all valid parentheses strings.

A valid parentheses string `s` is primitive if it is nonempty, and there does not exist a way to split it into `s = A + B`, with `A` and `B` nonempty valid parentheses strings.

Given a valid parentheses string `s`, consider its primitive decomposition: `s = P_1 + P_2 + ... + P_k`, where `P_i` are primitive valid parentheses strings.

Return `s` after removing the outermost parentheses of every primitive string in the primitive decomposition of `s`.

## Constraints

- `1 <= s.length <= 10^5`

- `s[i]` is either `'('` or `')'`.

- `s` is a valid parentheses string.

## Examples

Example 1:

Input: s = "(()())(())"
Output: "()()()"
Explanation:
The input string is "(()())(())", with primitive decomposition "(()())" + "(())".
After removing outer parentheses of each part, this is "()()" + "()" = "()()()".

Example 2:

Input: s = "(()())(())(()(()))"
Output: "()()()()(())"
Explanation:
The input string is "(()())(())(()(()))", with primitive decomposition "(()())" + "(())" + "(()(()))".
After removing outer parentheses of each part, this is "()()" + "()" + "()(())" = "()()()()(())".

Example 3:

Input: s = "()()"
Output: ""
Explanation:
The input string is "()()", with primitive decomposition "()" + "()".
After removing outer parentheses of each part, this is "" + "" = "".

## My Answer

```python3
class Solution:
    def removeOuterParentheses(self, s: str) -> str:

        counter = 0
        result = ""

        for ch in s:
            if ch == ')':
                counter -=1
            
            if counter:
                result += ch

            if ch == "(":
                counter +=1


        return result
```

## My Answer Explanation

Hello there! I'm so glad you stopped by. Let me walk you through this lovely algorithm, the way I would share a cozy story over tea. ☕️🐱

---

### 🌿 The Gentle Story

Imagine you’ve been given a **valid parentheses string**—a well‑formed nest of parentheses, like `"(()())"` or `"(())()"`.  
Your task is to **remove the outermost parentheses of every primitive component** in its decomposition.

Let’s break it down gently:

1. **Primitive decomposition** means we split the string into “primitive” pieces—each piece is a valid parentheses string that cannot be split further into two non‑empty valid strings.  
   For example, `"(()())"` is primitive, while `"()()"` decomposes into `"("` + `")"` and `"("` + `")"` (i.e., two primitives).

2. For each primitive, we strip away its **outermost** `(` at the start and `)` at the end, keeping only the “inner core.”

3. We concatenate all those inner cores together, and that’s our answer.

---

### 🐾 A Cozy Analogy: Baking Cookies

Think of the string as a batch of cookie dough, and the parentheses as the **wrapper** around each cookie.

- Each **primitive** is like a single cookie wrapped in a thin layer of foil.
- The **outermost** `(` and `)` are the top and bottom of that foil.
- We want to **remove the foil** from every cookie, but keep the **cookie itself** (the inner part).

So if we have a string like `"(()())"`:
- It’s one primitive cookie wrapped in foil.
- After removing the outermost `(` and `)`, we’re left with `"()()"`—the cookie dough, no foil.

If we have `"(())()"`:
- It decomposes into two primitives: `"(())"` and `"()"`.
- Removing the outermost foil from each gives us `"()` and `""` (empty).
- Concatenated, the result is `"()"`—just the dough from both cookies, no foil.

---

### 🧭 How the Code Walks Along

Now let’s look at the accepted solution, step by gentle step:

```python
counter = 0          # how many '(' we’ve seen that aren’t closed yet
result = ""          # the inner cores we’re collecting

for ch in s:         # walk through each character, like strolling down a path
    if ch == ')':
        counter -= 1            # closing a parenthesis, one layer down
    
    if counter:                 # if we’re inside something (counter > 0)
        result += ch            # keep this character—it’s part of the inner core
    
    if ch == "(":
        counter += 1            # opening a new parenthesis, one layer up

return result                  # hand over the foil‑free dough
```

**What happens inside the loop:**

- `counter` tracks our “depth” inside the parentheses nesting.
- When we see `(`, we go one layer deeper.
- When we see `)`, we go one layer shallower.
- **Only when `counter > 0`** (meaning we’re not at the very outermost level) do we append the character to `result`.  
  This effectively skips the first `(` and the last `)` of each primitive, keeping everything inside.

It’s like walking through a nest of boxes: we ignore the outermost box and keep everything nested inside.

---

### ✨ The Happy Ending

After the loop finishes, `result` contains the string with **all outermost parentheses removed** from every primitive.  
The algorithm is **linear**—it looks at each character exactly once, like reading a picture book from start to finish.

---

### 📊 Clean Complexity Recap

- **Time Complexity:** `O(n)` — one pass through the string of length `n`.
- **Space Complexity:** `O(n)` — the `result` string we build (output size).

---

Thank you for walking through this with me. I hope it felt as warm and comforting as a story shared with a friend. If you ever want to explore another algorithm, I’d love to walk beside you again. Until then, take care. 🐱❤️
