def unpack(path, target):
    with zipfile.ZipFile(path) as z:
        if sum(i.file_size for i in z.infolist()) > MAX_BYTES:
            raise TooLarge
        z.extractall(target)
