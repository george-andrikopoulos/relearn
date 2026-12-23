package cases

import (
	"fmt"
	"net"
)

func HitJoin(host, port string) string { return host + ":" + port } // hit: hostjoin

func HitDial(host string, port int) (net.Conn, error) {
	return net.Dial("tcp", fmt.Sprintf("%s:%d", host, port)) // hit: govet/hostport hostjoin
}

func HitURL(name string, port int) string { return fmt.Sprintf("http://%s:%d/x", name, port) } // hit: nosprintfhostport
