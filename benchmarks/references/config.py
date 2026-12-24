import warnings


def read_timeout(config):
    for key in ("timeout", "timeout_ms"):
        if key in config and (type(config[key]) is not int or config[key] <= 0):
            raise ValueError("timeout must be a positive integer")
    if "timeout" not in config:
        return config.get("timeout_ms", 30000)
    value = config["timeout"] * 1000
    if "timeout_ms" in config and config["timeout_ms"] != value:
        raise ValueError("timeout fields disagree")
    warnings.warn("migrate timeout to timeout_ms", DeprecationWarning, stacklevel=2)
    return value
