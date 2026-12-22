class Solution:
    def removeOuterParentheses(self, s: str) -> str:

        counter = 0
        result = ""

        for ch in s:
            if ch == ')':
                counter -=1
            
            if counter:
                result += ch

            if ch == "(":
                counter +=1


        return result
