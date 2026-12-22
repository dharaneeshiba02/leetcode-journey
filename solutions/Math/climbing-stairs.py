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

