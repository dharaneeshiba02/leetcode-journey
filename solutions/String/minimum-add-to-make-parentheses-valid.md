# Minimum Add to Make Parentheses Valid

**Difficulty:** Medium | **Topic:** String | **Language:** python3

## Question

A parentheses string is valid if and only if:

- It is the empty string,

- It can be written as `AB` (`A` concatenated with `B`), where `A` and `B` are valid strings, or

- It can be written as `(A)`, where `A` is a valid string.

You are given a parentheses string `s`. In one move, you can insert a parenthesis at any position of the string.

- For example, if `s = "()))"`, you can insert an opening parenthesis to be `"(()))"` or a closing parenthesis to be `"())))"`.

Return the minimum number of moves required to make `s` valid.

## Constraints

- `1 <= s.length <= 1000`

- `s[i]` is either `'('` or `')'`.

## Examples

Example 1:

Input: s = "())"
Output: 1

Example 2:

Input: s = "((("
Output: 3

## My Answer

```python3
class Solution:
    def minAddToMakeValid(self, s: str) -> int:
        
        dharanee = adhithi = 0

        for luv in s:
            if luv == "(":
                adhithi += 1

            elif  adhithi :
                adhithi -= 1
            
            else:
                dharanee += 1

        return abs(adhithi + dharanee)
```

## My Answer Explanation

🐱

Hey there, my dear friend. ❤️  
Imagine a quiet, snow‑kissed path home, and as you walk, you notice little tokens gently scattered along the way. Each `(` is a soft, warm mitten you gently pick up, holding it in your palm. Each `)` is either a happy moment where you clasp the mitten you’re holding
