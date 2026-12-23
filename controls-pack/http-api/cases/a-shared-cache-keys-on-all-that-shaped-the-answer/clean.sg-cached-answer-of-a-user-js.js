app.get('/', (req, res) => { const me = req.cookies.id; res.setHeader('Cache-Control', 'private'); res.send(me); });
app.get('/logo', (req, res) => { res.setHeader('Cache-Control', 'public, max-age=60'); });
