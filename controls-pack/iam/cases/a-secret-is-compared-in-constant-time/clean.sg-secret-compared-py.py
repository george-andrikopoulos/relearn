ok = hmac.compare_digest(given, settings.WEBHOOK_SECRET)
none = api_key == ''
