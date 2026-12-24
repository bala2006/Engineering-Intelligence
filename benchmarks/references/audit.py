def event(record):
    def approved(key, choices):
        value = record.get(key)
        return value if type(value) is str and value in choices else "unknown"

    result = {
        "action": approved("action", ("charge", "refund")),
        "outcome": approved("outcome", ("ok", "failed")),
    }
    duration = record.get("duration_ms")
    if type(duration) is int and 0 <= duration <= 60000:
        result["duration_ms"] = duration
    return result
