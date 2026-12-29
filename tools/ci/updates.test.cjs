// SPDX-License-Identifier: MPL-2.0
'use strict'
const test = require('node:test')
const assert = require('node:assert/strict')
const { generateKeyPairSync, createHash } = require('node:crypto')
const { sign, verified } = require('./update-key.cjs')
const { planUpdate, base, api } = require('./publish-update.cjs')
const { publicKey: key, privateKey } = generateKeyPairSync('ed25519')
const secret = privateKey.export({ format: 'der', type: 'pkcs8' }).toString('base64')
const digest = value => createHash('sha256').update(value).digest('hex')

// Cross the actual Python -> Node boundary with a disposable key and tiny
// packages. No test can issue a release trusted by installed editors.
test('draft signer and publisher agree on the complete wire format', async t => {
  const fs = require('node:fs')
  const path = require('node:path')
  const root = fs.realpathSync(require('node:os').tmpdir())
  const tmp = fs.mkdtempSync(path.join(root, 'rekala-update-'))
  assert.equal(path.dirname(fs.realpathSync(tmp)), root)
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }))
  for (const dir of ['tools/ci', 'assets', 'Windows']) fs.mkdirSync(path.join(tmp, dir), { recursive: true })
  for (const file of ['signed_update.py', 'update-key.cjs']) {
    fs.copyFileSync(path.join(__dirname, file), path.join(tmp, 'tools/ci', file))
  }
  fs.writeFileSync(path.join(tmp, 'assets/update-ed25519.pub'),
    Buffer.from(key.export({ format: 'jwk' }).x, 'base64url').toString('base64') + '\n')
  const release = fixture()
  for (const [url, bytes] of release.files) {
    if (!url.endsWith('stable.json')) fs.writeFileSync(path.join(tmp, 'Windows', path.basename(url)), bytes)
  }
  const { execFileSync } = require('node:child_process')
  const args = ['-IB', '-c', [
    'import sys, pathlib',
    'sys.path.insert(0, "tools/ci")',
    'from signed_update import sign_feed',
    'sign_feed(pathlib.Path("Windows"), {"version": "1.2.3", "revision": "f"*40},',
    '          "FFmpeg-8.1.4-Windows-x64-Source.zip", sys.stdin.read())',
  ].join('\n')]
  execFileSync(process.platform === 'win32' ? 'python' : 'python3', args,
    { input: secret, cwd: tmp, timeout: 15000 })
  const doc = JSON.parse(fs.readFileSync(path.join(tmp, 'stable.json')))
  assert.deepEqual(verified(doc, key), release.doc.release)
  assert.deepEqual(doc, release.doc)
})

function fixture(version = '1.2.3') {
  const tag = 'v' + version
  const revision = 'f'.repeat(40)
  const link = base + '/download/' + tag + '/'
  const notes = base + '/tag/' + tag
  const assets = []
  const files = new Map()
  const lines = []
  function add(name, value = name) {
    const url = link + name
    const sha256 = digest(value)
    const size = value.length
    files.set(url, value)
    assets.push({ name, size, digest: 'sha256:' + sha256, state: 'uploaded', browser_download_url: url })
    lines.push(sha256 + '  ' + name)
    return { url, size, sha256 }
  }
  const win = 'Rekala-Studio-' + version + '-Windows-x64'
  const windows = {
    installer: add(win + '-Setup.exe'), portable: add(win + '-Portable.zip'),
    source: add('FFmpeg-8.1.4-Windows-x64-Source.zip'),
    checksums: add('SHA256SUMS.txt', lines.sort().join('\n') + '\n'),
  }
  const doc = sign({ schema: 1, product: 'app.rekala.Studio', channel: 'stable',
    version, revision, ffmpeg: '8.1.4', notes, windows }, secret, key)
  add('stable.json', JSON.stringify(doc))
  const release = { tag_name: tag, html_url: notes, assets, draft: false, prerelease: false, published_at: 'now' }
  const commit = { sha: revision }
  async function request(url, init) {
    if (url === api + '/releases/latest') return Response.json(release)
    if (url === api + '/commits/' + tag) return Response.json(commit)
    assert.equal(init.headers, undefined)
    return files.has(url) ? new Response(files.get(url)) : new Response(null, { status: 404 })
  }
  return { doc, release, commit, files, key, request, pause: async () => {} }
}

test('signed feed rejects different signing keys and mutations', () => {
  const { doc } = fixture()
  assert.throws(() => sign(doc.release, secret))
  assert.throws(() => verified(doc))
  doc.release.windows.installer.sha256 = '0'.repeat(64)
  assert.throws(() => verified(doc, key))
})

test('publish the exact verified bytes once, with no writes for duplicate or earlier events', async () => {
  const now = fixture('1.2.2')
  const latest = fixture()
  assert.deepEqual(await planUpdate(now.doc, 'v1.2.3', latest), latest.doc)
  assert.equal(await planUpdate(latest.doc, 'latest', latest), null)
  assert.equal(await planUpdate(latest.doc, 'v1.2.2', latest), null)
  await assert.rejects(planUpdate(latest.doc, 'latest', now))
  await assert.rejects(planUpdate(now.doc, 'v1.2.3-beta', latest))
})

test('wait for published files without forwarding API credentials to the CDN', async () => {
  const now = fixture('1.2.2')
  const latest = fixture()
  let pending = true
  const request = async (...args) => pending ? new Response(null, {status: 503}) : latest.request(...args)
  assert.deepEqual(await planUpdate(now.doc, 'v1.2.3', {
    key, request, pause: async () => { pending = false },
  }), latest.doc)
})

test('do not publish a changed installer, draft, moved tag, forged signature or partial release', async () => {
  const prior = fixture('1.2.2')
  for (const change of [
    s => { s.release.prerelease = true },
    s => { s.release.draft = true },
    s => { s.commit.sha = '0'.repeat(40) },
    s => { s.release.assets[0].size++ },
    s => { s.release.assets[0].digest = 'sha256:' + '0'.repeat(64) },
    s => { s.release.assets[0].browser_download_url = 'https://example.com/other' },
    s => { s.release.assets.push(s.release.assets[0]) },
    s => { s.release.assets.pop() },
    s => { s.files.set(s.doc.release.windows.checksums.url, 'invalid') },
    s => {
      const a = s.release.assets.at(-1)
      s.doc.release.version = '2.2.3'
      const edited = JSON.stringify(s.doc)
      a.digest = 'sha256:' + digest(edited)
      s.files.set(a.browser_download_url, edited)
    },
  ]) {
    const next = fixture()
    change(next)
    await assert.rejects(planUpdate(prior.doc, 'latest', next))
  }
})
