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