# Pow(x, n)

**Difficulty:** Medium | **Topic:** Math | **Language:** python3

## Question

Implement pow(x, n), which calculates `x` raised to the power `n` (i.e., `x^n`).

## Constraints

- `-100.0 < x < 100.0`

- `-2^31 <= n <= 2^31-1`

- `n` is an integer.

- Either `x` is not zero or `n > 0`.

- `-10^4 <= x^n <= 10^4`

## Examples

Example 1:

Input: x = 2.00000, n = 10
Output: 1024.00000

Example 2:

Input: x = 2.10000, n = 3
Output: 9.26100

Example 3:

Input: x = 2.00000, n = -2
Output: 0.25000
Explanation: 2^-2 = 1/2^2 = 1/4 = 0.25

## My Answer

```python3
class Solution:
    def myPow(self, x: float, n: int) -> float:

        def calc_power(x, n):
            if x == 0:
                return 0
            if n == 0:
                return 1
            
            result = calc_power(x, n // 2)
            result = result * result

            if n % 2 == 1:
                return result * x
            
            return result

        ans = calc_power(x, abs(n))

        if n >= 0:
            return ans
        
        return 1 / ans
```

## My Answer Explanation

Imagine a cozy kitchen, the kind where the kettle's just begun to sing and the air smells faintly of vanilla. You have a little jar of cookies—let's call the number of cookies `x`—and you want to know how many you'd have if you multiplied them by themselves `n` times. That's our `x^n`.

But `n` might be a big, big number, and doing it one cookie at a time would take forever. So, we use a clever trick, like folding a piece of paper in half, then in half again, until we've got just a few folds left.

Here's how it works, step by step, like sharing treats:

1.  **The Empty Plate:** If `n` is 0, it means we're not multiplying anything. No matter how many cookies we started with, the result is always 1—the "empty plate" rule. And if `x` is 0, well, 0 times anything is just 0.

2.  **The Folding Step:** We take `n` and we halve it. `n // 2`. We ask our recursive friend to figure out `x` raised to that half-size. This is the magic fold. We get a result, and then we square it. `result * result`. Suddenly, we've doubled our effort without really trying!

3.  **The Odd Cookie:** If `n` was odd, there's one lonely cookie left over after we've folded everything in half. We just give that one an extra hug and multiply by `x` one last time.

4.  **The Negative Journey:** If `n` started off negative, we've been working with the absolute value, the positive version. But the math says that `x` to a negative power is the same as `1` divided by `x` to the positive power. So, at the very end, we take our happy result and flip it over, `1 / ans`, to get our answer.

And there you have it! We've calculated the power efficiently, like folding a letter into an envelope, and we've handled both the positive and negative journeys with a gentle smile.

🐱 Time complexity: O(log n).  
🐱 Space complexity: O(log n) (due to the recursion stack).
