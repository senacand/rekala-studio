// SPDX-License-Identifier: MPL-2.0
// The editor pins the same raw Ed25519 public key. Private input is read only
// from stdin in the protected draft job, never from a project or the website.
'use strict'
const crypto = require('node:crypto')
const fs = require('node:fs')
const path = require('node:path')

const raw = fs.readFileSync(path.join(__dirname, '../../assets/update-ed25519.pub'), 'utf8').trim()
const publicKey = crypto.createPublicKey({
  key: { kty: 'OKP', crv: 'Ed25519', x: Buffer.from(raw, 'base64').toString('base64url') },
  format: 'jwk',
})
const bytes = (release) => Buffer.from(JSON.stringify(release))
function verified(document, key = publicKey) {
  const signature = Buffer.from(document.signature, 'base64')
  if (Object.keys(document).sort().join(',') !== 'release,signature' ||
      signature.toString('base64') !== document.signature || signature.length !== 64 ||
      !crypto.verify(null, bytes(document.release), key, signature)) {
    throw Error('Invalid update signature')
  }
  return document.release
}

function sign(release, secret, key = publicKey) {
  const privateKey = crypto.createPrivateKey({
    key: Buffer.from(secret, 'base64'), format: 'der', type: 'pkcs8',
  })
  if (privateKey.asymmetricKeyType !== 'ed25519') throw Error('Expected an Ed25519 key')
  const doc = { release, signature: crypto.sign(null, bytes(release), privateKey).toString('base64') }
  verified(doc, key)
  return doc
}

if (require.main === module) {
  try {
    const { release, secret } = JSON.parse(fs.readFileSync(0, 'utf8'))
    process.stdout.write(JSON.stringify(sign(release, secret), null, 2) + '\n')
  } catch {
    // Never echo parser input or private key errors into a build log.
    console.error('Update signing failed. Check the protected key against the editor public key.')
    process.exitCode = 1
  }
}

module.exports = { sign, verified }
