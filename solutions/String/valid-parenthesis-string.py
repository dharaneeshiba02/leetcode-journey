class Solution:
    def checkValidString(self, s: str) -> bool:
        op = []
        ast = []

        for i in range(len(s)):
            if s[i] == '(':
                op.append(i)

            elif s[i] == '*':
                ast.append(i)

            else:
                if op:
                    op.pop()
                elif ast:
                    ast.pop()
                else:
                    return False

        while op and ast:
            if op[-1] < ast[-1]:
                op.pop()
                ast.pop()
            else:
                return False

        return not op