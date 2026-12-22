# Valid Parentheses

**Difficulty:** Easy | **Topic:** String | **Language:** python3

## Question

Given a string `s` containing just the characters `'('`, `')'`, `'{'`, `'}'`, `'['` and `']'`, determine if the input string is valid.

An input string is valid if:

- Open brackets must be closed by the same type of brackets.

- Open brackets must be closed in the correct order.

- Every close bracket has a corresponding open bracket of the same type.

## Constraints

- `1 <= s.length <= 10^4`

- `s` consists of parentheses only `'()[]{}'`.

## Examples

Example 1:

Input: s = "()"

Output: true

Example 2:

Input: s = "()[]{}"

Output: true

Example 3:

Input: s = "(]"

Output: false

Example 4:

Input: s = "([])"

Output: true

Example 5:

Input: s = "([)]"

Output: false

## My Answer

```python3
class Solution:
    def isValid(self, s: str) -> bool:
        stack = []

        pairs = {
            ')': '(',
            '}': '{',
            ']': '['
        }

        for char in s:
            if char in pairs:
                if not stack or stack[-1] != pairs[char]:
                    return False

                stack.pop()
            else:
                stack.append(char)

        return len(stack) == 0
```

## My Answer Explanation

🐱
There’s a gentle quietness in opening an empty box, laying it on the soft table in front of you. Inside, there are tokens—each one a little promise of opening and closing, like the first stitch of a knitted scarf and its final tie. Today, we’re going to help them find their perfect match, one by one, in the calmest way possible
