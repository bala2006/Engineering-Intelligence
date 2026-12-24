def top_k(rows, k):
    return sorted(rows, key=lambda row: row[1], reverse=True)[:k]
