app.get('/', (req, res) => { const me = req.cookies.id; res.setHeader('Cache-Control', 'public, max-age=60'); res.send(me); });
