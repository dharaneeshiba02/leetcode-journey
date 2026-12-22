class Solution:
    def addBinary(self, a: str, b: str) -> str:
        a = list(a)
        b = list(b)

        carry = 0
        res = ''

        while a and b:
            total = int(a.pop()) + int(b.pop()) + carry
            carry = total // 2
            total = total % 2
            res = str(total) + res

        while a:
            total = int(a.pop()) + carry
            carry = total // 2
            total = total % 2
            res = str(total) + res

        while b:
            total = int(b.pop()) + carry
            carry = total // 2
            total = total % 2
            res = str(total) + res

        if carry:
            res = str(carry) + res

        return res