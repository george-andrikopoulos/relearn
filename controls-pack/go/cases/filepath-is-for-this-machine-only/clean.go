package cases

import (
	"archive/tar"
	"fmt"
	"io/fs"
	"path"

	"example.com/controls/held"
)

func FS(f fs.FS, name string) (fs.File, error) {
	file, err := f.Open(path.Join("static", name))
	if err != nil {
		return nil, fmt.Errorf("open %s: %w", name, err)
	}
	return file, nil
}

func Header(name string) (*tar.Header, error) {
	p, err := held.Guest("etc", name)
	if err != nil {
		return nil, err
	}
	return &tar.Header{Name: p.String()}, nil
}

func mount(p held.GuestPath) string { return "type=bind,dst=" + p.String() }
