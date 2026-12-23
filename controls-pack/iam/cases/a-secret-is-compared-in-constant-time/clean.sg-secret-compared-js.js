if (!timingSafeEqual(a, b)) refuse();
if (apiKey === undefined) refuse();
if (typeof token === 'string') go();
