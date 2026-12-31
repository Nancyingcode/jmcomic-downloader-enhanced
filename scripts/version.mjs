import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const versionFile = path.join(root, 'enhanced-version.json')
const tauriConfigFile = path.join(root, 'src-tauri', 'tauri.conf.json')

function fail(message) {
  console.error(`[version] ${message}`)
  process.exit(1)
}

function readVersionSource() {
  if (!existsSync(versionFile)) {
    fail(`缺少版本源文件：${versionFile}`)
  }
  let source
  try {
    source = JSON.parse(readFileSync(versionFile, 'utf8'))
  } catch (error) {
    fail(`无法解析 ${versionFile}: ${error instanceof Error ? error.message : String(error)}`)
  }
  const base = typeof source.base === 'string' ? source.base.trim() : ''
  if (!/^\d+\.\d+\.\d+$/.test(base)) {
    fail('enhanced-version.json 的 base 必须是 x.y.z 形式的上游基线版本')
  }
  if (!Number.isInteger(source.revision) || source.revision < 1) {
    fail('enhanced-version.json 的 revision 必须是正整数')
  }
  if (source.channel !== 'stable' && source.channel !== 'beta') {
    fail('enhanced-version.json 的 channel 只能是 stable 或 beta')
  }
  let prerelease = ''
  if (source.prerelease !== undefined && source.prerelease !== null && source.prerelease !== '') {
    if (typeof source.prerelease !== 'string' || !/^[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*$/.test(source.prerelease)) {
      fail('enhanced-version.json 的 prerelease 必须是合法的 SemVer 预发布标识')
    }
    if (source.channel !== 'beta') {
      fail('只有 beta 通道可以设置 prerelease')
    }
    prerelease = source.prerelease
  }
  return { base, revision: source.revision, channel: source.channel, prerelease }
}

function formatVersion(source) {
  const suffix = source.prerelease === '' ? '' : `-${source.prerelease}`
  return `${source.base}-enhanced.${source.revision}${suffix}`
}

function parseEnhancedTag(tag) {
  const match = /^v(\d+\.\d+\.\d+)-enhanced\.(\d+)(?:-(.+))?$/.exec(tag)
  if (match === null) {
    return undefined
  }
  return { base: match[1], revision: Number(match[2]), prerelease: match[3] ?? '' }
}

function compareBase(left, right) {
  const leftParts = left.split('.').map(Number)
  const rightParts = right.split('.').map(Number)
  for (let index = 0; index < 3; index += 1) {
    if (leftParts[index] !== rightParts[index]) {
      return leftParts[index] - rightParts[index]
    }
  }
  return 0
}

function syncTauriConfig(version) {
  if (!existsSync(tauriConfigFile)) {
    fail(`缺少 Tauri 配置：${tauriConfigFile}`)
  }
  let config
  try {
    config = JSON.parse(readFileSync(tauriConfigFile, 'utf8'))
  } catch (error) {
    fail(`无法解析 ${tauriConfigFile}: ${error instanceof Error ? error.message : String(error)}`)
  }
  if (config.version === version) {
    console.log(`tauri.conf.json 已是 ${version}`)
    return
  }
  config.version = version
  writeFileSync(tauriConfigFile, `${JSON.stringify(config, null, 2)}\n`, 'utf8')
  console.log(`已将 tauri.conf.json 版本同步为 ${version}`)
}

const [, , command = 'print', ...args] = process.argv
const source = readVersionSource()
const version = formatVersion(source)

if (command === 'print') {
  console.log(version)
} else if (command === 'sync') {
  syncTauriConfig(version)
} else if (command === 'check-tag') {
  const tag = args[0]
  if (tag === undefined || tag === '') {
    fail('用法：node scripts/version.mjs check-tag <tag> [--previous <tag>]')
  }
  const expectedTag = `v${version}`
  if (tag !== expectedTag) {
    fail(`标签 ${tag} 与 enhanced-version.json 计算的 ${expectedTag} 不一致`)
  }
  const previousIndex = args.indexOf('--previous')
  if (previousIndex >= 0) {
    const previousTag = args[previousIndex + 1]
    if (previousTag === undefined || previousTag === '') {
      fail('--previous 后需要提供上一个 enhanced 标签')
    }
    const previous = parseEnhancedTag(previousTag)
    const current = parseEnhancedTag(tag)
    if (previous === undefined || current === undefined) {
      fail('--previous 必须是 enhanced 版本标签，例如 v0.18.0-enhanced.3')
    }
    const baseCompare = compareBase(current.base, previous.base)
    if (baseCompare < 0) {
      fail(`上游基线不能倒退：${current.base} < ${previous.base}`)
    }
    if (baseCompare === 0 && current.revision <= previous.revision) {
      fail(`同一上游基线下迭代号必须递增：${previousTag} -> ${tag}`)
    }
    if (baseCompare === 0 && current.revision > previous.revision + 1) {
      console.warn(`[version] 提示：迭代号跳号 ${previousTag} -> ${tag}`)
    }
  }
  console.log(`版本标签校验通过：${tag}`)
} else {
  fail(`未知命令：${command}`)
}
