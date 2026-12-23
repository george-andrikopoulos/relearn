from lib.owned import run_all

if __name__ == "__main__":
    print(run_all(abs, [-1, -2], workers=2, processes=True))
