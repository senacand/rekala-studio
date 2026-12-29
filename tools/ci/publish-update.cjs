// SPDX-License-Identifier: MPL-2.0
// Reads public data. No signing or website write credentials in this job.
'use strict'
const { createHash } = require('node:crypto')
const { setTimeout: delay } = require('node:timers/promises')
const { readFileSync, appendFileSync } = require('node:fs')
const { verified } = require('./update-key.cjs')

const base = 'https://github.com/senacand/rekala-studio/releases'
const api = 'https://api.github.com/repos/senacand/rekala-studio'
const semver = /^(?:0|[1-9]\d{0,7})\.(?:0|[1-9]\d{0,7})\.(?:0|[1-9]\d{0,7})$/
function check(ok, message) {
  if (!ok) throw Error(message)
}

function compare(a, b) {
  check(typeof a === 'string' && typeof b === 'string' && semver.test(a) && semver.test(b), 'Expected stable versions')
  const right = b.split('.').map(Number)
  for (const [i, n] of a.split('.').map(Number).entries()) {
    if (n !== right[i]) return n - right[i]
  }
  return 0
}
function asset(release, name) {
  const found = release.assets.filter(a => a.name === name)
  const a = found[0]
  check(found.length === 1 && a.state === 'uploaded' && Number.isSafeInteger(a.size) &&
    a.size > 0 && a.size <= 2 ** 31 && /^sha256:[a-f0-9]{64}$/.test(a.digest) &&
    a.browser_download_url === base + '/download/' + release.tag_name + '/' + name,
    'Missing or invalid release asset ' + name)
  return { url: a.browser_download_url, size: a.size, sha256: a.digest.slice(7) }
}
function matchAssets(release, signed, revision) {
  const { version, ffmpeg, windows, notes } = signed
  check(signed.schema === 1 && signed.product === 'app.rekala.Studio' && signed.channel === 'stable' &&
    release.tag_name === 'v' + version && semver.test(version) && semver.test(ffmpeg) &&
    revision === signed.revision && /^[a-f0-9]{40}$/.test(revision) &&
    notes === base + '/tag/v' + version && release.html_url === notes,
    'The signed package belongs to a different release or commit')
  const stem = 'Rekala-Studio-' + version + '-Windows-x64'
  const names = {
    installer: stem + '-Setup.exe', portable: stem + '-Portable.zip',
    source: 'FFmpeg-' + ffmpeg + '-Windows-x64-Source.zip', checksums: 'SHA256SUMS.txt',
  }
  check(release.assets.filter(a => /^FFmpeg-.*-Windows-x64-Source\.zip$/.test(a.name)).length === 1,
    'Unexpected FFmpeg source')
  const lines = []
  for (const [key, name] of Object.entries(names)) {
    const expected = asset(release, name)
    check(JSON.stringify(windows[key]) === JSON.stringify(expected), 'Changed release asset ' + name)
    if (key !== 'checksums') lines.push(expected.sha256 + '  ' + name)
  }
  return lines.sort()
}

async function metadata(request, suffix) {
  const headers = { Accept: 'application/vnd.github+json' }
  if (process.env.GH_TOKEN) headers.Authorization = 'Bearer ' + process.env.GH_TOKEN
  const response = await request(api + suffix, { headers, signal: AbortSignal.timeout(20000), redirect: 'error' })
  check(response.ok, 'GitHub metadata HTTP ' + response.status)
  return response.json()
}

async function download(request, file, limit) {
  check(file.size <= limit, 'Unexpected metadata size')
  // Public asset CDN requests deliberately never carry GH_TOKEN.
  const response = await request(file.url, { signal: AbortSignal.timeout(20000) })
  check(response.ok && response.body, 'Download HTTP ' + response.status)
  const parts = []
  let length = 0
  for await (const chunk of response.body) {
    length += chunk.length
    check(length <= file.size, 'Oversized metadata')
    parts.push(chunk)
  }
  const data = Buffer.concat(parts)
  check(length === file.size && createHash('sha256').update(data).digest('hex') === file.sha256,
    'Public metadata digest mismatch')
  return data.toString('utf8')
}

async function planUpdate(current, tag, { request = fetch, pause = delay, key } = {}) {
  const prior = verified(current, key)
  if (tag !== 'latest') {
    check(tag?.startsWith('v'), 'Expected a release tag')
    if (compare(tag.slice(1), prior.version) < 0) return null
  }
  // The release event can precede public access to the assets or tag.
  const waits = [5000, 15000, 30000, 60000]
  for (let attempt = 0; ; attempt++) {
    try {
      const latest = await metadata(request, '/releases/latest')
      check(latest.draft === false && latest.prerelease === false && latest.published_at &&
        latest.tag_name?.startsWith('v') && Array.isArray(latest.assets), 'Expected a stable release')
      const version = latest.tag_name.slice(1)
      const delta = compare(version, prior.version)
      check(delta >= 0 && (tag === 'latest' || compare(version, tag.slice(1)) >= 0), 'Missing latest release')
      const revision = (await metadata(request, '/commits/v' + version)).sha
      // An already pinned version needs no new signature or website commit.
      const doc = delta === 0 ? current
        : JSON.parse(await download(request, asset(latest, 'stable.json'), 16384))
      const signed = verified(doc, key)
      const lines = matchAssets(latest, signed, revision)
      const sums = await download(request, signed.windows.checksums, 4096)
      check(sums.trimEnd().split(/\r?\n/).sort().join('\n') === lines.join('\n'), 'Inconsistent public checksums')
      return delta === 0 ? null : doc
    } catch (error) {
      if (attempt >= waits.length) throw error
      await pause(waits[attempt])
    }
  }
}

if (require.main === module) {
  const current = JSON.parse(readFileSync('web/src/updates/v1/stable.json', 'utf8'))
  planUpdate(current, process.argv[2]).then(doc => {
    if (!doc) return console.log('Website already current.')
    const encoded = Buffer.from(JSON.stringify(doc, null, 2) + '\n').toString('base64')
    appendFileSync(process.env.GITHUB_OUTPUT, 'update=' + encoded + '\n')
    console.log('Verified the signed download feed for ' + doc.release.version)
  }).catch(error => {
    console.error(error.message)
    process.exitCode = 1
  })
}
module.exports = { planUpdate, base, api }
