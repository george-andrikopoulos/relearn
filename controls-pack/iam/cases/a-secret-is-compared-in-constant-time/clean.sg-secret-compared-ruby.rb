def valid?(body, given)
  signature = OpenSSL::HMAC.hexdigest('SHA256', key, body)
  ActiveSupport::SecurityUtils.secure_compare(signature, given)
end
