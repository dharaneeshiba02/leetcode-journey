class Solution:
    def reverseDegree(self, s: str) -> int:
        result = 0

        for index in range(len(s)):

            result += ( ((ord('z') - ord(s[index])+ 1 )  ) * (index + 1 )  )

        return result


        