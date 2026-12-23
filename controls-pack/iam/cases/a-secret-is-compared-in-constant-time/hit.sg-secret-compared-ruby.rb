def valid?(body, given)
  signature = OpenSSL::HMAC.hexdigest('SHA256', key, body)
  signature == given
end
