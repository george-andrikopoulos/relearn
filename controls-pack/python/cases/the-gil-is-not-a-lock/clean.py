from lib.guarded import Guarded

hits = Guarded(0)
hits.update(lambda n: n + 1)
print(hits.read(lambda n: n))
