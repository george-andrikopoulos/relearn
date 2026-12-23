def unpack(path, target):
    with zipfile.ZipFile(path) as z:
        z.extractall(target)
