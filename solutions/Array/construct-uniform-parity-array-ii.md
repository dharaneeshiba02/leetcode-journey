# Construct Uniform Parity Array II

**Difficulty:** Medium | **Topic:** Array | **Language:** python3

## Question

You are given an array `nums1` of `n` distinct integers.

You want to construct another array `nums2` of length `n` such that the elements in `nums2` are either all odd or all even.

For each index `i`, you must choose exactly one of the following (in any order):

- `nums2[i] = nums1[i]`​​​​​​​

- `nums2[i] = nums1[i] - nums1[j]`, for an index `j != i`, such that `nums1[i] - nums1[j] >= 1`

Return `true` if it is possible to construct such an array, otherwise return `false`.

## Constraints

- `1 <= n == nums1.length <= 10^5`

- `1 <= nums1[i] <= 10^9`

- `nums1` consists of distinct integers.

## Examples

Example 1:

Input: nums1 = [1,4,7]

Output: true

Explanation:​​​​​​​​​​​​​​

- Set `nums2[0] = nums1[0] = 1`.

- Set `nums2[1] = nums1[1] - nums1[0] = 4 - 1 = 3`.

- Set `nums2[2] = nums1[2] = 7`.

- `nums2 = [1, 3, 7]`, and all elements are odd. Thus, the answer is `true`.

Example 2:

Input: nums1 = [2,3]

Output: false

Explanation:

It is not possible to construct `nums2` such that all elements have the same parity. Thus, the answer is `false`.

Example 3:

Input: nums1 = [4,6]

Output: true

Explanation:

- Set `nums2[0] = nums1[0] = 4`.

- Set `nums2[1] = nums1[1] = 6`.

- `nums2 = [4, 6]`, and all elements are even. Thus, the answer is `true`.

## My Answer

```python3
class Solution:
    def uniformArray(self, nums1: list[int]) -> bool:
        
        min_odd = float("inf")
        min_even = float("inf")
        
        for value in nums1:

            if value % 2:
                min_odd = min(value,min_odd)
            else:
                min_even = min(value,min_even)

        return (min_even > min_odd) or min_even == float("inf") or min_odd == float("inf")
```

## My Answer Explanation

Hello there! 👋 I'm so glad you're here. Let me walk through this problem with you, like we're sitting together with a warm cup of tea, sorting through some lovely keepsakes.

**The Cozy Story**

Imagine you have a collection of distinct numbered tiles, each with its own special number. You want to create a new row of tiles where every single one shares the same "parity" — they're all either odd or all even. 

For each tile position, you have two gentle choices:
1. Keep the tile just as it is
2. Or create a new tile by subtracting another tile's number, as long as the result is positive

Your heart's desire: can you make them all have the same parity?

**The Gentle Solution**

Let me share the wise solution with you:

```python
class Solution:
    def uniformArray(self, nums1: list[int]) -> bool:
        
        min_odd = float("inf")
        min_even = float("inf")
        
        for value in nums1:

            if value % 2:
                min_odd = min(value,min_odd)
            else:
                min_even = min(value,min_even)

        return (min_even > min_odd) or min_even == float("inf") or min_odd == float("inf")
```

**What This Does, in Our Story:**

The code gently scans through your tiles, finding the smallest odd-numbered tile and the smallest even-numbered tile. It's like noting which is the tiniest morning cookie and which is the tiniest afternoon cookie.

Then it asks a sweet question:
- "Is the smallest even tile larger than the smallest odd tile?"
- Or: "Are there only odd tiles, or only even tiles?"

If either of these gentle truths holds, then yes — you can make them all share the same parity! ✨

**Why This Makes Us Smile:**

The beauty lies in this simple insight: if your smallest even tile is bigger than your smallest odd tile, you can always subtract to change parity. It's like having enough small cookies to adjust the bigger ones!

**The Happy Ending 🐱❤️**

```python
# Time complexity: O(n) — we gently visit each tile once
# Space complexity: O(1) — we only keep track of two tiny numbers
```

Isn't that lovely? You've got this! The algorithm gently checks if we can make all tiles share the same parity by looking at their smallest representatives. You're doing wonderfully! 🌸🐱
