package cases

import (
	"net"
	"net/url"
)

func Join(host, port string) string { return net.JoinHostPort(host, port) }

func URL(host, port string) string {
	return (&url.URL{Scheme: "http", Host: net.JoinHostPort(host, port), Path: "/x"}).String()
}
