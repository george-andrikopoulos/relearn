"$PYTHON" "$PACK/blackbox/cloned_folder.py" --proves "git status" -- git -c core.fsmonitor=false status
