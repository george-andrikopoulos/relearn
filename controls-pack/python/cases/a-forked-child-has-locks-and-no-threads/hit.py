import multiprocessing  # HIT ruff:TID251
import os
from concurrent.futures import ProcessPoolExecutor  # HIT ruff:TID251


def work() -> None:
    print(os.getpid())


multiprocessing.Process(target=work).start()  # HIT typed:start-method-not-named
multiprocessing.set_start_method("fork")  # HIT typed:start-method-not-named
multiprocessing.get_context("fork").Process(target=work).start()  # HIT typed:start-method-not-named
multiprocessing.Pool(2)  # HIT typed:start-method-not-named
with ProcessPoolExecutor(2) as pool:  # HIT typed:start-method-not-named
    print(pool)
