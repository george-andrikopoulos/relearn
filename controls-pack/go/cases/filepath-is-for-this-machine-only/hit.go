package cases

import (
	"archive/tar"
	"io/fs"
	"net/url"
	"path/filepath"
)

func HitFS(f fs.FS, name string) (fs.File, error) {
	return f.Open(filepath.Join("static", name)) // hit: remotepath
}

func HitHeader(name string) *tar.Header {
	return &tar.Header{Name: filepath.Join("etc", name)} // hit: remotepath
}

func HitURL(name string) url.URL {
	p := filepath.Join("v1", name)
	return url.URL{Path: p} // hit: remotepath
}
