# Remove Duplicates from Sorted List

**Difficulty:** Easy | **Topic:** Linked List | **Language:** python3

## Question

Given the `head` of a sorted linked list, delete all duplicates such that each element appears only once. Return the linked list sorted as well.

## Constraints

- The number of nodes in the list is in the range `[0, 300]`.

- `-100 <= Node.val <= 100`

- The list is guaranteed to be sorted in ascending order.

## Examples

Example 1:

Input: head = [1,1,2]
Output: [1,2]

Example 2:

Input: head = [1,1,2,3,3]
Output: [1,2,3]

## My Answer

```python3
# Definition for singly-linked list.
# class ListNode:
#     def __init__(self, val=0, next=None):
#         self.val = val
#         self.next = next
class Solution:
    def deleteDuplicates(self, head: Optional[ListNode]) -> Optional[ListNode]:
        result = head

        while head and head.next:
            if head.val == head.next.val:
                head.next = head.next.next
            else:
                head = head.next
        
        return result
```

## My Answer Explanation

Hey there, my friend. 🐱

Let’s settle in with a warm cup of something sweet, and talk about how we can gently tidy up a sorted list—removing those sneaky duplicates so every number has its moment to shine, all by itself.

Imagine you’re walking home along a path of smooth, white stones. Each stone has a number written on it, and the numbers are already in nice, quiet order—smallest to largest. But sometimes, the same number appears twice in a row, like two identical pebbles side by side. We want to keep just one of each, so the path is clean and peaceful.

That’s exactly what we’re doing with this linked list.

We start at the very beginning, at the first stone—we call this `result`. We’ll hold onto it tightly, because it’s our guide, our starting point, and we’ll return to it at the end.

Now, we walk forward, stone by stone. At each step, we compare the current stone with the very next one.

* If the numbers are the same—oh, look! Two identical friends—we gently step over the duplicate, linking the current stone directly to the one after the duplicate. We don’t need two, so we make space for just the one.
* If the numbers are different, we simply move our attention to the next stone, and continue our walk.

We keep doing this, step by gentle step, until we’ve reached the end of the path. And when we’re done, we return `result`—the head of our clean, duplicate-free list, still sorted and full of character.

Every number now appears exactly once, in its rightful place, and the list is as tidy and peaceful as a quiet morning walk.

```python
# Definition for singly-linked list.
# class ListNode:
#     def __init__(self, val=0, next=None):
#         self.val = val
#         self.next = next
class Solution:
    def deleteDuplicates(self, head: Optional[ListNode]) -> Optional[ListNode]:
        result = head

        while head and head.next:
            if head.val == head.next.val:
                head.next = head.next.next
            else:
                head = head.next
        
        return result
```

**Time complexity:** O(n) — we visit each stone (node) just once, like a single peaceful stroll down the path.  
**Space complexity:** O(1) — we only keep a small, cozy handful of references, no extra boxes needed.

Sending you a soft purr and a warm hug. 🐱❤️
