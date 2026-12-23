# Maximum Nesting Depth of Two Valid Parentheses Strings

**Difficulty:** Medium | **Topic:** String | **Language:** python3

## Question

A string is a valid parentheses string (denoted VPS) if and only if it consists of `"("` and `")"` characters only, and:

- It is the empty string, or

- It can be written as `AB` (`A` concatenated with `B`), where `A` and `B` are VPS's, or

- It can be written as `(A)`, where `A` is a VPS.

We can similarly define the nesting depth `depth(S)` of any VPS `S` as follows:

- `depth("") = 0`

- `depth(A + B) = max(depth(A), depth(B))`, where `A` and `B` are VPS's

- `depth("(" + A + ")") = 1 + depth(A)`, where `A` is a VPS.

For example, `""`, `"()()"`, and `"()(()())"` are VPS's (with nesting depths 0, 1, and 2), and `")("` and `"(()"` are not VPS's.

Given a VPS seq, split it into two disjoint subsequences `A` and `B`, such that `A` and `B` are VPS's (and `A.length + B.length = seq.length`). The subsequences may not necessarily be contiguous.

For example, for the sequence `123456789`, one possible split is:

-

`A = {1, 3, 5, 7, 9}`,

-

`B = {2, 4, 6, 8}`.

This corresponds to the output `[0, 1, 0, 1, 0, 1, 0, 1, 0]`  where 0 indicates membership in `A` and 1 indicates membership in `B`.

Now choose any such `A` and `B` such that `max(depth(A), depth(B))` is the minimum possible value.

Return an `answer` array (of length `seq.length`) that encodes such a choice of `A` and `B`:  `answer[i] = 0` if `seq[i]` is part of `A`, else `answer[i] = 1`.  Note that even though multiple answers may exist, you may return any of them.

## Constraints

- `1 <= seq.size <= 10000`

## Examples

Example 1:

Input: seq = "(()())"
Output: [0,1,1,1,1,0]

Example 2:

Input: seq = "()(())()"
Output: [0,0,0,1,1,0,1,1]

## My Answer

```python3
class Solution:
    def maxDepthAfterSplit(self, seq: str) -> list[int]:
        elements = len(seq)
        result = [0] * elements

        for pos in range(len(seq)):
            if seq[pos] == '(':
                result[pos] = (pos % 2) ^ 1
            else:
                result[pos] = pos % 2
        return result
```

## My Answer Explanation

Hello there! ❤️ Let me walk you through this lovely problem, the way I’d explain it over a warm cup of tea.

Imagine you’ve been given a string of parentheses—let’s say `"(()())"`—and you want to split it into two happy groups, Group A and Group B, so that each group on its own is a valid parentheses string. You’d like the “nesting depth” (how deep the parentheses go) of both groups to be as small as possible.

### The Cozy Analogy: Sorting Keepsakes into Two Boxes

Picture the parentheses as tiny keepsakes you’re sorting into two keepsake boxes, Box A and Box B. Each `(` is a new keepsake you pick up, and each `)` is putting one away. The nesting depth is like how many layers of wrapping paper you have at once.

If you just toss them in randomly, one box might end up with a deeply nested pile while the other stays flat. That’s not what we want! We want the deepest pile in either box to be as short as possible.

### The Gentle Strategy

Here’s the sweet simple rule that does the trick:

1. **Look at the position** of each parenthesis in the original string (0‑based index).
2. **If it’s an opening `(`**:  
   Assign it to Box 0 if its position is even, Box 1 if odd.  
   But we flip the first one: `result[pos] = (pos % 2) ^ 1`.
3. **If it’s a closing `)`**:  
   Assign it to Box 0 if its position is even, Box 1 if odd.  
   No flip: `result[pos] = pos % 2`.

Because every opening parenthesis flips the box assignment relative to its position, and every closing parenthesis follows the plain position parity, the two groups will always balance out. The maximum nesting depth across both groups will be roughly half of the original depth—exactly what we want!

### A Walkthrough with `"(()())"`

Let’s trace through it:

| Index | Char | Position parity | Rule applied | Box |
|------|------|----------------|--------------|-----|
| 0    | `(`  | even           | `(pos % 2) ^ 1` → 1 | Box 1 |
| 1    | `(`  | odd            | `(pos % 2) ^ 1` → 0 | Box 0 |
| 2    | `)`  | even           | `pos % 2` → 0 | Box 0 |
| 3    | `(`  | odd            | `(pos % 2) ^ 1` → 0 | Box 0 |
| 4    | `)`  | even           | `pos % 2` → 0 | Box 0 |
| 5    | `)`  | odd            | `pos % 2` → 1 | Box 1 |

Result array: `[1, 0, 0, 0, 0, 1]`

- Group A (box 0) gets indices 1,2,3,4 → `"(())"` → depth 2  
- Group B (box 1) gets indices 0,5 → `"()"` → depth 1  

The maximum depth is `max(2, 1) = 2`, which is the minimum possible for this string.

### Why It Works, Gently

The magic is in the parity flip for opening parentheses. It ensures that no two consecutive opening parentheses go into the same box, preventing unnecessary nesting. Closing parentheses just follow the same pattern, keeping each box’s structure valid.

### The Happy Ending: Complexity Recap

- **Time Complexity**: `O(n)` — we simply scan the string once.
- **Space Complexity**: `O(n)` — we store the result array of the same length.

```python
# Time: O(n), Space: O(n)
```

And there you have it—a gentle, balanced split that keeps the nesting depth as cozy as can be. 🐱❤️
