def filter(name)
  Net::LDAP::Filter.construct("(uid=#{name})")
end
