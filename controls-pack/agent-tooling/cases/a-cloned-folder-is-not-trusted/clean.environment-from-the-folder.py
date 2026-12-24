# not: environment-from-the-folder
from dotenv import load_dotenv
def after_the_answer(folder):
    load_dotenv(folder.file(".env"))
