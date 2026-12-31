import { createHash } from 'node:crypto'
import { existsSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const REPO = 'Nancyingcode/jmcomic-downloader-enhanced'

function fail(message) {
  console.error(`[manifest] ${message}`)
  process.exit(1)
}

function parseArgs(argv) {
  const result = {}
  for (let index = 0; index < argv.length; index += 1) {
    const item = argv[index]
    if (!item.startsWith('--')) {
      continue
    }
    const key = item.slice(2)
    const next = argv[index + 1]
    if (next === undefined || next.startsWith('--')) {
      result[key] = 'true'
    } else {
      result[key] = next
      index += 1
    }
  }
  return result
}

function sha256File(filePath) {
  return createHash('sha256').update(readFileSync(filePath)).digest('hex')
}

const args = parseArgs(process.argv.slice(2))
const dir = path.resolve(root, args.dir ?? 'artifacts')
const source = JSON.parse(readFileSync(path.join(root, 'enhanced-version.json'), 'utf8'))
const version = args.version
if (version === undefined || version === '') {
  fail('缺少 --version')
}
const expectedVersion = `${source.base}-enhanced.${source.revision}`
if (version !== expectedVersion) {
  fail(`--version ${version} 与 enhanced-version.json 计算的 ${expectedVersion} 不一致`)
}
const match = /^(\d+\.\d+\.\d+)-enhanced\.(\d+)(?:-(.+))?$/.exec(version)
if (match === null) {
  fail(`版本号不是 enhanced 版本：${version}`)
}
const prerelease = match[3] ?? ''
const channel = prerelease === '' ? 'stable' : 'beta'
if (source.channel !== channel) {
  fail(`enhanced-version.json 的 channel=${source.channel} 与版本推导的 ${channel} 不一致`)
}

const installerName = `jmcomic-downloader_${version}_windows_x64.exe`
const portableName = `jmcomic-downloader_${version}_windows_x64_portable.zip`
const installerPath = path.join(dir, installerName)
if (!existsSync(installerPath)) {
  fail(`缺少 Windows 安装包：${installerPath}`)
}
const portablePath = path.join(dir, portableName)
const hasPortable = existsSync(portablePath)

const signaturePath = args['signature-file'] === undefined ? `${installerPath}.sig` : path.resolve(root, args['signature-file'])
if (!existsSync(signaturePath)) {
  fail(`缺少更新签名文件：${signaturePath}`)
}
const signature = readFileSync(signaturePath, 'utf8').trim()
if (signature === '') {
  fail('更新签名文件为空')
}

let notes = '更新内容请查看 GitHub Release 页面。'
if (args['notes-file'] !== undefined) {
  const notesPath = path.resolve(root, args['notes-file'])
  if (existsSync(notesPath)) {
    notes = readFileSync(notesPath, 'utf8').trim()
  }
}

const installerSize = statSync(installerPath).size
const installerHash = sha256File(installerPath)
const portableSize = hasPortable ? statSync(portablePath).size : 0
const portableHash = hasPortable ? sha256File(portablePath) : ''

const checksumEntries = [[installerName, installerHash]]
if (hasPortable) {
  checksumEntries.push([portableName, portableHash])
}
writeFileSync(
  path.join(dir, 'SHA256SUMS.txt'),
  `${checksumEntries.map(([name, hash]) => `${hash}  ${name}`).join('\n')}\n`,
  'utf8',
)

const tag = `v${version}`
const baseUrl = `https://github.com/${REPO}/releases/download/${tag}`
const manifest = {
  version,
  base: source.base,
  revision: source.revision,
  channel,
  prerelease: prerelease === '' ? null : prerelease,
  notes,
  pub_date: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'),
  notes_url: `https://github.com/${REPO}/releases/tag/${tag}`,
  checksums_url: `${baseUrl}/SHA256SUMS.txt`,
  platforms: {
    'windows-x86_64': {
      signature,
      url: `${baseUrl}/${installerName}`,
      size: installerSize,
      sha256: installerHash,
    },
  },
  assets: {
    installer: { url: `${baseUrl}/${installerName}`, name: installerName, size: installerSize },
    ...(hasPortable
      ? { portable: { url: `${baseUrl}/${portableName}`, name: portableName, size: portableSize } }
      : {}),
  },
}
const manifestName = channel === 'beta' ? 'latest-beta.json' : 'latest.json'
writeFileSync(path.join(dir, manifestName), `${JSON.stringify(manifest, null, 2)}\n`, 'utf8')
const body = `${notes}\n\n校验信息（SHA256）\n${checksumEntries
  .map(([name, hash]) => `- ${name}: ${hash}`)
  .join('\n')}\n`
writeFileSync(path.join(dir, 'release-body.md'), body, 'utf8')
console.log(`[manifest] 已生成 ${manifestName}、SHA256SUMS.txt 与 release-body.md（${tag} / ${channel}）`)
