# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-signal-without-its-lock-' . 2>/dev/null
# says: error[a-signal-without-its-lock-go]
cat > x.go <<'EOF'
package p

func (g *gate) wait(ctx context.Context) {
	defer context.AfterFunc(ctx, func() { g.cond.Broadcast() })()
	g.mu.Lock()
	defer g.mu.Unlock()
	for !g.open && ctx.Err() == nil {
		g.cond.Wait()
	}
}
EOF
commit x
