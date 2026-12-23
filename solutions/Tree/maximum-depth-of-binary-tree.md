# Maximum Depth of Binary Tree

**Difficulty:** Easy | **Topic:** Tree | **Language:** python3

## Question

Given the `root` of a binary tree, return its maximum depth.

A binary tree's maximum depth is the number of nodes along the longest path from the root node down to the farthest leaf node.

## Constraints

- The number of nodes in the tree is in the range `[0, 10^4]`.

- `-100 <= Node.val <= 100`

## Examples

Example 1:

Input: root = [3,9,20,null,null,15,7]
Output: 3

Example 2:

Input: root = [1,null,2]
Output: 2

## My Answer

```python3
# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right
class Solution:
    def maxDepth(self, root: Optional[TreeNode]) -> int:

        if root is None:
            return 0

        left = self.maxDepth(root.left)
        right = self.maxDepth(root.right)
        
        return 1+max(left,right)
```

## My Answer Explanation

🐱 Hey there! Let’s snuggle up with this tree problem, okay? 🌲

Imagine you’re standing at the very top of a cozy oak tree, looking down at the branches. The **maximum depth** is just how many levels you have to go down before you reach a leaf—a branch that stops, with no more twigs ahead.

🌿 **Step 1: The Empty Spot**  
If the tree is empty (no root at all), the depth is 0. Simple! There’s just nothing to count.

🌿 **Step 2: Take One Step Down**  
From the root, we peek at the left child and the right child. We ask each of them: “How deep is your side?” And they happily answer by doing the exact same thing—checking their own children, and so on.

🌿 **Step 3: Pick the Longer Path**  
After both sides tell us their depths, we take the bigger number—because we want the longest journey from root to leaf. Then we add 1 for the root itself, and voilà! That’s the tree’s maximum depth.

✨ And there you have it—a gentle walk down the tree, counting each level with love. The code does the same, over and over, until it reaches the very tips of the branches.

🐱 Time complexity: **O(n)**—we visit every node once.  
🐱 Space complexity: **O(h)**—the call stack grows as deep as the tree does.

Sending big warm hugs and 🐱❤️ your way!
