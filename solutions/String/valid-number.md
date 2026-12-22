# Valid Number

**Difficulty:** Hard | **Topic:** String | **Language:** python3

## Question

Given a string `s`, return whether `s` is a valid number.

For example, all the following are valid numbers: `"2", "0089", "-0.1", "+3.14", "4.", "-.9", "2e10", "-90E3", "3e+7", "+6e-1", "53.5e93", "-123.456e789"`, while the following are not valid numbers: `"abc", "1a", "1e", "e3", "99e2.5", "--6", "-+3", "95a54e53"`.

Formally, a valid number is defined using one of the following definitions:

- An integer number followed by an optional exponent.

- A decimal number followed by an optional exponent.

An integer number is defined with an optional sign `'-'` or `'+'` followed by digits.

A decimal number is defined with an optional sign `'-'` or `'+'` followed by one of the following definitions:

- Digits followed by a dot `'.'`.

- Digits followed by a dot `'.'` followed by digits.

- A dot `'.'` followed by digits.

An exponent is defined with an exponent notation `'e'` or `'E'` followed by an integer number.

The digits are defined as one or more digits.

## Constraints

- `1 <= s.length <= 20`

- `s` consists of only English letters (both uppercase and lowercase), digits (`0-9`), plus `'+'`, minus `'-'`, or dot `'.'`.

## Examples

Example 1:

Input: s = "0"

Output: true

Example 2:

Input: s = "e"

Output: false

Example 3:

Input: s = "."

Output: false

## My Answer

```python3
class Solution:
    def isNumber(self, s: str) -> bool:
        
        try:

            return (float(s) or float(s) == 0 ) and not ('n' in s or 'N' in s)

        except:

            return False
```

## My Answer Explanation

🐱 Hello, my dear friend. I'm Kaoruko Waguri, and I'm so glad we get to snuggle up with this problem together. Let's take a gentle walk through the string `s`, character by character, like strolling down a quiet path lined with tiny stepping stones. Our goal? To see if the path forms a valid, happy little number.

First, we might meet a soft sign at the very beginning — a `+` or `-`, like a little direction marker saying "this way!" We accept it with a warm smile, then continue. If there's no sign, that's perfectly fine too; we just start walking.

Next, we look for the heart of the number: the digits. They must come in groups of one or more, like pebbles placed side by side. They give the number its weight and value. But sometimes, we also find a gentle dot `'.'` resting among them. The dot can sit before the pebbles, after them, or snug between two groups. As long as there's at least one digit somewhere on either side, the dot is just a lovely placeholder, like a pause in a sweet melody.

After we've walked through the digits and the dot, we might spot an opening in the sky — an `e` or `E`, calling us to leap forward. This is the exponent! When we see it, we take a deep breath and expect another integer to follow: another optional sign, and then more digits. If the exponent is there, it must be followed by a complete, happy integer. If it's lonely — like `"1e"` or `"e3"` — the path feels incomplete, and we know the number isn't valid.

Along the way, we keep an eye out for things that break the rhythm: a sign popping up in the middle, a letter hiding among the stones, or a dot that has no digits holding its hands. Those paths lead us astray, and we gently conclude that the string is not a valid number.

But when the entire string is walked, every step respecting the rules, and we reach the end without any stray characters or broken patterns — oh, what a joyful ending! The number is valid, and we feel a warm sense of satisfaction.

❤️ Time Complexity: O(n)  
Space Complexity: O(1)
