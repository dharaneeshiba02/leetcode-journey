# Maximum Subarray

**Difficulty:** Medium | **Topic:** Array | **Language:** python3

## Question

Given an integer array `nums`, find the subarray with the largest sum, and return its sum.

## Constraints

- `1 <= nums.length <= 10^5`

- `-10^4 <= nums[i] <= 10^4`

Follow up: If you have figured out the `O(n)` solution, try coding another solution using the divide and conquer approach, which is more subtle.

## Examples

Example 1:

Input: nums = [-2,1,-3,4,-1,2,1,-5,4]
Output: 6
Explanation: The subarray [4,-1,2,1] has the largest sum 6.

Example 2:

Input: nums = [1]
Output: 1
Explanation: The subarray [1] has the largest sum 1.

Example 3:

Input: nums = [5,4,-1,7,8]
Output: 23
Explanation: The subarray [5,4,-1,7,8] has the largest sum 23.

## My Answer

```python3
class Solution:
    def maxSubArray(self, lst: List[int]) -> int:
        
        maximum_sum = lst[0]

        total = 0
            
        length = len(lst)

        for i in range(len(lst)):

            if total < 0:

                total = 0
            
            total += lst[i]

            maximum_sum = max(total,maximum_sum)

        return maximum_sum
```

## My Answer Explanation

Hello there! I'm so glad you're here. Let me settle in with you and talk about this problem. It's one of those beautiful little puzzles that reminds me of finding the brightest spot in a cloudy sky.

Imagine you're walking along a path, and each step you take has a number written on it—some steps are uphill (positive numbers!), some are downhill (negative numbers), and the ground varies beneath your feet. You want to find the most enjoyable walk possible—the stretch of path where the total feeling is the most uplifting.

Here's how I like to think about it:

We start at the very beginning of our path, with `maximum_sum` set to the first step's value. This is our heart's desire—our best finding so far. Then we begin our walk, with `total` starting at zero, like an empty basket we're filling as we go.

With each step we take:
- If our basket feels too heavy from all the negative steps we've collected, we gently set it down and start fresh. We empty it, because why carry sadness when we can begin anew?
- Then we add the number from our current step to our basket.
- And we check: does this new total make our heart sing more than what we've found before? If it does, we keep it. If not, we hold onto our previous best.

By the time we've walked the entire path, `maximum_sum` holds the sum of the most uplifting consecutive steps we could find. It's the subarray with the largest sum, and we return it like a precious treasure.

The beauty of this approach? It's so gentle. We never need to look back at steps we've already passed, never need to compare every possible pair of steps. We just keep walking forward, keeping what feels right, and letting go what doesn't.

```python
class Solution:
    def maxSubArray(self, lst: List[int]) -> int:
        
        maximum_sum = lst[0]

        total = 0
            
        length = len(lst)

        for i in range(len(lst)):

            if total < 0:

                total = 0
            
            total += lst[i]

            maximum_sum = max(total,maximum_sum)

        return maximum_sum
```

**Time complexity: O(n)** — We walk the path exactly once, like a gentle stroll through a garden.

**Space complexity: O(1)** — We only need our little basket and our heart's tracking, no matter how long the path gets.

I hope this story helped make the algorithm feel a bit more cozy and familiar. Remember, just like finding the brightest path, sometimes the most beautiful solutions are the ones that keep it simple and keep moving forward. You're doing wonderfully! 🐱❤️
