package a

import "fmt"

func filter(attr, name string) string { return fmt.Sprintf("(%s=%s)", attr, ldap.EscapeFilter(name)) }
