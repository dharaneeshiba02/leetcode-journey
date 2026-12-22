# Unique 3-Digit Even Numbers

**Difficulty:** Easy | **Topic:** Array | **Language:** python3

## Question

You are given an array of digits called `digits`. Your task is to determine the number of distinct three-digit even numbers that can be formed using these digits.

Note: Each copy of a digit can only be used once per number, and there may not be leading zeros.

## Constraints

- `3 <= digits.length <= 10`

- `0 <= digits[i] <= 9`

## Examples

Example 1:

Input: digits = [1,2,3,4]

Output: 12

Explanation: The 12 distinct 3-digit even numbers that can be formed are 124, 132, 134, 142, 214, 234, 312, 314, 324, 342, 412, and 432. Note that 222 cannot be formed because there is only 1 copy of the digit 2.

Example 2:

Input: digits = [0,2,2]

Output: 2

Explanation: The only 3-digit even numbers that can be formed are 202 and 220. Note that the digit 2 can be used twice because it appears twice in the array.

Example 3:

Input: digits = [6,6,6]

Output: 1

Explanation: Only 666 can be formed.

Example 4:

Input: digits = [1,3,5]

Output: 0

Explanation: No even 3-digit numbers can be formed.

## My Answer

```python3
class Solution:
    def totalNumbers(self, digits: List[int]) -> int:
        
        freq = [0]*10

        for value in digits:
            
            freq [value] += 1

        ans = 0

        for last in [0,2,4,6,8]:

            if freq[last] == 0:

                continue

            freq [last] -= 1

            for first in range(1,10):

                if freq [first] == 0:

                    continue

                freq [first] -= 1

                for middle in range(10):

                    ans += bool(freq[middle])

                freq [first] += 1

            freq [last] += 1

        return ans
```

## My Answer Explanation

🐱

Hey there, dear friend. 🌿 Let's curl up with something soft and talk about a charming little puzzle, the way I like to—step by step, with care and a gentle heart.

Imagine you have a cozy little box filled with digit pebbles. Each pebble has a number written on it, from 0 to 9. You want to make tiny three‑digit even numbers—like secret keys for a little treasure box—using the pebbles you have. But there are two soft rules: no pebble can be used twice in the same key, and the very first pebble can’t be 0, or it wouldn’t be a three‑digit number at all.

We’ll discover how many unique even keys we can make, together, like arranging three favorite seashells on a windowsill where the breeze is just right.

**Step 1: Take stock of our pebbles.**  
We start by gently lining up the pebbles in a row, from 0 to 9, and noting how many of each we have. This quiet list is our frequency map—it tells us what’s still available, what’s running low, and what’s all used up. It’s just a friendly inventory, nothing stiff.

**Step 2: The last pebble must be even.**  
For a number to be even, its final pebble must be 0, 2, 4, 6, or 8. So we gently pick one of these as the last digit. If we don’t have that pebble, we simply sigh and move on to the next even one. Once we choose it, we set one copy aside, just for this key.

**Step 3: The first pebble can’t be 0.**  
Now we pick the first pebble. It must come from 1 to 9. We look through our remaining pebbles, choose one, and set it aside too. This ensures our key truly stretches three digits long.

**Step 4: The middle pebble fills the gap.**  
Whatever pebbles are left—yes, even another copy of the first or last, if we had extras—can sit in the middle. We peek at each digit from 0 to 9: if there’s at least one pebble still sitting there, it forms a valid key, and we add 1 to our growing total. Each valid middle pebble gives us a new, distinct key.

**Step 5: Return and try the next even digit.**  
After we’ve explored all the middle possibilities with one even last digit, we gently place the first and last pebbles back into the box. Then we try the next even digit (2, then 4, and so on), repeating the same soft process—picking a first, counting middle options, and returning everything after.

After we’ve gone through all the even options, we’ve counted every distinct three‑digit even number we can make, without breaking any rules. It’s a small, happy total, born from care and a little bit of counting, like stepping back to admire a row of perfectly placed seashells.

🐱

Time and space complexity recap:  
• Time: O(1) — we only ever loop over a fixed set of digits (5 even choices × 9 first choices × 10 middle choices), regardless of how many digits we started with.  
• Space: O(1) — the frequency array always has exactly 10 slots, one for each digit 0 through 9, no matter the input size.
