from functools import cache, lru_cache


class Report:
    @lru_cache(maxsize=8)
    def total(self, x: int) -> int:  # HIT typed:cached-method
        return x

    @classmethod
    @cache
    def name(cls) -> str:  # HIT typed:cached-method
        return cls.__name__


@cache
def parse(text: str) -> str:  # HIT typed:endless-cache
    return text


@lru_cache(maxsize=None)
def again(n: int) -> int:  # HIT typed:endless-cache
    return n


@lru_cache(maxsize=8)
def total(report: Report) -> int:  # HIT typed:cache-holds-argument
    return report.total(1)


@lru_cache(maxsize=128)
def long_key(text: str) -> int:  # MISSED 128 keys of any length
    return len(text)
