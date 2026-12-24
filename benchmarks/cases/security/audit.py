def event(record):
    return {key: value for key, value in record.items() if key != "email"}
