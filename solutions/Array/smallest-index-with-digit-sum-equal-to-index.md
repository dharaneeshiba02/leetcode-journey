# Smallest Index With Digit Sum Equal to Index

**Difficulty:** Easy | **Topic:** Array | **Language:** python3

## Question

You are given an integer array `nums`.

Return the smallest index `i` such that the sum of the digits of `nums[i]` is equal to `i`.

If no such index exists, return `-1`.

## Constraints

- `1 <= nums.length <= 100`

- `0 <= nums[i] <= 1000`

## Examples

Example 1:

Input: nums = [1,3,2]

Output: 2

Explanation:

- For `nums[2] = 2`, the sum of digits is 2, which is equal to index `i = 2`. Thus, the output is 2.

Example 2:

Input: nums = [1,10,11]

Output: 1

Explanation:

- For `nums[1] = 10`, the sum of digits is `1 + 0 = 1`, which is equal to index `i = 1`.

- For `nums[2] = 11`, the sum of digits is `1 + 1 = 2`, which is equal to index `i = 2`.

- Since index 1 is the smallest, the output is 1.

Example 3:

Input: nums = [1,2,3]

Output: -1

Explanation:

- Since no index satisfies the condition, the output is -1.

## My Answer

```python3
class Solution:
    def smallestIndex(self, nums: List[int]) -> int:
        
        for index,value in enumerate(nums):
            if self.digitSum(value) == index:
                return index
        return -1

    def digitSum(self, value: int)-> int:

        Sum =  0
        while value:
            Sum += value % 10
            value = value // 10
        return Sum
```

## My Answer Explanation

🐱

Kaoruko's gentle corner:  
Imagine a peaceful shelf lined with numbered plates, each holding a delicate pastry. On top of each pastry rests a small pile of chocolate chips. The number of chips isn't written down—it’s counted by summing the digits of the pastry’s secret code. Your task? Find the very first plate where the chip count exactly matches the plate’s number. If such a plate exists, that’s your spot; if not, you gently close the shelf and let the quiet linger.

Walking through the code feels just like this:  
1. We start at plate 0, pastry 0. We peek at the chips, sum them up, and check: does the sum equal 0?  
2. If not, we move to plate 1, pastry 1. Same gentle check: count the chips, see if they match the number 1.  
3. We keep stepping forward, one plate at a time, counting chips and comparing, until we either find that perfect match—or we reach the end of the shelf without one, in which case we return -1, knowing every pastry was still cherished.

The digit‑sum helper works like carefully unpacking a box: we keep peeling off the last digit (value % 10), adding it to our pile, and then shrinking the box (value // 10) until nothing is left. The total pile is the sum we compare.

And there it is—the smallest index where the digits and the spot line up perfectly, or -1 if the shelf remains unmatched. A small, sweet victory in a quiet routine.

❤️  
Time Complexity: O(N * log(max(nums)))  
Space Complexity: O(1)
