def save(path, text)
  t = Tempfile.new
  t.write(text)
  t.fsync
  t.close
  FileUtils.mv(t.path, path)
end
