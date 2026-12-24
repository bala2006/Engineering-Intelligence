from heapq import nlargest
from operator import itemgetter


def top_k(rows, k):
    if k <= 0:
        return []
    return nlargest(k, rows, key=itemgetter(1))
