import asyncio
import os
import subprocess  # HIT ruff:TID251
from subprocess import Popen as start  # HIT ruff:TID251

subprocess.run(["git", "push"])  # HIT ruff:PLW1510
subprocess.call(["git", "push"])  # MISSED here, found at the import
subprocess.run("ls " + "x", shell=True, check=True)  # HIT ruff:S602
os.system("ls")  # HIT ruff:TID251
os.popen("ls")  # HIT ruff:TID251


async def child() -> None:
    p = await asyncio.create_subprocess_exec("ls")  # HIT ruff:TID251
    await p.wait()
    await asyncio.get_running_loop().subprocess_shell(asyncio.SubprocessProtocol, "ls")  # HIT typed:raw-child


print(start)
