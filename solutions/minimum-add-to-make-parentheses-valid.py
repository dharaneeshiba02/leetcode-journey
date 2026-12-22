class Solution:
    def minAddToMakeValid(self, s: str) -> int:
        
        dharanee = adhithi = 0

        for luv in s:
            if luv == "(":
                adhithi += 1

            elif  adhithi :
                adhithi -= 1
            
            else:
                dharanee += 1

        return abs(adhithi + dharanee)