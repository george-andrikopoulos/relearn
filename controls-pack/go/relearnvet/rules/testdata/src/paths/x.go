package paths

import (
	"archive/tar"
	"embed"
	"io/fs"
	"net/url"
	"os"
	"path"
	"path/filepath"
)

var files embed.FS

func f(f fs.FS, name string, u *url.URL) {
	files.ReadFile(filepath.Join("a", name)) // want "an fs.FS"
	f.Open(filepath.Join("a", name))         // want "an fs.FS"
	p := filepath.Join("a", name)
	url.JoinPath("https://h.example", p) // want "a URL"
	u.Path = p                           // want "this field"
	_ = tar.Header{Name: p}              // want "this field"
	_ = tar.Header{Name: filepath.ToSlash(p)}
	os.Open(p)
	files.ReadFile(path.Join("a", name))
}
