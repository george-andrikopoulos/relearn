class A {
  boolean check(byte[] expectedHash, byte[] h) { return MessageDigest.isEqual(expectedHash, h); }
  boolean kind(Credential c) { return PASSWORD.equals(c.getType()); }
}
