# Add Binary

**Difficulty:** Medium | **Topic:** Math | **Language:** python3

## Question

Given two binary strings `a` and `b`, return their sum as a binary string.

## Constraints

- `1 <= a.length, b.length <= 10^4`

- `a` and `b` consist only of `'0'` or `'1'` characters.

- Each string does not contain leading zeros except for the zero itself.

## Examples

Example 1:

Input: a = "11", b = "1"
Output: "100"

Example 2:

Input: a = "1010", b = "1011"
Output: "10101"

## My Answer

```python3
class Solution:
    def addBinary(self, a: str, b: str) -> str:
        a = list(a)
        b = list(b)

        carry = 0
        res = ''

        while a and b:
            total = int(a.pop()) + int(b.pop()) + carry
            carry = total // 2
            total = total % 2
            res = str(total) + res

        while a:
            total = int(a.pop()) + carry
            carry = total // 2
            total = total % 2
            res = str(total) + res

        while b:
            total = int(b.pop()) + carry
            carry = total // 2
            total = total % 2
            res = str(total) + res

        if carry:
            res = str(carry) + res

        return res
```

## My Answer Explanation

Hey there, friend. 🐱

Let’s settle in with two cozy binary strings, `a` and `b`, and imagine we’re adding them together just like we would with ordinary numbers—only this time, we’re working in base two. No need to rush. We’ll take it slow, step by step, like folding laundry or walking home as the sun sets.

First, we turn our strings into lists so we can peel off the last digit, one by one, from the rightmost side—just like pulling the last cookie from a jar. We start with a `carry` of 0, a quiet little helper that holds onto any overflow, and an empty `res` string where our answer will grow.

Now the main loop begins. While both lists still have digits, we pop the last character from each, convert it to an integer, and add them together with our carry. Think of it like adding two piles of pebbles and a spare one sitting in your hand. If the total is 2 or 3, we keep the remainder (0 or 1) for this spot and carry the 1 forward—just like when you’ve gathered two pairs of socks and one lonely one moves to the next drawer. We prepend that remainder to our result string, building the answer from the bottom up.

When one string runs out first, we don’t stop—we just keep going with the longer one, still adding any carry along the way. It’s like finishing a partially written letter: we keep going until every last digit has been accounted for.

And if, after all that, there’s still a carry left sitting in our hand? We simply place it at the very front of our result. It’s the final “oops, we had an extra one!” moment, and it gets a warm welcome at the front of our binary sum.

Finally, we return the string we’ve carefully constructed—a clean, correct binary addition, no matter how long the original strings were.

And there you have it, friend. 🐱❤️

```python
# Time complexity: O(max(len(a), len(b)))
# Space complexity: O(max(len(a), len(b)))
```
