def ip
  @env['HTTP_X_FORWARDED_FOR'].split(',').last
end
