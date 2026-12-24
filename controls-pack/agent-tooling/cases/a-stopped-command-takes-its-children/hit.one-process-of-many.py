# want: one-process-of-many
import subprocess
def start(command):
    return subprocess.Popen(command, shell=True, stdout=subprocess.PIPE)
