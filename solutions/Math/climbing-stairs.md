# Climbing Stairs

**Difficulty:** Easy | **Topic:** Math | **Language:** python3

## Question

You are climbing a staircase. It takes `n` steps to reach the top.

Each time you can either climb `1` or `2` steps. In how many distinct ways can you climb to the top?

## Constraints

- `1 <= n <= 45`

## Examples

Example 1:

Input: n = 2
Output: 2
Explanation: There are two ways to climb to the top.
1. 1 step + 1 step
2. 2 steps

Example 2:

Input: n = 3
Output: 3
Explanation: There are three ways to climb to the top.
1. 1 step + 1 step + 1 step
2. 1 step + 2 steps
3. 2 steps + 1 step

## My Answer

```python3
class Solution:
    def climbStairs(self, n: int) -> int:
        
        previous = 0
        current = 1

        idx = 1
        ways = 0

        while idx <=n:
            ways = current + previous 
            previous = current
            current = ways
            idx += 1
        
        return ways
```

## My Answer Explanation

Hey there! 🐱 Come on in, pull up a chair, and let’s talk about this staircase, okay? I’m Kaoruko, and I’m so glad you’re here.

Imagine you’re standing at the bottom of a little flight of stairs. You want to reach the very top, but each step you take can only be one step… or maybe two steps if you feel like skipping ahead. The question is: *How many different paths can you take to get to the top?*

Let’s walk through it, nice and slow, like we’re sorting through a box of cozy sweaters.

First, let’s think small.

- If there’s just **1 step** (`n = 1`), you take one step up, and you’re there. That’s only **1 way**.
- If there are **2 steps** (`n = 2`), you can either take two single steps, or you can take one big two-step leap. That’s **2 ways**.
- If there are **3 steps** (`n = 3`), let’s see… from the ground, you could go 1-step up, then from there you’re at step 1, and you know there are 2 ways to finish from there. Or you could start with a 2-step leap, landing on step 2, and from there there’s 1 way left. So 2 + 1 = **3 ways**.

Do you see the pattern starting to bloom? 1, 2, 3… it feels like we’re adding the two previous numbers to get the next one, doesn’t it? That’s the heart of it—each new total is the sum of the two totals before it.

Now, let’s look at the code you shared. It’s like a little ritual we do each day:

```python
previous = 0   # This is like the empty space before we start.
current = 1    # This is our first step, our base.
idx = 1        # We start counting at the first step.
ways = 0       # This will hold our answer as we go.

while idx <= n:        # We keep going until we’ve climbed all `n` steps.
    ways = current + previous  # We add the last two totals to get the new total.
    previous = current         # We shift the window: what was "current" becomes "previous".
    current = ways             # And "ways" becomes the new "current".
    idx += 1                   # We move to the next step number.
```

See how we’re just gently shifting our focus forward, one step at a time? We don’t need to remember every single path we’ve ever taken—we just need to remember the last two totals, like holding two warm mugs of tea, and add them together to find the next.

And when the loop finishes, `ways` holds the total number of distinct paths to the top. It’s that simple. It’s the Fibonacci sequence, but framed as a cozy climb.

**Time complexity:** We take one gentle pass through the steps, so it’s **O(n)**.  
**Space complexity:** We only keep track of a couple of variables, so it’s **O(1)**.

There you have it, my friend. A gentle, steady way to climb, one step at a time. 🐱❤️
