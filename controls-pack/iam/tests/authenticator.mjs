// A security key in software, to make sign-ins that a browser would never send.
import { createHash, generateKeyPairSync, randomBytes, sign } from 'node:crypto';

const sha = (b) => createHash('sha256').update(b).digest();
export class Authenticator {
  id = randomBytes(16).toString('base64url');
  #keys = generateKeyPairSync('ec', { namedCurve: 'P-256' });
  #count = 0;
  /** SPKI in PEM: hand it to the store of the service under test. */
  get publicKey() { return this.#keys.publicKey.export({ type: 'spki', format: 'pem' }); }
  /** flags: 1 user present, 4 user verified. Each `wrong` replaces one honest value. */
  get({ challenge, origin, rpId, flags = 5, type = 'webauthn.get', signature }) {
    const clientData = Buffer.from(JSON.stringify({ type, challenge, origin, crossOrigin: false }));
    const count = Buffer.alloc(4);
    count.writeUInt32BE(++this.#count);
    const authData = Buffer.concat([sha(rpId), Buffer.from([flags]), count]);
    const sig = signature ?? sign('sha256', Buffer.concat([authData, sha(clientData)]), this.#keys.privateKey);
    return { id: this.id, clientDataJSON: clientData.toString('base64url'), authenticatorData: authData.toString('base64url'), signature: sig.toString('base64url') };
  }
}
