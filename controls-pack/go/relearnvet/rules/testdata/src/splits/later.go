package splits

import "strings"

// After syncthing 479712cd.
func later(s string) (n int) {
	parts := strings.Split(s, ",") // want "one empty item"
	for _, part := range parts {
		n += len(strings.Split(part, "@"))
	}
	return n
}

func laterSkips(s string) (n int) {
	parts := strings.Split(s, ",")
	for _, part := range parts {
		if part == "" {
			continue
		}
		n++
	}
	return n
}

// After nats-server: these two are right as they stand.
func each(s string, f func(string) string) string {
	parts := strings.Split(s, ",")
	for i, part := range parts {
		parts[i] = f(part)
	}
	return strings.Join(parts, ",")
}

func names(s, want string) bool {
	tokens := strings.Split(s, ",")
	for _, t := range tokens {
		if strings.EqualFold(strings.TrimSpace(t), want) {
			return true
		}
	}
	return false
}
