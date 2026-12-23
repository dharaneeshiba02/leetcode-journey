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

Hello there! 🐱 I'm so glad you stopped by. Let me walk you through this lovely problem, the way I might explain it over a warm cup of tea.

Imagine you're holding a string of parentheses—some opening `(`, some closing `)`. Your heart wants them to be "valid," which is just a gentle way of saying every opening parenthesis has a matching closing partner, and they nest nicely like a cozy pair of socks.

Let's think of walking down a path. Every `(` is like stepping forward, and every `)` is stepping back. We want to end up exactly where we started, without any awkward dangling steps.

Here's how we gently keep track:

1. **`adhithi`** counts how many open parentheses we've seen that haven't been closed yet. Imagine it as holding a few unmatched `( ` in your hand.

2. **`dharanee`** counts how many closing `)` we've encountered that had no matching `(` to hold onto. These are the ones that needed a friend added on the left.

As we go through the string:

- When we see `(`, we gently increase our open count.
- When we see `)` and we have an open one waiting, we happily pair them up and let one go.
- When we see `)` but have no open one waiting, we note that we needed to add an opening parenthesis earlier.

At the end, whatever open ones are still holding (`adhithi`) and whatever closing ones needed opening friends (`dharanee`)—we just add them together. That's the minimum number of moves to make everything valid and happy.

```python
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

And there you have it! A simple, gentle walk through the string, counting the steps we need to add so everyone has a partner. The beauty is in how just a little tracking tells us exactly what we need.

**Time complexity: O(n)** — we walk through the string once, like a peaceful stroll.

**Space complexity: O(1)** — we only keep a couple of gentle counters in our hands, no matter how long the string is.

Wishing you beautiful, balanced parentheses ahead! 🐱❤️
