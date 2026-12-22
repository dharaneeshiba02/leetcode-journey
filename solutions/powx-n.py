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