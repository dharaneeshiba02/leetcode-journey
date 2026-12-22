class Solution:
    def maxDepthAfterSplit(self, seq: str) -> list[int]:
        elements = len(seq)
        result = [0] * elements

        for pos in range(len(seq)):
            if seq[pos] == '(':
                result[pos] = (pos % 2) ^ 1
            else:
                result[pos] = pos % 2
        return result

