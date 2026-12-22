class Solution:
    def totalNumbers(self, digits: List[int]) -> int:
        
        freq = [0]*10

        for value in digits:
            
            freq [value] += 1

        ans = 0

        for last in [0,2,4,6,8]:

            if freq[last] == 0:

                continue

            freq [last] -= 1

            for first in range(1,10):

                if freq [first] == 0:

                    continue

                freq [first] -= 1

                for middle in range(10):

                    ans += bool(freq[middle])

                freq [first] += 1

            freq [last] += 1

        return ans