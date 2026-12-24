# not: one-process-of-many
import subprocess
def start(command):
    return subprocess.Popen(command, shell=True, stdout=subprocess.PIPE, start_new_session=True)
