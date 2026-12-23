def filter(name)
  Net::LDAP::Filter.eq("uid", name)
end
