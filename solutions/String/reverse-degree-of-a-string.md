# Reverse Degree of a String

**Difficulty:** Easy | **Topic:** String | **Language:** python3

## Question

Given a string `s`, calculate its reverse degree.

The reverse degree is calculated as follows:

- For each character, multiply its position in the reversed alphabet (`'a'` = 26, `'b'` = 25, ..., `'z'` = 1) with its position in the string (1-indexed).

- Sum these products for all characters in the string.

Return the reverse degree of `s`.

## Constraints

- `1 <= s.length <= 1000`

- `s` contains only lowercase English letters.

## Examples

Example 1:

Input: s = "abc"

Output: 148

Explanation:

Letter
Index in Reversed Alphabet
Index in String
Product

`'a'`
26
1
26

`'b'`
25
2
50

`'c'`
24
3
72

The reversed degree is `26 + 50 + 72 = 148`.

Example 2:

Input: s = "zaza"

Output: 160

Explanation:

Letter
Index in Reversed Alphabet
Index in String
Product

`'z'`
1
1
1

`'a'`
26
2
52

`'z'`
1
3
3

`'a'`
26
4
104

The reverse degree is `1 + 52 + 3 + 104 = 160`.

## My Answer

```python3
class Solution:
    def reverseDegree(self, s: str) -> int:
        result = 0

        for index in range(len(s)):

            result += ( ((ord('z') - ord(s[index])+ 1 )  ) * (index + 1 )  )

        return result
```

## My Answer Explanation

Hey there, wonderful friend. 🐱  

Picture a quiet morning sunlight spilling across a wooden table, and before us lies a delicate string of tiny letter-cookies, fresh from the oven of imagination. Each cookie is stamped with a letter from 'a' to 'z'. We want to find the *reverse degree*—a gentle, sweet score that tells us how much love is woven into the string when we look at it from a tender, backwards glance.

Here’s how we’ll count it, step by step, like placing each cookie on a plate:

1. **The reverse rank**: Imagine 'a' is the most beloved cookie, given a special rank of **26**. 'b' is 25, 'c' is 24, and so on, until 'z', which has the gentle rank of **1**. In code, we find this by taking the distance from 'z': `ord('z') - ord(letter) + 1`.

2. **The position**: Each cookie’s spot on the plate, from left to right, starts at **1**, then **2**, **3**, and so on. That’s simply `index + 1` as we loop through.

3. **The product**: For every cookie, we multiply its reverse rank by its plate position. A beloved 'a' at the very front gets `26 × 1`. A modest 'z' at the second spot gets `1 × 2`. Each product is a tiny moment of affection.

4. **The sum**: We gently add up every single product. The total that remains is the reverse degree—a single number that holds the whole string’s quiet, reversed love.

The code you see does exactly this cozy walk-through. It starts with a score of 0, slips into the string one letter at a time, calculates each letter’s reverse rank and its 1‑indexed spot, multiplies them, and adds the result to the running total. In the end, the variable `result` holds the full, warm reverse degree of the string.

And just like that, with a soft heart and a patient loop, we have our answer—sweet, complete, and ready to share.

Time complexity: O(n) — we journey through the string once.  
Space complexity: O(1) — only a single score grows with us.
