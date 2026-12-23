const me = jwt.verify(token, key, { algorithms: ['RS256'] });
