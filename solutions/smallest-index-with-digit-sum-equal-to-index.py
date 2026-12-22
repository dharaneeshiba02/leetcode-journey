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
        