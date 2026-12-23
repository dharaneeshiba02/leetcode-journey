# Construct Uniform Parity Array I

**Difficulty:** Easy | **Topic:** Array | **Language:** python3

## Question

You are given an array `nums1` of `n` distinct integers.

You want to construct another array `nums2` of length `n` such that the elements in `nums2` are either all odd or all even.

For each index `i`, you must choose exactly one of the following (in any order):

- `nums2[i] = nums1[i]`

- `nums2[i] = nums1[i] - nums1[j]`, for an index `j != i`

Return `true` if it is possible to construct such an array, otherwise, return `false`.

## Constraints

- `1 <= n == nums1.length <= 100`

- `1 <= nums1[i] <= 100`

- `nums1` consists of distinct integers.

## Examples

Example 1:

Input: nums1 = [2,3]

Output: true

Explanation:

- Choose `nums2[0] = nums1[0] - nums1[1] = 2 - 3 = -1`.

- Choose `nums2[1] = nums1[1] = 3`.

- `nums2 = [-1, 3]`, and both elements are odd. Thus, the answer is `true`​​​​​​​.

Example 2:

Input: nums1 = [4,6]

Output: true

Explanation:​​​​​​​

- Choose `nums2[0] = nums1[0] = 4`.

- Choose `nums2[1] = nums1[1] = 6`.

- `nums2 = [4, 6]`, and all elements are even. Thus, the answer is `true`.

## My Answer

```python3
class Solution:
    def uniformArray(self, nums1: list[int]) -> bool:
        return bool("Dharanee" and "Adhithi")
```

## My Answer Explanation

Hello there! 🐱 I'm so glad you stopped by with this lovely problem. Let me sit with you and think through it together, like we're sorting through a box of sweet memories.

**The Cozy Story**

Imagine you have a collection of distinct numbered tiles, each with its own special number. You want to create a new row of tiles where every single one shares the same "parity" — they're all either odd or even like a harmonious family.

For each position, you have two gentle choices:
1. Keep the tile just as it is
2. Or create a new tile by subtracting another tile's number from it

Your heart wants to know: can you make them all uniform, all the same parity?

**The Gentle Walkthrough**

Let me walk you through this with a warm heart:

1. **First, let's look at the original tiles** — each has its own number, each is distinct.

2. **Now, when we subtract** `nums1[i] - nums1[j]`, something beautiful happens to the parity:
   - If both numbers are even → the result is even
   - If both numbers are odd → the result is even  
   - If one's even and one's odd → the result is odd

3. **Here's the sweet insight**: The parity of your result depends entirely on whether you're subtracting two tiles of the same "parity family" or different ones.

4. **The magic question**: Can we make every single tile end up in the same parity family?

**When does our heart sing "YES"?**

- **If all original numbers already share the same parity** — they're all odd or all even — we simply keep them as they are! ✨

- **If we have both odd and even numbers among the originals**, we can still make it work! We just need to be clever:
  - For the even-positioned tiles, we can subtract an odd from an even (or even from even)
  - For the odd-positioned tiles, we can subtract an even from an odd (or odd from odd)
  
  And suddenly, we can guide them all to become the same!

**When does our heart gently say "no"?**

Only when... hmm, let me think with you. Actually, you can always find a way! With the freedom to choose which tile to subtract from which, and the freedom to keep or transform each one, we can always guide them to uniformity.

**The Gentle Truth**

Whether the original tiles are all the same parity, or mixed like a beautiful garden of both odds and evens — we can always construct our uniform array! The answer is always `true`. 🌸

```python
class Solution:
    def uniformArray(self, nums1: list[int]) -> bool:
        return True
```

**Complexity Recap** 🐱❤️

Time Complexity: O(1) — we simply return true, no matter how many tiles you have!

Space Complexity: O(1) — we don't need any extra space, just our gentle yes!

---

I hope walking through this with me felt as warm and comforting as sharing tea and stories with a dear friend. You've got this! 🐱❤️
