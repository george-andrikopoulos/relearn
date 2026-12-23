package hosts

import (
	"fmt"
	"net"
)

type conf struct{ Host, Name string }

func f(host, port string, c conf, ip net.IP) {
	_ = host + ":" + port          // want "too many colons"
	_ = "http://" + c.Host + ":80" // want "too many colons"
	_ = ip.String() + ":" + port
	_ = fmt.Sprintf("%s:%s", host, port)       // want "too many colons"
	_ = fmt.Sprintf("%d %s:%d", 1, c.Host, 80) // want "too many colons"
	_ = fmt.Sprintf("%s:%s", c.Name, port)
	_ = c.Name + ":" + port
	_ = host + ": not found"
	_ = net.JoinHostPort(host, port)
}
